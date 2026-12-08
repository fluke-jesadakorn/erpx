import 'server-only';
import {nativeFinanceReadAll,nativeFinanceReadFirst,nativeFinanceReadScalarFirst,FINANCE_RD_ASSET_FINANCIAL_OWNER_IMAGE,FINANCE_RD_ASSET_FINANCIAL_RETAINED_IMAGE,FINANCE_RD_ASSET_JOURNAL_IDS,FINANCE_RD_ASSET_FINANCIAL_INVALID,FINANCE_RD_ASSETS_FINANCIAL_REFERENCE_IMAGE} from './native-finance-read';
import {nativeFinanceLock,FINANCE_LOCK_ASSETS_FINANCE_SRE,FINANCE_LOCK_ASSETS_FINANCE_SHARE,FINANCE_LOCK_CHARTS_DIMENSIONS_SHARE,FINANCE_LOCK_JOURNALS_MONEY_SRE,FINANCE_LOCK_JOURNALS_MONEY_SHARE} from './native-finance-lock';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {assetsFinancialPhysicalSource} from '@erpx/assets-server/public/financial-workflow-sources';
/** Query-free writer-safe leases for the closed financial asset owner unit.
 * No capability is inferred from these physical table declarations. */
export async function assetsFinancialFinanceSourceLocks(database:SqlDatabase,write=false){return [
 ...(await nativeFinanceLock(write?FINANCE_LOCK_ASSETS_FINANCE_SRE:FINANCE_LOCK_ASSETS_FINANCE_SHARE, [], database)),
 ...(await nativeFinanceLock(FINANCE_LOCK_CHARTS_DIMENSIONS_SHARE, [], database)),
 ...(await nativeFinanceLock(write?FINANCE_LOCK_JOURNALS_MONEY_SRE:FINANCE_LOCK_JOURNALS_MONEY_SHARE, [], database)),
];}
export async function assetsFinancialReferences(database:SqlDatabase,actor:WorkContext){
 const row=await nativeFinanceReadFirst<string>(FINANCE_RD_ASSETS_FINANCIAL_REFERENCE_IMAGE,Array.from({length:10},()=>actor.companyId),database);
 if(!row)throw new ApiError(503,'ASSETS_FINANCIAL_SOURCE_UNAVAILABLE','The original Asset financial references are unavailable.');return row;
}
/** Owner rows and direct original money evidence are complete before the
 * deferred book/capture projection. They must remain exact through that flush. */
export async function assetsFinancialOwnerImage(database:SqlDatabase,actor:WorkContext,assetId:string){
 return nativeFinanceReadScalarFirst<string>(FINANCE_RD_ASSET_FINANCIAL_OWNER_IMAGE,[assetId,actor.companyId,actor.companyId,assetId,assetId,assetId],database,'image');
}
/** Preserve known old journals, secondary books and immutable captures exactly;
 * the command may add only its own new original Finance posting graph. */
export async function assetsFinancialJournalIds(database:SqlDatabase,actor:WorkContext,assetId:string){return (await nativeFinanceReadAll<{id:string}>(FINANCE_RD_ASSET_JOURNAL_IDS,[assetId,actor.companyId,assetId,actor.companyId,assetId,actor.companyId,assetId,actor.companyId,assetId,actor.companyId],database)).results.map(row=>row.id);}
export async function assetsFinancialRetainedJournalImage(database:SqlDatabase,actor:WorkContext,ids:string[]){
 const value=await nativeFinanceReadFirst<{image:string;invalid:boolean}>(FINANCE_RD_ASSET_FINANCIAL_RETAINED_IMAGE,[JSON.stringify(ids),actor.companyId,actor.companyId,actor.companyId,actor.companyId],database);
 if(!value)throw new ApiError(503,'ASSETS_FINANCIAL_SOURCE_UNAVAILABLE','The original Asset financial history is unavailable.');return value;
}
export async function assetsFinancialOriginalSource(database:SqlDatabase,actor:WorkContext,assetId:string){
 const [owner,physical,ids]=await Promise.all([assetsFinancialOwnerImage(database,actor,assetId),assetsFinancialPhysicalSource(database,actor.companyId,assetId),assetsFinancialJournalIds(database,actor,assetId)]),journals=await assetsFinancialRetainedJournalImage(database,actor,ids);
 const invalid=(await nativeFinanceReadFirst<{invalid:boolean}>(FINANCE_RD_ASSET_FINANCIAL_INVALID,Array.from({length:6},()=>[assetId,actor.companyId]).flat(),database))?.invalid ?? null;
 if(invalid||physical.invalid||journals.invalid)throw new ApiError(409,'ASSETS_FINANCIAL_SOURCE_CHANGED','The original Asset financial/physical owner relationship requires review.');
 return {owner,physical,ids,journals};
}
