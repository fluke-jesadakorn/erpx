import "server-only";
import {Agent, request as httpRequest} from "node:http";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {executeNativeAll,executeNativeFirst,executeNativeRun,nativeStatement} from "@erpx/platform-runtime-server/public/native-plan";
import type {SqlDatabase,SqlResult,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {assertionPlan} from "@erpx/workflow-server/public/command-assertions";

/** Allow-listed read kinds resolved by the mounted owner routes. */
export const RD_ALERT_HOLD_ID = "quality_rd_alert_hold_id";
export const RD_HOLD_EXISTS = "quality_rd_hold_exists";
export const RD_SPEC_EXISTS = "quality_rd_spec_exists";
export const RD_ATTACH_SPEC_CAS = "quality_rd_attach_spec_cas";
export const RD_ATTACHMENT_DESCRIPTOR = "quality_rd_attachment_descriptor";
export const RD_LEGACY_ATTACHMENT_SCOPE = "quality_rd_legacy_attachment_scope";
export const RD_ATTACHMENT_SPEC_SCOPE = "quality_rd_attachment_spec_scope";
export const RD_HOLD_SOURCE = "quality_rd_hold_source";
export const RD_HOLD_SOURCE_ROOT = "quality_rd_hold_source_root";
export const RD_CURRENT_SCOPE = "quality_rd_current_scope";
export const RD_PRODUCT_ENTRY_SOURCE = "quality_rd_product_entry_source";
export const RD_ALERTS = "quality_rd_alerts";
export const RD_ATTACHMENT_PURCHASE_HOLD_SOURCE = "quality_rd_attachment_purchase_hold_source";
export const RD_ATTACHMENT_PURCHASE_SPEC_SOURCE = "quality_rd_attachment_purchase_spec_source";
export const RD_ATTACHMENT_IMAGE_HOLD = "quality_rd_attachment_image_hold";
export const RD_ATTACHMENT_IMAGE_SPEC = "quality_rd_attachment_image_spec";
export const RD_HOLD_EVIDENCE_PARENT = "quality_rd_hold_evidence_parent";
export const RD_INSPECTION_EVIDENCE = "quality_rd_inspection_evidence";
export const RD_MANUFACTURING_OBLIGATIONS = "quality_rd_manufacturing_obligations";
export const RD_EXEC_METRIC_QUALITY_HOLDS_DEFAULT = "quality_rd_exec_metric_quality_holds_default";
export const RD_EXEC_METRIC_QUALITY_HOLDS_MONTH = "quality_rd_exec_metric_quality_holds_month";
export const RD_EXEC_METRIC_QUALITY_HOLDS_BRANCH = "quality_rd_exec_metric_quality_holds_branch";
export const RD_EXEC_METRIC_QUALITY_RELEASES_MONTH = "quality_rd_exec_metric_quality_releases_month";
export const RD_EXEC_METRIC_QUALITY_RELEASES_STATUS = "quality_rd_exec_metric_quality_releases_status";
export const RD_EXEC_METRIC_QUALITY_RELEASES_BRANCH = "quality_rd_exec_metric_quality_releases_branch";
export const RD_EXEC_METRIC_QUALITY_RELEASES_RELEASED = "quality_rd_exec_metric_quality_releases_released";
export const RD_EXEC_METRIC_INSPECTION_PASS_RATE_DEFAULT = "quality_rd_exec_metric_inspection_pass_rate_default";
export const RD_EXEC_METRIC_INSPECTION_PASS_RATE_MONTH = "quality_rd_exec_metric_inspection_pass_rate_month";
export const RD_EXEC_METRIC_INSPECTION_PASS_RATE_BRANCH = "quality_rd_exec_metric_inspection_pass_rate_branch";
export const RD_EXEC_EVIDENCE_QUALITY_HOLDS_DEFAULT = "quality_rd_exec_evidence_quality_holds_default";
export const RD_EXEC_EVIDENCE_QUALITY_HOLDS_CURSOR = "quality_rd_exec_evidence_quality_holds_cursor";
export const RD_EXEC_EVIDENCE_QUALITY_HOLDS_QUERY = "quality_rd_exec_evidence_quality_holds_query";
export const RD_EXEC_EVIDENCE_QUALITY_HOLDS_QUERY_CURSOR = "quality_rd_exec_evidence_quality_holds_query_cursor";
export const RD_EXEC_EVIDENCE_QUALITY_RELEASES_DEFAULT = "quality_rd_exec_evidence_quality_releases_default";
export const RD_EXEC_EVIDENCE_QUALITY_RELEASES_CURSOR = "quality_rd_exec_evidence_quality_releases_cursor";
export const RD_EXEC_EVIDENCE_QUALITY_RELEASES_QUERY = "quality_rd_exec_evidence_quality_releases_query";
export const RD_EXEC_EVIDENCE_QUALITY_RELEASES_QUERY_CURSOR = "quality_rd_exec_evidence_quality_releases_query_cursor";
export const RD_CALENDAR_QUALITY_FACTS_OPEN = "quality_rd_calendar_quality_facts_open";
export const RD_CALENDAR_QUALITY_FACTS_ENFORCED = "quality_rd_calendar_quality_facts_enforced";
export const RD_SUPPLY_PACKAGE_OBLIGATIONS = "quality_rd_supply_package_obligations";
export const RD_ATTACHMENT_READ_CURRENT_SCOPE_PLAIN = "quality_rd_attachment_read_current_scope_plain";
export const RD_ATTACHMENT_READ_CURRENT_SCOPE_AUTHORITY = "quality_rd_attachment_read_current_scope_authority";
export const RD_ATTACHMENT_READ_CURRENT_SCOPE_HRSEAT = "quality_rd_attachment_read_current_scope_hrseat";
export const RD_ATTACHMENT_READ_CURRENT_SCOPE_AUTHORITY_HRSEAT = "quality_rd_attachment_read_current_scope_authority_hrseat";
export const RD_ATTACHMENT_SPEC_VERSION_STEP = "quality_rd_attachment_spec_version_step";
export const RD_ATTACHMENT_PURCHASE_GUARD_HOLD_INSPECT = "quality_rd_attachment_purchase_guard_hold_inspect";
export const RD_ATTACHMENT_PURCHASE_GUARD_HOLD_RELEASE = "quality_rd_attachment_purchase_guard_hold_release";
export const RD_ATTACHMENT_PURCHASE_GUARD_HOLD_HOLD = "quality_rd_attachment_purchase_guard_hold_hold";
export const RD_ATTACHMENT_PURCHASE_GUARD_SPEC_RELEASE = "quality_rd_attachment_purchase_guard_spec_release";

/**
 * The registered Holding a committed read runs on. The owner route is keyed
 * by the exact `(Host, holding_slug)` pair, so a committed read must name the
 * Holding it belongs to instead of guessing one.
 */
export type QualityHolding=Readonly<{holdingId:string;holdingSlug:string}>;
type Holding=Readonly<{origin:string;holdingSlug:string;holdingId?:string}>;
type Settings=Readonly<{base:string;timeoutMs:number;holdings:readonly Holding[]}>;

const reservedPorts = new Set([3000,3001,3100,3101,3103,5432,5433,5435,8080]);
const record = (v:unknown):v is Record<string,unknown> => v!==null && typeof v==="object" && !Array.isArray(v);

const fail = (code:string,status=503,message="The native Quality read service is unavailable."):never => {
  throw new ApiError(status,code,message);
};

function config():Settings {
  const raw=process.env.ERPX_NATIVE_QUALITY_CONFIG;
  if(raw===undefined)return fail("QUALITY_NATIVE_READ_UNAVAILABLE");
  let value:unknown;
  try{value=JSON.parse(raw);}catch{return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");}
  if(!record(value)||typeof value.privateBaseUrl!=="string"||!Number.isSafeInteger(value.timeoutMs)||Number(value.timeoutMs)<250||Number(value.timeoutMs)>30000||!Array.isArray(value.holdings)||value.holdings.length<1||value.holdings.length>64)return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");
  let base:URL;
  try{base=new URL(value.privateBaseUrl);}catch{return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");}
  const port=Number(base.port);
  if(base.protocol!=="http:"||!["127.0.0.1","[::1]"].includes(base.hostname)||!base.port||reservedPorts.has(port)||(port>=3200&&port<=3299)||base.origin!==value.privateBaseUrl||base.username||base.password)return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");
  const holdings:Holding[]=[];
  for(const item of value.holdings){
    if(!record(item)||typeof item.origin!=="string"||typeof item.holdingSlug!=="string"||!/^[a-z0-9_-]{1,128}$/.test(item.holdingSlug))return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");
    if(item.holdingId!==undefined&&(typeof item.holdingId!=="string"||!item.holdingId))return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");
    let origin:URL;
    try{origin=new URL(item.origin);}catch{return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");}
    if(origin.protocol!=="https:"||origin.origin!==item.origin||origin.username||origin.password)return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");
    if(holdings.some(holding=>holding.holdingSlug===item.holdingSlug))return fail("QUALITY_NATIVE_READ_CONFIG_INVALID");
    holdings.push({origin:origin.origin,holdingSlug:item.holdingSlug,holdingId:typeof item.holdingId==="string"?item.holdingId:undefined});
  }
  return {base:base.origin,timeoutMs:Number(value.timeoutMs),holdings};
}

/** POST with an explicit Host header; fetch forbids overriding Host. */
function post(url:URL,headers:Record<string,string>,body:string,timeoutMs:number):Promise<{status:number;value:unknown}>{
  return new Promise((resolve,reject)=>{
   const agent=new Agent({keepAlive:false,maxSockets:1,maxTotalSockets:1,proxyEnv:{} as import("node:http").ProxyEnv});
   const outgoing=httpRequest(url,{method:"POST",agent,headers:{...headers,"content-length":String(Buffer.byteLength(body))},signal:AbortSignal.timeout(timeoutMs),maxHeaderSize:8192},incoming=>{
    const chunks:Buffer[]=[];
    incoming.on("data",chunk=>chunks.push(Buffer.from(chunk)));
    incoming.on("end",()=>{
     agent.destroy();
     const text=Buffer.concat(chunks).toString("utf8");
     let value:unknown=null;try{value=text?JSON.parse(text):null;}catch{value=null;}
     resolve({status:incoming.statusCode??502,value});
    });
    incoming.on("error",error=>{agent.destroy();reject(error);});
   });
   outgoing.on("error",error=>{agent.destroy();reject(error);});
   outgoing.end(body);
  });
}

function failure(status:number,value:unknown):ApiError{
  const error=record(value)&&record(value.error)?value.error:{};
  return new ApiError(status,typeof error.code==="string"?error.code:"QUALITY_NATIVE_READ_FAILED",typeof error.message==="string"?error.message:"The owned Quality read could not be read.");
}

/**
 * Committed owner read. The axum owner executes the allow-listed statement on
 * the registered Holding pool and returns the typed rows; this bridge emits no
 * SQL, accepts none from a caller and keeps no TypeScript fallback. Missing
 * configuration, an unregistered Holding or a failed request fails closed.
 */
export async function nativeQualityReadAll<T>(kind:string,values:readonly unknown[],holding:QualityHolding):Promise<T[]>{
  const cfg=config();
  const target=cfg.holdings.find(item=>item.holdingSlug===holding.holdingSlug&&item.holdingId===holding.holdingId);
  if(!target)return fail("QUALITY_NATIVE_READ_UNAVAILABLE");
  let response:{status:number;value:unknown};
  try{
   response=await post(new URL(`/api/v1/holdings/${encodeURIComponent(target.holdingSlug)}/quality/native-read`,cfg.base),{
    host:new URL(target.origin).host,
    origin:target.origin,
    accept:"application/json",
    "content-type":"application/json",
   },JSON.stringify({kind,values}),cfg.timeoutMs);
  }catch{return fail("QUALITY_NATIVE_READ_UNAVAILABLE");}
  if(response.status!==200)throw failure(response.status,response.value);
  const rows=record(response.value)?response.value.rows:undefined;
  if(!Array.isArray(rows)||rows.length>64||!rows.every(record))return fail("QUALITY_NATIVE_READ_RESPONSE_INVALID");
  return rows as T[];
}

/** Committed owner read returning a single row (retired `.first()` parity). */
export async function nativeQualityReadFirst<T>(kind:string,values:readonly unknown[],holding:QualityHolding):Promise<T|null>{
  const rows=await nativeQualityReadAll<T>(kind,values,holding);
  return rows.length?rows[0] as T:null;
}

type Planned = Readonly<{sql:string;values:readonly unknown[]}>;

/** Ask the owner to plan one transaction-bound read; only the kind and
 * positional values cross the wire. The reply is validated to carry exactly one
 * owner statement. */
async function plan(kind:string,values:readonly unknown[]):Promise<Planned>{
  const cfg=config();
  const target=cfg.holdings[0];
  let response:{status:number;value:unknown};
  try{
   response=await post(new URL(`/api/v1/holdings/${encodeURIComponent(target.holdingSlug)}/quality/read-plan`,cfg.base),{
    host:new URL(target.origin).host,
    origin:target.origin,
    accept:"application/json",
    "content-type":"application/json",
   },JSON.stringify({kind,values}),cfg.timeoutMs);
  }catch{return fail("QUALITY_NATIVE_READ_UNAVAILABLE");}
  const value:unknown=response.value;
  if(response.status!==200)throw failure(response.status,value);
  const statements=record(value)&&record(value.data)?value.data.statements:undefined;
  if(!Array.isArray(statements)||statements.length!==1)return fail("QUALITY_NATIVE_READ_RESPONSE_INVALID");
  const entry=statements[0];
  if(!record(entry)||typeof entry.sql!=="string"||!Array.isArray(entry.values)||entry.values.length>64||entry.values.length!==entry.sql.split("?").length-1)return fail("QUALITY_NATIVE_READ_RESPONSE_INVALID");
  return {sql:entry.sql,values:entry.values as readonly unknown[]};
}

/** Return the owner-planned SQL text and positional values to a trusted server
 * caller that composes a correlated fragment on its already-open unit. The
 * statement is selected by the Rust allow-list; no SQL is accepted from a
 * caller and no TypeScript mirror is emitted. */
export async function nativeQualityReadSql(kind:string,values:readonly unknown[]):Promise<Planned>{
  return plan(kind,values);
}

/** Transaction-bound owner read returning a single row. The caller executes the
 * planned statement on its own already-open unit so the read observes the
 * caller's uncommitted writes and stays inside the caller's locks. */
export async function nativeQualityPlanFirst<T>(kind:string,values:readonly unknown[],db:SqlDatabase,column?:string):Promise<T|null>{
  const statement=await nativeQualityReadSql(kind,values);
  return executeNativeFirst<T>(db, {sql:statement.sql,values:statement.values},column);
}

/** Transaction-bound owner read returning all rows on the caller's open unit. */
export async function nativeQualityPlanAll<T>(kind:string,values:readonly unknown[],db:SqlDatabase):Promise<SqlResult<T>>{
  const statement=await nativeQualityReadSql(kind,values);
  return executeNativeAll<T>(db, {sql:statement.sql,values:statement.values});
}

/** Plan one fixed owner lock on the mounted lock-plan route and prepare it for
 * the caller's already-open unit. The caller batches the statement in its
 * existing lock order; no SQL or bind value is accepted from the wire. */
export async function nativeQualityLock(kind:string,db:SqlDatabase):Promise<SqlStatement[]>{
  if(!/^quality_lock_[a-z0-9_]{1,100}$/.test(kind))return fail("QUALITY_LOCK_PLAN_INVALID");
  const cfg=config();
  const target=cfg.holdings[0];
  let response:{status:number;value:unknown};
  try{
   response=await post(new URL(`/api/v1/holdings/${encodeURIComponent(target.holdingSlug)}/quality/lock-plan`,cfg.base),{
    host:new URL(target.origin).host,
    origin:target.origin,
    accept:"application/json",
    "content-type":"application/json",
   },JSON.stringify({kind,values:[]}),cfg.timeoutMs);
  }catch{return fail("QUALITY_NATIVE_READ_UNAVAILABLE");}
  const value:unknown=response.value;
  if(response.status!==200)throw failure(response.status,value);
  const statements=record(value)&&record(value.data)?value.data.statements:undefined;
  if(!Array.isArray(statements)||statements.length!==1)return fail("QUALITY_LOCK_PLAN_RESPONSE_INVALID");
  const entry=statements[0];
  if(!record(entry)||typeof entry.sql!=="string"||!Array.isArray(entry.values)||entry.values.length)return fail("QUALITY_LOCK_PLAN_RESPONSE_INVALID");
  return [nativeStatement(db, {sql:entry.sql,values:[]})];
}

type GuardContext = Readonly<{holdingId?:string;companyId?:string;db?:SqlDatabase;key?:string;now?:number}>;

/** One closed attachment CAS guard as a native write descriptor. Planning is
 * deferred to run() time: the Workflow batch boundary attaches its caller
 * context first, then this descriptor asks the Quality owner for the exact
 * guard statement and delegates to the unchanged Workflow assertion on that
 * same open unit. No guard SQL is ever composed in TypeScript. Caller-unit
 * flushes supply `{holdingId, companyId, db, key, now}` through withContext
 * (spread-merged); forward it merged with the creation defaults so the
 * assertion executes on that unit. Without a caller context the inner
 * descriptor is left untouched, preserving the prior fallback exactly. */
export function nativeQualityGuardAssertion(
  db:SqlDatabase,
  commandId:string,
  step:string,
  kind:string,
  values:readonly unknown[],
):SqlStatement{
  let context:GuardContext|undefined;
  const execute=async():Promise<SqlResult<Record<string,unknown>>>=>{
   const statement=await nativeQualityReadSql(kind,values);
   const guard=assertionPlan(context?.db ?? db,context?.key ?? commandId,step,{sql:statement.sql,values:statement.values});
   if(!context)return guard.run();
   return guard.withContext({...context,db:context.db ?? db,key:context.key ?? commandId,now:context.now ?? Date.now()}).run();
  };
  const descriptor={
   __nativeWrite:true,
   kind,
   values,
   withContext(next:GuardContext){context={...context,...next};return descriptor;},
   bind(){return descriptor;},
   run(){return execute();},
   async first<T>(){await execute();return null as T|null;},
   async all<T>(){await execute();return {results:[] as T[],success:true,meta:{changes:0,duration:0}} as SqlResult<T>;},
   async raw<T>(){return [] as T[];},
  };
  return descriptor as unknown as SqlStatement;
}

/** One closed owner write as a native write descriptor, mirroring the guard
 * descriptor above: planning is deferred to run() time through the same
 * owner plan route, then the planned statement executes with run semantics
 * on the caller's already-open unit. Values are complete at construction,
 * so bind() is a no-op self-return exactly as on the guard descriptor.
 * Caller-unit flushes supply their context through withContext
 * (spread-merged); the write executes on `context.db` when supplied, else
 * the creation db. */
export function nativeQualityWriteStatement(
  db:SqlDatabase,
  kind:string,
  values:readonly unknown[],
):SqlStatement{
  let context:GuardContext|undefined;
  const execute=async():Promise<SqlResult<Record<string,unknown>>>=>{
   const statement=await nativeQualityReadSql(kind,values);
   return executeNativeRun<Record<string,unknown>>(context?.db ?? db,{sql:statement.sql,values:statement.values});
  };
  const descriptor={
   __nativeWrite:true,
   kind,
   values,
   withContext(next:GuardContext){context={...context,...next};return descriptor;},
   bind(){return descriptor;},
   run(){return execute();},
   async first<T>(){return ((await execute()).results[0] as T|undefined) ?? null as T|null;},
   async all<T>(){return (await execute()) as unknown as SqlResult<T>;},
   async raw<T>(){return [] as T[];},
  };
  return descriptor as unknown as SqlStatement;
}
