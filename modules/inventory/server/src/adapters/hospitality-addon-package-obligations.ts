import "server-only";
import {hospitalityOwnerProjectionSources as commerce,hospitalitySettlementReferenceReadLocks} from "@erpx/commerce-server/public/hospitality-owner-projection-sources";
import { createHash } from "node:crypto";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { packageSettlementSource,type PackageSettlementSourceLock } from "@erpx/commercial-server/public/package-settlement-sources";
import { assertPosAddonPackageObligationSources,posAddonPackageSettlementSources } from "@erpx/pos-server/public/addon-package-obligations";
import { assertPmsAddonPackageObligationSources,pmsAddonPackageSettlementSources } from "@erpx/pms-server/public/addon-package-obligations";
import {INVENTORY_LOCK_HOSPITALITY_STOCK,nativeInventoryLock,nativeInventoryReadAll,INVENTORY_RD_HOSPITALITY_ADDON_POS_RESTAURANT,INVENTORY_RD_HOSPITALITY_ADDON_POS_HOTEL,INVENTORY_RD_HOSPITALITY_ADDON_PMS_MINIBAR} from './native-inventory-read';

type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockHospitalityAddonInventoryPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){
  const {database,companyId}=packageSettlementSource(owner,lock);
  await database.batch(hospitalitySettlementReferenceReadLocks(database));
  await database.batch(await nativeInventoryLock(INVENTORY_LOCK_HOSPITALITY_STOCK,[],database));
  sources.set(database,companyId);
}
export async function hospitalityAddonInventoryPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
  owner.assertActiveTransaction(database);
  if(sources.get(database)!==input.companyId)throw new Error('HOSPITALITY_ADDON_INVENTORY_SOURCE_REQUIRED');
  if(input.moduleId!=='inventory'||!['pos-restaurant','pos-hotel-charge','pms-minibar-linen'].includes(input.packageId)||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw new Error('HOSPITALITY_ADDON_INVENTORY_SCOPE_REQUIRED');
  const posSource=input.packageId!=='pms-minibar-linen',pmsSource=input.packageId==='pms-minibar-linen';
  if(posSource)assertPosAddonPackageObligationSources(owner,database,input.companyId,input.packageId);
  if(pmsSource)assertPmsAddonPackageObligationSources(owner,database,input.companyId,input.packageId);
  const posKind=posSource?(input.packageId==='pos-restaurant'?INVENTORY_RD_HOSPITALITY_ADDON_POS_RESTAURANT:INVENTORY_RD_HOSPITALITY_ADDON_POS_HOTEL):null;
  const pmsKind=pmsSource?INVENTORY_RD_HOSPITALITY_ADDON_PMS_MINIBAR:null;
  const posFacts=posKind?(await nativeInventoryReadAll<{pending:boolean}>(posKind,[input.companyId,input.packageId],database)).results:[];
  const pmsFacts=pmsKind?(await nativeInventoryReadAll<{pending:boolean}>(pmsKind,[input.companyId,input.packageId],database)).results:[];
  const facts=[...posFacts,...pmsFacts];
  return {companyId:input.companyId,packageId:input.packageId,moduleId:'inventory',observedAt:input.now,revision:createHash('sha256').update(JSON.stringify({companyId:input.companyId,packageId:input.packageId,packageVersion:input.packageVersion,facts})).digest('hex'),outstanding:facts.filter(fact=>fact.pending!==false).length};
}
