import {holdingHosts} from '@erpx/platform-contracts/holding-hosts';
import { afterAll,beforeAll,beforeEach,expect,it,vi } from "vitest";
import { createECDH } from "node:crypto";
import { env,applyMigrations } from "../../support/runtime-env";
import { seedExpenseCompany } from "../../../fixtures/expenses/company";
import { publishInboxEvent } from "@erpx/collaboration-server/public/inbox";
import { allowedPushOrigin,pushSettings,quietDelayMs,registerPush,removePushDevice,removePushSession,validatePushSubscription } from "@erpx/collaboration-server/public/web-push";
import { leavePushForWorkspaceChange } from "@erpx/platform-shared-ui/lib/push-client";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/adapters/runtime/types";

// Only runtime composition is isolated; normal Better Auth, registered Holding
// resolution, the route, owner cleanup and PostgreSQL effects remain real.
vi.mock("@erpx/platform-runtime-server/adapters/runtime/env",()=>({getRuntime:()=>env}));
const db=env.H001_DB,control=env.CONTROL_DB;
const previous=Object.fromEntries(["ERPX_PUSH_VAPID_PUBLIC_KEY","ERPX_PUSH_VAPID_PRIVATE_KEY","ERPX_PUSH_VAPID_SUBJECT","ERPX_PUSH_DATA_KEY"].map(key=>[key,process.env[key]]));
const subscription={endpoint:"https://fcm.googleapis.com/fcm/send/test-token",keys:{
  p256dh:Buffer.alloc(65,1).toString("base64url"),auth:Buffer.alloc(16,2).toString("base64url")}};
let actor:WorkContext,session:string,fixture:Awaited<ReturnType<typeof seedExpenseCompany>>;
beforeAll(async()=>{
  const vapid=createECDH("prime256v1"),fixtureScalar=Buffer.alloc(32);fixtureScalar[31]=1;vapid.setPrivateKey(fixtureScalar);
  process.env.ERPX_PUSH_VAPID_PUBLIC_KEY=vapid.getPublicKey(undefined,"uncompressed").toString("base64url");
  // OpenSSL may omit leading zero bytes; the VAPID configuration requires a 32-byte scalar.
  process.env.ERPX_PUSH_VAPID_PRIVATE_KEY=Buffer.from(vapid.getPrivateKey().toString("hex").padStart(64,"0"),"hex").toString("base64url");
  process.env.ERPX_PUSH_VAPID_SUBJECT="mailto:push@example.test";
  process.env.ERPX_PUSH_DATA_KEY=Buffer.alloc(32,5).toString("base64url");
  await Promise.all([applyMigrations(db,env.STAFF_TEST_MIGRATIONS),applyMigrations(control,env.CONTROL_TEST_MIGRATIONS)]);
});
afterAll(()=>{for(const [key,value] of Object.entries(previous))if(value===undefined)delete process.env[key];else process.env[key]=value;});
beforeEach(async()=>{
  fixture=await seedExpenseCompany(db,env.H001_FILES);
  actor=fixture.claimant;session=crypto.randomUUID();
  actor.authority={sessionId:session,revision:1,assignmentVersion:1};
  const now=Date.now(),until=now+86_400_000,iso=new Date(now).toISOString();
  await control.prepare('INSERT INTO "user"(id,name,email,"createdAt","updatedAt") VALUES(?,?,?,?,?)')
    .bind(actor.userId,actor.name,`${actor.userId}@example.test`,now,now).run();
  await control.prepare('INSERT INTO session(id,token,"expiresAt","createdAt","updatedAt","userId") VALUES(?,?,?,?,?,?)')
    .bind(session,crypto.randomUUID(),new Date(until).toISOString(),iso,iso,actor.userId).run();
  await db.prepare("INSERT INTO active_work_contexts(session_id,user_id,company_id,assignment_id,assignment_version,revision,expires_at,updated_at) VALUES(?,?,?,?,?,?,?,?)")
    .bind(session,actor.userId,actor.companyId,actor.assignmentId,1,1,until,now).run();
});

it("rejects arbitrary push endpoints and computes Bangkok quiet hours across midnight",()=>{
  expect(()=>validatePushSubscription({...subscription,endpoint:"https://127.0.0.1/secret"})).toThrow();
  const at=new Date("2026-09-26T16:30:00.000Z").getTime(); // 23:30 Bangkok
  expect(quietDelayMs(at,22*60,7*60)).toBe(7.5*60*60_000);
  expect(quietDelayMs(at,8*60,17*60)).toBe(0);
});

it("keeps Push disabled without the encryption key without querying new tables",async()=>{
  const key=process.env.ERPX_PUSH_DATA_KEY;
  delete process.env.ERPX_PUSH_DATA_KEY;
  try {
    const missing={prepare:()=>{throw new Error("Push table should not be read");}} as unknown as SqlDatabase;
    expect((await pushSettings(missing,actor)).available).toBe(false);
  }finally{process.env.ERPX_PUSH_DATA_KEY=key;}
});

it("requires prior workspace Push cleanup before a company switch, and keeps same-company navigation",async()=>{
  const current={kind:"holding" as const,holdingSlug:"test",companyId:"company-a"};
  const cleanup=vi.fn(async()=>{});
  await leavePushForWorkspaceChange(current,{holdingSlug:"test",companyId:"company-a"},cleanup);
  expect(cleanup).not.toHaveBeenCalled();
  await leavePushForWorkspaceChange(current,{holdingSlug:"test",companyId:"company-b"},cleanup);
  expect(cleanup).toHaveBeenCalledExactlyOnceWith("test");
  const failed=vi.fn(async()=>{throw new Error("cleanup failed");});
  await expect(leavePushForWorkspaceChange(current,{holdingSlug:"test",companyId:"company-b"},failed))
    .rejects.toThrow("cleanup failed");
});

it("retires every company subscription for the current account session on workspace change",async()=>{
  await registerPush(db,actor,"http://localhost:3100","/holdings/test/inbox?tab=updates",subscription);
  await registerPush(db,{...actor,companyId:`second-company-${crypto.randomUUID()}`},"http://localhost:3100",
    "/holdings/test/inbox?tab=updates",subscription);
  expect((await db.prepare("SELECT count(*)::int n FROM push_subscriptions WHERE user_id=? AND session_id=?")
    .bind(actor.userId,session).first<{n:number}>())?.n).toBe(2);
  await removePushSession(db,actor.userId,session);
  expect((await db.prepare("SELECT count(*)::int n FROM push_subscriptions WHERE user_id=? AND session_id=?")
    .bind(actor.userId,session).first<{n:number}>())?.n).toBe(0);
  expect((await db.prepare("SELECT count(*)::int n FROM push_preferences WHERE user_id=? AND enabled=true")
    .bind(actor.userId).first<{n:number}>())?.n).toBe(0);
});

it("keeps pending work and its cursor when the same session registers its endpoint again",async()=>{
  await registerPush(db,actor,"http://localhost:3100","/holdings/test/inbox?tab=updates",subscription);
  await publishInboxEvent(db,{key:`push:${crypto.randomUUID()}`,companyId:actor.companyId,
    sourceType:"task",sourceId:"pending-task",sourceVersion:1,category:"work",
    preview:"Pending before registration retry",recipientIds:[actor.userId]});
  const delivery=await db.prepare("SELECT id FROM inbox_deliveries WHERE company_id=? AND user_id=? ORDER BY delivered_at DESC LIMIT 1")
    .bind(actor.companyId,actor.userId).first<{id:string}>();
  const stored=await db.prepare("SELECT id,cursor_at FROM push_subscriptions WHERE company_id=? AND user_id=?")
    .bind(actor.companyId,actor.userId).first<{id:string;cursor_at:number}>();
  const cursorAt=Number(stored!.cursor_at)-1,cursorId="previous-inbox-row";
  await db.prepare("UPDATE push_subscriptions SET cursor_at=?,cursor_id=? WHERE id=?")
    .bind(cursorAt,cursorId,stored!.id).run();
  await db.prepare("INSERT INTO push_delivery_jobs(id,company_id,inbox_delivery_id,subscription_id,next_attempt_at,created_at) VALUES(?,?,?,?,?,?)")
    .bind(crypto.randomUUID(),actor.companyId,delivery!.id,stored!.id,Date.now(),Date.now()).run();
  await registerPush(db,actor,"http://localhost:3100","/holdings/test/inbox?tab=updates",subscription);
  expect(await db.prepare("SELECT id,cursor_at,cursor_id FROM push_subscriptions WHERE id=?")
    .bind(stored!.id).first()).toMatchObject({id:stored!.id,cursor_at:cursorAt,cursor_id:cursorId});
  expect((await db.prepare("SELECT count(*)::int n FROM push_delivery_jobs WHERE subscription_id=? AND status='pending'")
    .bind(stored!.id).first<{n:number}>())?.n).toBe(1);
});

it("transfers an endpoint to the new account without carrying over queued jobs",async()=>{
  await registerPush(db,actor,"http://localhost:3100","/holdings/test/inbox?tab=updates",subscription);
  await publishInboxEvent(db,{key:`push:${crypto.randomUUID()}`,companyId:actor.companyId,
    sourceType:"task",sourceId:"old-task",sourceVersion:1,category:"work",
    preview:"Old account",recipientIds:[actor.userId]});
  const firstDelivery=await db.prepare("SELECT id FROM inbox_deliveries WHERE company_id=? AND user_id=? ORDER BY delivered_at DESC LIMIT 1")
    .bind(actor.companyId,actor.userId).first<{id:string}>();
  const firstSubscription=await db.prepare("SELECT id FROM push_subscriptions WHERE company_id=? AND user_id=?")
    .bind(actor.companyId,actor.userId).first<{id:string}>();
  await db.prepare("INSERT INTO push_delivery_jobs(id,company_id,inbox_delivery_id,subscription_id,next_attempt_at,created_at) VALUES(?,?,?,?,?,?)")
    .bind(crypto.randomUUID(),actor.companyId,firstDelivery!.id,firstSubscription!.id,Date.now(),Date.now()).run();
  const next=await fixture.member("push-second-account"),nextSession=crypto.randomUUID();
  next.authority={sessionId:nextSession,revision:1,assignmentVersion:1};
  const now=Date.now(),iso=new Date(now).toISOString();
  await control.prepare('INSERT INTO "user"(id,name,email,"createdAt","updatedAt") VALUES(?,?,?,?,?)')
    .bind(next.userId,next.name,`${next.userId}@example.test`,now,now).run();
  await control.prepare('INSERT INTO session(id,token,"expiresAt","createdAt","updatedAt","userId") VALUES(?,?,?,?,?,?)')
    .bind(nextSession,crypto.randomUUID(),new Date(now+86_400_000).toISOString(),iso,iso,next.userId).run();
  await db.prepare("INSERT INTO active_work_contexts(session_id,user_id,company_id,assignment_id,assignment_version,revision,expires_at,updated_at) VALUES(?,?,?,?,?,?,?,?)")
    .bind(nextSession,next.userId,next.companyId,next.assignmentId,1,1,now+86_400_000,now).run();
  await registerPush(db,next,"http://localhost:3100","/holdings/test/inbox?tab=updates",subscription);
  expect((await db.prepare("SELECT count(*)::int n FROM push_delivery_jobs WHERE company_id=?")
    .bind(actor.companyId).first<{n:number}>())?.n).toBe(0);
  expect((await db.prepare("SELECT user_id FROM push_subscriptions WHERE company_id=?")
    .bind(actor.companyId).first<{user_id:string}>())?.user_id).toBe(next.userId);
  await publishInboxEvent(db,{key:`push:${crypto.randomUUID()}`,companyId:next.companyId,
    sourceType:"task",sourceId:"new-task",sourceVersion:1,category:"work",
    preview:"New account",recipientIds:[next.userId]});
});

// OC738: the workplace push/session TS route was deleted; the mounted Rust
// push_session_router owns DELETE /push/session (route behavior is covered by
// the Rust push-session suites). The three route-handler cases and their
// sign-in/holding helpers are retired; owner-level register/remove cases stay.

it("retires the push/session route file to the native push-session router", async () => {
  const { existsSync, readFileSync } = await import("node:fs");
  const { resolve } = await import("node:path");
  const file = "platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/push/session/route.ts";
  expect(existsSync(resolve(process.cwd(), file)), file).toBe(false);
  const http = readFileSync(resolve(process.cwd(), "modules/collaboration/server/src/adapters/push_session_http.rs"), "utf8");
  expect(http).toContain("pub fn push_session_router(");
  expect(http).toContain('"/api/v1/holdings/{holding_slug}/push/session"');
  expect(readFileSync(resolve(process.cwd(), "platform/composition/src/private_development_api.rs"), "utf8")).toContain("push_session_http::push_session_router(");
});

// Work/POS/Hotel now share their registered Holding origin; retain the original case identity.
it("uses Work/POS/Hotel owner origins and stops old Console Push at retirement without consuming Inbox history", async () => {
  const keys=["ERPX_ENVIRONMENT","ERPX_PUBLIC_ORIGIN","ERPX_PRODUCT_ENVIRONMENT","ERPX_PRODUCT_ROUTING","ERPX_PRODUCT_SSO","ERPX_CONSOLE_RETIRED","ERPX_HOLDING_ROUTING"],previous=keys.map(key=>process.env[key]);
  try {
    for(const [key,value] of Object.entries({ERPX_ENVIRONMENT:"local",ERPX_PUBLIC_ORIGIN:"https://console-dev-erpx.jesadakorn.com",ERPX_PRODUCT_ENVIRONMENT:"development",ERPX_PRODUCT_ROUTING:"enabled",ERPX_PRODUCT_SSO:"enabled",ERPX_CONSOLE_RETIRED:"disabled"}))vi.stubEnv(key,value);
    vi.stubEnv('ERPX_HOLDING_ROUTING','disabled');
    const retiredDevice={...subscription,endpoint:subscription.endpoint+"-retirement-"+crypto.randomUUID()};
    await registerPush(db,actor,"https://console-dev-erpx.jesadakorn.com","/holdings/test/inbox?tab=updates",retiredDevice);
    await publishInboxEvent(db,{key:`retired-push:${crypto.randomUUID()}`,companyId:actor.companyId,sourceType:"task",sourceId:"retained-task",sourceVersion:1,category:"work",preview:"Retained private update",recipientIds:[actor.userId]});
    const before=(await db.prepare("SELECT * FROM inbox_deliveries WHERE company_id=? AND user_id=? ORDER BY id").bind(actor.companyId,actor.userId).all()).results;
    vi.stubEnv("ERPX_HOLDING_ROUTING","enabled");
    vi.stubEnv("ERPX_CONSOLE_RETIRED","enabled");
    for(const holding of holdingHosts)expect(allowedPushOrigin(`https://${holding.hostname}`)).toBe(true);
    for(const owner of ["work","pos","pms","account","apps","booking","portal","legal-portal","forms"])
      expect(allowedPushOrigin(`https://${owner}-dev-erpx.jesadakorn.com`)).toBe(false);
    expect(allowedPushOrigin("https://acme.jesadakorn.com.foreign.example")).toBe(false);
    expect(allowedPushOrigin("https://console-dev-erpx.jesadakorn.com")).toBe(false);
    expect((await db.prepare("SELECT * FROM inbox_deliveries WHERE company_id=? AND user_id=? ORDER BY id").bind(actor.companyId,actor.userId).all()).results).toEqual(before);
  } finally { keys.forEach((key,index)=>previous[index]===undefined?delete process.env[key]:process.env[key]=previous[index]); }
});
