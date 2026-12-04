import { describe, expect, it } from "bun:test";
import { mkdtemp, writeFile, unlink, rmdir } from "node:fs/promises";
import { join } from "node:path";
import { OracleCaseDirectory } from "../../support/finance/oracle-launcher/case-directory";
import { OracleCaseContract } from "../../support/finance/oracle-launcher/case-contract";

const create = () => new OracleCaseContract("a".repeat(24), {control:"b".repeat(32),holding_a:"c".repeat(32),holding_b:"d".repeat(32)});
describe("isolated Finance oracle case contract", () => {
  it("binds each role to its own database on the dedicated port", () => {
    const c = create();
    const url = `postgresql://${c.role("control")}:test-only@127.0.0.1:55432/${c.database("control")}`;
    expect(() => c.verifyRuntimeUrl("control", url)).not.toThrow();
    for (const bad of [url.replace(":55432/", ":5432/"), url.replace(":55432/", ":5433/"), url.replace(c.database("control"), c.database("holding_a")), url.replace(c.role("control"), c.role("holding_a")), `${url}?sslmode=disable`]) {
      expect(() => c.verifyRuntimeUrl("control", bad)).toThrow();
    }
    expect(() => JSON.stringify(c)).toThrow();
  });
  it("rejects unsafe roles and detects replaced database objects", () => {
    const c = create();
    const role = {name:c.role("control"),login:true,superuser:false,createDb:false,createRole:false,replication:false,bypassRls:false,memberships:[]};
    expect(() => c.verifyRole("control", role)).not.toThrow();
    expect(() => c.verifyRole("control", {...role,createDb:true})).toThrow();
    expect(() => c.verifyRole("control", {...role,memberships:["elevated"]})).toThrow();
    const db = {name:c.database("control"),owner:c.adminRole,lease:c.lease("control"),oid:123};
    expect(() => c.verifyDatabase("control", db)).not.toThrow();
    expect(() => c.verifyDatabase("control", {...db,oid:124})).toThrow();
    expect(() => c.verifyDatabase("control", {...db,lease:"other"})).toThrow();
  });
  it("rejects duplicate database identities", () => {
    expect(() => new OracleCaseContract("a".repeat(24), {control:"b".repeat(32),holding_a:"b".repeat(32),holding_b:"d".repeat(32)})).toThrow();
  });
  it("keeps its case identity immutable and rejects unknown database kinds", () => {
    const c = create();
    const original = c.lease("control");
    expect(Reflect.set(c, "run", "f".repeat(24))).toBe(false);
    expect(c.lease("control")).toBe(original);
    expect(() => c.database("other" as never)).toThrow("FINANCE_ORACLE_DATABASE_IDENTITY_INVALID");
    expect(() => c.role("other" as never)).toThrow("FINANCE_ORACLE_DATABASE_IDENTITY_INVALID");
  });
});


describe("isolated oracle case directory", () => {
  it("only removes its owned, empty case and refuses unexpected files", async () => {
    const parent = await mkdtemp(join(process.cwd(), ".scratch/dev/oracle-contract-test-"));
    const c = await OracleCaseDirectory.create(parent, "e".repeat(24));
    try {
      await c.verify();
      expect(() => JSON.stringify(c)).toThrow();
      const foreign = join(c.path, "unexpected");
      await writeFile(foreign, "keep", {mode:0o600,flag:"wx"});
      await expect(c.removeEmpty()).rejects.toThrow("FINANCE_ORACLE_CASE_NOT_EMPTY");
      await unlink(foreign);
      await c.removeEmpty();
    } finally { await rmdir(parent); }
  });
});

it("pins the isolated cluster binary, port and password-file-only admission", async () => {
  const {clusterPlan} = await import("../../support/finance/oracle-launcher/cluster-plan");
  const run = "f".repeat(24);
  const c = clusterPlan(`/private/case/finance-oracle-${run}`, run);
  expect(c.postgres).toBe("/Library/Application Support/ERPX/runtime/postgres/bin/postgres");
  expect(c.postgresArgs).toContain("55432");
  expect(c.postgresArgs).not.toContain("5432");
  expect(c.postgresArgs).not.toContain("5433");
  expect(c.postgresArgs).not.toContain("5435");
  expect(c.initdbArgs).toContain("--pwfile");
  expect(c.initdbArgs).toContain("--auth-host=scram-sha-256");
  expect(() => clusterPlan(`/private/case/other`, run)).toThrow();
});

it("supervises and reaps its own dummy child on normal shutdown", async () => {
  const {DummySupervisor} = await import("../../support/finance/oracle-launcher/dummy-supervisor");
  const supervisor = await DummySupervisor.start();
  expect(supervisor.supervisorPid).toBeGreaterThan(1);
  expect(supervisor.childPid).toBeGreaterThan(1);
  await supervisor.stop();
}, 10000);

it("reaps the dummy child when its parent dies", async () => {
  const {spawn} = await import("node:child_process");
  const path = join(process.cwd(), "tests/support/finance/oracle-launcher/dummy-parent.ts");
  const parent = spawn(process.execPath, [path], {stdio:["ignore","pipe","ignore"]});
  const line = await new Promise<string>((resolve,reject) => {
    const timer=setTimeout(()=>reject(new Error("DUMMY_PARENT_TIMEOUT")),5000);
    parent.once("error",reject);
    parent.stdout!.once("data",(bytes)=>{clearTimeout(timer);resolve(bytes.toString());});
  });
  const ids=JSON.parse(line) as {supervisor:number;child:number};
  expect(ids.supervisor).toBeGreaterThan(1);
  expect(ids.child).toBeGreaterThan(1);
  parent.kill("SIGKILL");
  await new Promise<void>((resolve)=>parent.once("exit",()=>resolve()));
  const alive=(pid:number) => {try {process.kill(pid,0);return true;} catch {return false;}};
  const deadline=Date.now()+5000;
  while ((alive(ids.supervisor)||alive(ids.child)) && Date.now()<deadline) await Bun.sleep(25);
  expect(alive(ids.child)).toBe(false);
  expect(alive(ids.supervisor)).toBe(false);
}, 12000);

it("observes a dummy supervisor crash without signaling an unrelated process", async () => {
  const {spawn} = await import("node:child_process");
  const {DummySupervisor} = await import("../../support/finance/oracle-launcher/dummy-supervisor");
  const unrelated = spawn(process.execPath, ["-e", "setInterval(() => {}, 1000)"], {stdio:"ignore"});
  try {
    const supervisor = await DummySupervisor.start();
    await supervisor.simulateSupervisorCrash();
    expect(unrelated.exitCode).toBeNull();
    expect(unrelated.signalCode).toBeNull();
  } finally {
    unrelated.kill("SIGTERM");
    await new Promise<void>((resolve) => unrelated.once("exit", () => resolve()));
  }
}, 12000);

it.each(["stop", "crashLeader", "crashWatchdog", "crashReaper", "crashBoth"] as const)(
  "reaps a non-cooperative dummy after %s without killing an unrelated process",
  async (action) => {
    const {spawn} = await import("node:child_process");
    const {DummyTopology} = await import("../../support/finance/oracle-launcher/topology-prototype");
    const sentinel = spawn(process.execPath, ["-e", "setInterval(() => {}, 1000)"], {stdio:"ignore"});
    try {
      const topology = await DummyTopology.start();
      await topology[action]();
      const alive=(pid:number) => {try {process.kill(pid,0);return true;} catch {return false;}};
      const deadline=Date.now()+5000;
      while ((alive(topology.watchdogPid)||alive(topology.reaperPid)||alive(topology.childPid)) && Date.now()<deadline) await Bun.sleep(25);
      expect(alive(topology.childPid)).toBe(false);
      expect(alive(topology.reaperPid)).toBe(false);
      expect(alive(topology.watchdogPid)).toBe(false);
      expect(sentinel.exitCode).toBeNull();
      expect(sentinel.signalCode).toBeNull();
    } finally {
      sentinel.kill("SIGTERM");
      await new Promise<void>(resolve=>sentinel.once("exit",()=>resolve()));
    }
  }, 12000,
);

it("reaps a non-cooperative dummy after its original parent dies", async () => {
  const {spawn} = await import("node:child_process");
  const parent=spawn(process.execPath,[join(process.cwd(),"tests/support/finance/oracle-launcher/topology-parent.ts")],{stdio:["ignore","pipe","ignore"]});
  const line=await new Promise<string>((resolve,reject)=>{
    const timer=setTimeout(()=>reject(new Error("TOPOLOGY_PARENT_TIMEOUT")),5000);
    parent.once("error",reject);
    parent.stdout!.once("data",bytes=>{clearTimeout(timer);resolve(bytes.toString());});
  });
  const ids=JSON.parse(line) as {leader:number;watchdog:number;reaper:number;child:number};
  parent.kill("SIGKILL");
  await new Promise<void>(resolve=>parent.once("exit",()=>resolve()));
  const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
  const deadline=Date.now()+5000;
  while ((alive(ids.leader)||alive(ids.watchdog)||alive(ids.reaper)||alive(ids.child)) && Date.now()<deadline) await Bun.sleep(25);
  expect(alive(ids.leader)).toBe(false);
  expect(alive(ids.watchdog)).toBe(false);
  expect(alive(ids.reaper)).toBe(false);
  expect(alive(ids.child)).toBe(false);
},12000);

it("aborts its owned group during startup and leaves another process alive", async () => {
  const {spawn} = await import("node:child_process");
  const {DummyTopology} = await import("../../support/finance/oracle-launcher/topology-prototype");
  const sentinel=spawn(process.execPath,["-e","setInterval(()=>{},1000)"],{stdio:"ignore"});
  try {
    const ids=await DummyTopology.simulateStartupAbort();
    const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
    const deadline=Date.now()+5000;
    while ((alive(ids.leader)||alive(ids.watchdog)||alive(ids.reaper)||alive(ids.child)) && Date.now()<deadline) await Bun.sleep(25);
    expect(alive(ids.leader)).toBe(false);expect(alive(ids.watchdog)).toBe(false);
    expect(alive(ids.reaper)).toBe(false);expect(alive(ids.child)).toBe(false);
    expect(sentinel.exitCode).toBeNull();expect(sentinel.signalCode).toBeNull();
  } finally {sentinel.kill("SIGTERM");await new Promise<void>(resolve=>sentinel.once("exit",()=>resolve()));}
},12000);

it("refuses to lead when launched without its own process group", async () => {
  const {spawn} = await import("node:child_process");
  const path=join(process.cwd(),"tests/support/finance/oracle-launcher/topology-prototype.ts");
  const sentinel=spawn(process.execPath,["-e","setInterval(()=>{},1000)"],{stdio:"ignore"});
  try {
    const leader=spawn(process.execPath,[path,"--leader"],{stdio:["ignore","ignore","ignore","ipc"]});
    await new Promise<void>(resolve=>leader.once("exit",()=>resolve()));
    expect(sentinel.exitCode).toBeNull();expect(sentinel.signalCode).toBeNull();
  } finally {sentinel.kill("SIGTERM");await new Promise<void>(resolve=>sentinel.once("exit",()=>resolve()));}
},12000);
