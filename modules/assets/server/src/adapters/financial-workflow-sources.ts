import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {hasPermission} from '@erpx/identity-access-ui/lib/permissions';
import {hasModuleAccess} from '@erpx/platform-catalogue/module-access';
import {assetProjectionFromSql,assetSelectProjectionSql} from "./asset-scope-tuple";
import {assetCallerUnitStatement,ASSET_PLAN_FINANCIAL_PHYSICAL_LOCK} from "./native-caller-unit";
import {ASSETS_RD_FINANCIAL_PHYSICAL_LINKS,ASSETS_RD_FINANCIAL_PHYSICAL_SOURCE,nativeAssetsReadAll,nativeAssetsReadFirst} from "./native-assets-read";
/** Exact native physical links and original retirement/Maintenance sources.
 * No physical record is created or relabelled by the Finance continuation. */
/** Canonical owner-local fixed JSON aggregate for the physical lineage sources.
 * Assets, events, finance links and Maintenance work share this one literal so
 * the TS read tail carries no duplicate statement. Callers pass only fixed
 * aliases and owner-owned FROM fragments; no SQL is accepted from a request. */
export const assetPhysicalAggSql = (alias:string,from:string) =>
  `(${assetProjectionFromSql(`jsonb_agg(to_jsonb(${alias}) ORDER BY ${alias}.id)`,` ${from}`)})`;
/** Canonical owner-local source-image witness. The physical lineage and the
 * purchase owner source share this one literal so the TS read tail carries no
 * duplicate image statement. Callers pass only a fixed JSON projection and an
 * owner-owned tail; no SQL or relation name is accepted from a request. */
export const assetSourceImageSql = (projection:string,tail="") =>
  assetSelectProjectionSql(projection,`::text image${tail}`);
/** Canonical owner-local Finance-link keyed asset read. The physical lineage
 * witness and the Finance-visible asset links share this one statement so the
 * TS read tail carries no duplicate literal. Callers pass only a fixed
 * projection, an optional table alias and an owner-owned tail; no SQL or
 * relation name is accepted from a request. */
export const assetFinanceLinkReadSql = (projection:string,alias="",tail="") => {
  const qualifier=alias?`${alias}.`:"";
  return assetProjectionFromSql(projection,` operational_assets${alias?` ${alias}`:""}`,` WHERE ${qualifier}company_id=? AND ${qualifier}finance_asset_id=?${tail}`);
};
export function assetsFinancialPhysicalSourceLocks(database:SqlDatabase){return [assetCallerUnitStatement(database,ASSET_PLAN_FINANCIAL_PHYSICAL_LOCK)];}
export async function assetsFinancialPhysicalSource(database:SqlDatabase,companyId:string,financeAssetId:string){
 const value=await nativeAssetsReadFirst<{image:string;invalid:boolean}>(ASSETS_RD_FINANCIAL_PHYSICAL_SOURCE,{companyId,financeAssetId},database);
 if(!value)throw Error('Original physical Asset source unavailable');return value;
}
export async function assetsFinancialPhysicalLinks(database:SqlDatabase,actor:WorkContext,financeAssetId:string){
 if(!hasPermission(actor,'records.read')||!hasModuleAccess(actor.modules,'assets'))return [];
 return (await nativeAssetsReadAll<{id:string;code:string;name:string;status:string;version:number}>(ASSETS_RD_FINANCIAL_PHYSICAL_LINKS,{companyId:actor.companyId,financeAssetId,branchId:actor.branchId,departmentId:actor.departmentId},database)).results;
}
