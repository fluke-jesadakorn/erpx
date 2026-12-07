import 'server-only';
import {FINANCE_RD_SALES_EDITOR_CUSTOMERS,nativeFinanceReadAll} from './native-finance-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {commerceFinanceJoinedFacts} from '@erpx/finance-server/adapters/commerce-joined-facts';
import {nativeFinanceLockEffect,FINANCE_LOCK_SALES_EDITOR_SOURCES_SHARE} from './native-finance-lock';
export function salesEditorFinanceSourceReadLocks(database:SqlDatabase){return [nativeFinanceLockEffect(FINANCE_LOCK_SALES_EDITOR_SOURCES_SHARE,[],database)];}

/** The Sales editor needs customer labels and its original posting currency.
 * Supplier, balance, bank and other Finance reference images stay on the server. */
export async function salesEditorFinanceReferences(database:SqlDatabase,companyId:string){
 const configuration=await commerceFinanceJoinedFacts(database).readCommerceSettings1({companyId});
 if(!configuration)return null;
 const currency=String(configuration.currency),customers=(await nativeFinanceReadAll<{id:string;name:string;kind:string;status:string;currency:string}>(FINANCE_RD_SALES_EDITOR_CUSTOMERS, [companyId,currency], database)).results;
 return {currency,customers};
}
