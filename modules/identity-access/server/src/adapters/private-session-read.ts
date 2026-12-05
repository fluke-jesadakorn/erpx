import "server-only";
import {runtimeEnv} from "../../../../../platform/runtime/server/src/public/runtime";
import {transactionDatabase,type PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {assertAccountPreferenceSession} from "@erpx/identity-access-server/adapters/account-preference-session";
import {executeNativeFirst} from "@erpx/platform-runtime-server/public/native-plan";
import { PC_PRIVATE_START_SESSION_EMAIL, planIdentityControlRead } from "./native-control-read-plan";

type PrivateSessionActor={userId:string;sessionId:string;email:string;audience:string|null};
/** Normal authentication must precede this lease. Control is read-only and is
 * acquired before a Holding unit. Its assertion must run inside that unit's
 * final checks, never as a fallible check after the Holding audit commits.
 * A completed read may precede a queued family revocation; this is not a
 * distributed transaction or a guarantee about later network delivery. */
async function currentSessionLease<Result>(actor:PrivateSessionActor,run:(assertCurrent:()=>Promise<void>)=>Promise<Result>,verified:boolean){
 const owner=(await runtimeEnv()).CONTROL_DB as PostgresDatabase;
 if(!owner.pool)throw new ApiError(503,"SESSION_READ_TRANSACTION_REQUIRED","Private reads require the native current-session owner.");
 const client=await owner.pool.connect();let active=false;
 try{
  await client.query("BEGIN ISOLATION LEVEL READ COMMITTED");await client.query("SET LOCAL lock_timeout='5s'");
  // EXCLUSIVE precedes every snapshot and row lock. A family writer takes a
  // parent FOR UPDATE before DELETE; SHARE here could deadlock its upgrade.
  await client.query("LOCK TABLE session IN EXCLUSIVE MODE");
  await client.query("LOCK TABLE sso_session_bindings IN SHARE MODE");
  const database=transactionDatabase(client);active=true;
  const assertCurrent=async()=>{
   if(!active)throw new Error("PRIVATE_SESSION_READ_CLOSED");
   try{await assertAccountPreferenceSession(database,actor);}catch(error){if(error instanceof ApiError&&error.code==="SESSION_REVOKED")throw new ApiError(401,"SESSION_REVOKED","Sign in again to open this private document.");throw error;}
   const user=await executeNativeFirst<{email:string;verified:number}>(database, await planIdentityControlRead(PC_PRIVATE_START_SESSION_EMAIL,[actor.userId]));
   if(!user||verified&&!Number(user.verified)||user.email.toLowerCase()!==actor.email.toLowerCase())throw new ApiError(401,"SESSION_REVOKED","Sign in again to open this private document.");
  };
  await assertCurrent();const result=await run(assertCurrent);await client.query("COMMIT");return result;
 }catch(error){await client.query("ROLLBACK").catch(()=>{});if(["55P03","40P01"].includes((error as {code?:string}).code??""))throw new ApiError(409,"SESSION_AUTHORITY_BUSY","Your sign-in is changing. Reload and try again.");throw error;
 }finally{active=false;client.release();}
}
export const withCurrentPrivateSessionRead=<Result>(actor:PrivateSessionActor,run:(assertCurrent:()=>Promise<void>)=>Promise<Result>)=>currentSessionLease(actor,run,true);
/** Role selection retains its original account policy. Owner role eligibility
 * is checked inside this session-first lease without imposing document email policy. */
export const withCurrentWorkSelectionSession=<Result>(actor:PrivateSessionActor,run:(assertCurrent:()=>Promise<void>)=>Promise<Result>)=>currentSessionLease(actor,run,false);
