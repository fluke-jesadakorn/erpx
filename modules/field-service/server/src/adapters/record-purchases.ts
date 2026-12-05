import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {executeNativeFirst} from "@erpx/platform-runtime-server/public/native-plan";
import contract from "./record-probe-sources.json" with { type: "json" };

// Partition identity only. The retained generic Records engine cannot evaluate
// Field authorization or execute Field mutations. Actual Field Records source
// reads and guards belong to the native same-transaction composition.
// removalTaskId=retire.records.registry-fallback: retained. The generic Records
// engine still routes field_service through listRecords/getRecord/searchReferences;
// migration 1095 preserved legacy workspace_records images for Field previews.
// Removing this partition before that engine is retired would re-expose those
// rows. The exact read probes are owned by the Rust `erpx-server-field-service`
// owner in `record-probe-sources.json` (bound into Rust with `include_str!` and
// exposed by `public::record_probe::field_record_probe`); this module carries no
// SQL literal and accepts no caller-supplied relation or statement. The fixed
// single-record guard executes through the platform native-plan transport on the
// caller's already-open Holding unit; the scope fragment stays a cross-owner
// builder for the generic Records WHERE composition.
const probes=contract as {
  readonly sourceReadScopeProbe:string;
  readonly workspaceRecordProbe:string;
};
export async function serviceSourceReadScope(_database:SqlDatabase,_actor:WorkContext,_surface:"records"){
 void _database;void _actor;void _surface;
 return {where:`(workspace_records.module_id<>'field_service' AND NOT EXISTS(${probes.sourceReadScopeProbe}))`,args:[] as (string|number|null)[]};
}
/** Fail closed for old generic/aliased workspace documents. An HTTP Field read
 * must never substitute for a native transactional Records guard. Remove this
 * partition adapter with the remaining generic Records engine. */
export async function requireServiceWorkspaceRecordRead(database:SqlDatabase,_actor:WorkContext,moduleId:string,id:string){
 void _actor;
 if(moduleId==="field_service"||await executeNativeFirst(database,{sql:probes.workspaceRecordProbe,values:[id]}))
  throw new ApiError(503,"FIELD_RECORD_SOURCE_NATIVE_UNIT_REQUIRED","This Field document requires the native Records transaction.");
}
/** Native source-record consumers use the same current source in their
 * versioned guard, including purchase changes after the initial read. */
export async function serviceMetricHistoryAccess(_database:SqlDatabase,actor:WorkContext){
 void _database;const allowed=await (await import('./native-executive')).nativeFieldReportAccess(actor);
 return {"open-service-orders":allowed,"service-billing-releases":allowed,"field-visit-completion":allowed};
}
