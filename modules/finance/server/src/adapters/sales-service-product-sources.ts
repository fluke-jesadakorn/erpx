import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {commerceFinanceJoinedFacts} from '@erpx/finance-server/adapters/commerce-joined-facts';
import {nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_MONEY_TXN_SNAPSHOT_SOURCE,FINANCE_RD_SALES_SERVICE_REFERENCE_IMAGE} from './native-finance-read';
import {nativeFinanceLockEffect,FINANCE_LOCK_PRODUCT_SALES_DEFAULTS_SHARE,FINANCE_LOCK_PRODUCT_MONEY_SNAPSHOTS_SRE,FINANCE_LOCK_MONEY_SNAPSHOTS_SHARE} from './native-finance-lock';
/** Private original quote fields captured by the original Commerce application.
 * This is not an input or a caller-selected source authority. */
export type SalesServiceProductMoney={
 input:{sourceType:string;sourceId:string;amountKind:string;transactionDate:string;currency:string;currencyScale:number;amountUnits:string};
 amountUnits:string;usdUnits:string;currencyScale:number;rateId:string|null;usedLatestFallback:boolean;
};
export function salesServiceProductFinanceLeases(database:SqlDatabase,write=true){return [
 nativeFinanceLockEffect(FINANCE_LOCK_PRODUCT_SALES_DEFAULTS_SHARE,[],database),
 nativeFinanceLockEffect(write?FINANCE_LOCK_PRODUCT_MONEY_SNAPSHOTS_SRE:FINANCE_LOCK_MONEY_SNAPSHOTS_SHARE,[],database),
];}
/** The existing Finance settings reader remains authoritative for the actual
 * document currency, approved defaults and active chart. No collections escape. */
export async function salesServiceProductFinanceSource(database:SqlDatabase,companyId:string){
 const effective=await commerceFinanceJoinedFacts(database).readCommerceSettings1({companyId});
 const reference=await nativeFinanceReadFirst<string>(FINANCE_RD_SALES_SERVICE_REFERENCE_IMAGE,[companyId,companyId,companyId,companyId,companyId,companyId],database);
 return {effective,image:JSON.stringify([effective,reference])};
}
type MoneyRow={company_id:string;source_type:string;source_id:string;amount_kind:string;transaction_date:string;currency:string;currency_scale:number;amount_units:string;usd_units:string;fx_rate_id:string|null;used_latest_fallback:boolean;captured_at:number;source:string};
export async function salesServiceProductMoneySource(database:SqlDatabase,companyId:string,productId:string){
 return (await nativeFinanceReadAll<MoneyRow>(FINANCE_RD_MONEY_TXN_SNAPSHOT_SOURCE,[companyId,`${productId}:1`],database)).results;
}
export function salesServiceProductMoneyMatches(rows:Awaited<ReturnType<typeof salesServiceProductMoneySource>>,companyId:string,productId:string,expected:SalesServiceProductMoney){
 const row=rows[0],input=expected.input,source=row?JSON.parse(row.source) as Record<string,unknown>:null;
 const nativeQuote=source&&['original_source_type','original_source_id','original_amount_kind','carried_source_type','carried_source_id','carried_amount_kind','carried_allocation_offset_units'].every(field=>source[field]===null);
 return !!nativeQuote&&rows.length===1&&row.company_id===companyId&&row.source_type==='commerce_product_revision'&&input.sourceType===row.source_type&&row.source_id===`${productId}:1`&&input.sourceId===row.source_id&&row.amount_kind==='unit_price'&&input.amountKind===row.amount_kind&&row.transaction_date===input.transactionDate&&row.currency===input.currency&&Number(row.currency_scale)===expected.currencyScale&&Number(row.currency_scale)===input.currencyScale&&row.amount_units===expected.amountUnits&&row.amount_units===input.amountUnits&&row.usd_units===expected.usdUnits&&row.fx_rate_id===expected.rateId&&row.used_latest_fallback===expected.usedLatestFallback&&Number.isSafeInteger(Number(row.captured_at));
}
