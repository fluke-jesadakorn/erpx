import "server-only";
import lockPlans from "./quality-lock-plans.json" with {type: "json"};
import {nativeStatement} from "@erpx/platform-runtime-server/public/native-plan";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";

/** Owner lock kinds shared with the Rust `native_quality_lock_sql` registry. */
export const QUALITY_LOCK_ATTACHMENT_SPECS = "quality_lock_attachment_specs";
export const QUALITY_LOCK_ATTACHMENT_READ_SOURCES = "quality_lock_attachment_read_sources";
export const QUALITY_LOCK_COMMERCE_HOLDS = "quality_lock_commerce_holds";
export const QUALITY_LOCK_COMMERCE_SPECS = "quality_lock_commerce_specs";
export const QUALITY_LOCK_MANUFACTURING_OBLIGATIONS = "quality_lock_manufacturing_obligations";
export const QUALITY_LOCK_PURCHASE_SOURCES = "quality_lock_purchase_sources";
export const QUALITY_LOCK_SALES_SETTLEMENT = "quality_lock_sales_settlement";
export const QUALITY_LOCK_SUPPLY_OBLIGATIONS = "quality_lock_supply_obligations";

const plans = lockPlans as Readonly<Record<string,string>>;

/** Synchronous owner-contract lock plan for callers that must return a batch
 * synchronously. The statement text is the Rust-bound JSON contract; the
 * platform helper prepares it on the caller's open unit. Async callers use
 * `nativeQualityLock` from `./native-quality-read` instead. */
export function nativeQualityLockContract(kind:string,database:SqlDatabase):SqlStatement[]{
 if(!/^quality_lock_[a-z0-9_]{1,100}$/.test(kind)||!Object.hasOwn(plans,kind))
  throw new ApiError(503,"QUALITY_LOCK_PLAN_UNAVAILABLE","The native Quality lock plan is unavailable.");
 return [nativeStatement(database,{sql:plans[kind],values:[]})];
}
