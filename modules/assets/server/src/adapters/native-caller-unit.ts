import "server-only";
import contract from "./asset-caller-unit-plans.json" with {type:"json"};
import {nativeStatement} from "@erpx/platform-runtime-server/public/native-plan";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";

/** Closed owner kinds shared with the Rust `caller_unit_plans` registry. The
 * statement text is the Rust-bound JSON contract; this port only validates the
 * kind and its exact bind count, then prepares it on the caller's open unit so
 * the caller's unit still owns the guard, CAS step or lock. */
export const ASSET_PLAN_ATTACHMENT_VERSION_GUARD = "attachmentVersionGuard";
export const ASSET_PLAN_ATTACHMENT_VERSION_STEP = "attachmentVersionStep";
export const ASSET_PLAN_FINANCIAL_PHYSICAL_LOCK = "financialPhysicalLock";
export type AssetCallerUnitKind=typeof ASSET_PLAN_ATTACHMENT_VERSION_GUARD|typeof ASSET_PLAN_ATTACHMENT_VERSION_STEP|typeof ASSET_PLAN_FINANCIAL_PHYSICAL_LOCK;
const plans:Readonly<Record<AssetCallerUnitKind,string>> = contract;
const arity:Readonly<Record<AssetCallerUnitKind,number>> = {[ASSET_PLAN_ATTACHMENT_VERSION_GUARD]:3,[ASSET_PLAN_ATTACHMENT_VERSION_STEP]:3,[ASSET_PLAN_FINANCIAL_PHYSICAL_LOCK]:0};
const invalid=():never=>{throw new Error("ASSET_CALLER_UNIT_PLAN_INVALID");};
export function assetCallerUnitPlan(kind:AssetCallerUnitKind,values:readonly unknown[]=[]):Readonly<{sql:string;values:readonly unknown[]}>{
 const sql=plans[kind];if(!sql)return invalid();
 if((sql.split("?").length-1)!==arity[kind]||values.length!==arity[kind])return invalid();
 return {sql,values:[...values]};
}
export function assetCallerUnitStatement(database:SqlDatabase,kind:AssetCallerUnitKind,values:readonly unknown[]=[]):SqlStatement{
 return nativeStatement(database,assetCallerUnitPlan(kind,values));
}
