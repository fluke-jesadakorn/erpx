import 'server-only';
import {createHash} from 'node:crypto';
import type {PostgresDatabase} from '@erpx/platform-runtime-server/public/runtime/postgres';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {packageSettlementSource,type PackageSettlementSourceLock} from '@erpx/commercial-server/public/package-settlement-sources';
import {assertMarketingPackageObligationSources} from '@erpx/marketing-server/public/package-obligations';
import {crmFinanceSourceReadLocks} from '@erpx/finance-server/public/crm-purchase-sources';
import {crmHotelSourceReadLocks} from '@erpx/pms-server/public/crm-purchase-sources';
import {nativeCrmReadAll,nativeCrmLock,CRM_LOCK_MARKETING_PACKAGE_OBLIGATIONS,CRM_RD_MARKETING_PACKAGE_OBLIGATIONS} from './native-crm-read';
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};const sources=new WeakMap<SqlDatabase,string>();
export async function lockMarketingCRMPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await database.batch([...crmFinanceSourceReadLocks(database),...crmHotelSourceReadLocks(database),...await nativeCrmLock(CRM_LOCK_MARKETING_PACKAGE_OBLIGATIONS,[],database)]);sources.set(database,companyId);}
/** Completed Marketing delivery belongs to base Sales thereafter. The exact
 * original parent/child receipts and captured creation event end this add-on's
 * obligation; an unrelated open Sales lead cannot block its withdrawal. */
export async function marketingCRMPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 owner.assertActiveTransaction(database);if(sources.get(database)!==input.companyId)throw Error('MARKETING_CRM_PACKAGE_OBLIGATION_SOURCE_REQUIRED');assertMarketingPackageObligationSources(owner,database,input.companyId);if(input.moduleId!=='crm'||input.packageId!=='sales-marketing'||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error('MARKETING_CRM_PACKAGE_OBLIGATION_SCOPE_REQUIRED');
 const facts=(await nativeCrmReadAll<{kind:string;id:string;fact:unknown;pending:boolean}>(CRM_RD_MARKETING_PACKAGE_OBLIGATIONS,[input.companyId],database)).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:'crm',observedAt:input.now,revision:createHash('sha256').update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest('hex'),outstanding:facts.filter(fact=>fact.pending).length};
}
