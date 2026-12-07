import {nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_COMMERCE_EDITED_PARTY_KIND,FINANCE_RD_COMMERCE_PARTY_KIND,FINANCE_RD_COMMERCE_FX_ACCOUNTS} from './native-finance-read';
import { columnByIdSql } from './finance-read-tail-r53-sql';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {commerceEntrypointReadSources} from '@erpx/commerce-server/public/entrypoint-facts';
export function commerceEntrypointFinanceFacts(db:SqlDatabase){return {
 partyKind:(id:string,companyId:string)=>nativeFinanceReadFirst<{kind:string}>(FINANCE_RD_COMMERCE_PARTY_KIND,[id,companyId],db),
 editedPartyKind:(id:string,companyId:string)=>nativeFinanceReadFirst<{kind:string}>(FINANCE_RD_COMMERCE_EDITED_PARTY_KIND,[id,companyId],db),
 fxAccounts:(companyId:string)=>nativeFinanceReadAll<Record<string,string|number|null>>(FINANCE_RD_COMMERCE_FX_ACCOUNTS,[companyId],db)
};}
