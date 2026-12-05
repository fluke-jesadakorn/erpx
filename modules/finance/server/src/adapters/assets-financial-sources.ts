import { jsonbArrayTextSql } from './finance-read-tail-r44-sql';
import {BOOKS_AGGREGATE_IMAGE_SQL} from './finance-read-tail-r43-sql';
import { aggByCompany } from './finance-read-tail-r20-sql';
import 'server-only';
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
 const row=await database.prepare(`SELECT jsonb_build_object('charts',${aggByCompany('c','finance_charts','id')},'accounts',${aggByCompany('a','finance_accounts','id')},'periods',${aggByCompany('p','finance_periods','id')},'dimensions',${aggByCompany('d','finance_dimension_definitions','id')},'dimensionValues',${aggByCompany('v','finance_dimension_values','dimension_id,code')},'bookRules',${aggByCompany('b','finance_book_rules','id')},'bookMappings',${aggByCompany('m','finance_book_account_mappings','rule_id,primary_account_id','','finance_book_account_mappings m JOIN finance_book_rules b ON b.id=m.rule_id','b')},'moneySettings',(SELECT to_jsonb(s) FROM company_money_settings s WHERE s.company_id=?),'scales',${aggByCompany('s','company_currency_scales','currency')},'rates',${aggByCompany('r','company_fx_rates','id')})::text image`).bind(...Array.from({length:10},()=>actor.companyId)).first<string>('image');
 if(!row)throw new ApiError(503,'ASSETS_FINANCIAL_SOURCE_UNAVAILABLE','The original Asset financial references are unavailable.');return row;
}
/** Owner rows and direct original money evidence are complete before the
 * deferred book/capture projection. They must remain exact through that flush. */
export async function assetsFinancialOwnerImage(database:SqlDatabase,actor:WorkContext,assetId:string){
 return database.prepare(`WITH source AS MATERIALIZED(SELECT a.* FROM finance_assets a WHERE a.id=? AND a.company_id=?),disposals AS MATERIALIZED(SELECT d.* FROM finance_asset_disposals d JOIN source a ON a.id=d.asset_id)
 SELECT jsonb_build_object('asset',(SELECT to_jsonb(a) FROM source a),'events',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.id) FROM finance_asset_events e JOIN source a ON a.id=e.asset_id),'depreciations',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM finance_asset_depreciations d JOIN source a ON a.id=d.asset_id),'disposals',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM disposals d),'policies',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.id) FROM finance_asset_policy_editions p JOIN source a ON a.id=p.asset_id),'runs',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.id) FROM finance_asset_policy_runs p JOIN source a ON a.id=p.asset_id),'money',${aggByCompany('m','money_transaction_snapshots','source_type,source_id,amount_kind',` AND ((m.source_type='finance_asset' AND m.source_id=?) OR (m.source_type IN('finance_asset_revision','asset_depreciation') AND left(m.source_id,length(?)+1)=?||':') OR (m.source_type='asset_disposal' AND m.source_id IN(SELECT id FROM disposals)))`)})::text image`).bind(assetId,actor.companyId,actor.companyId,assetId,assetId,assetId).first<string>('image');
}
/** Preserve known old journals, secondary books and immutable captures exactly;
 * the command may add only its own new original Finance posting graph. */
export async function assetsFinancialJournalIds(database:SqlDatabase,actor:WorkContext,assetId:string){return (await database.prepare(`SELECT activation_journal_id id FROM finance_assets WHERE id=? AND company_id=? AND activation_journal_id IS NOT NULL UNION SELECT journal_id id FROM finance_asset_disposals WHERE asset_id=? AND company_id=? AND journal_id IS NOT NULL UNION SELECT journal_id id FROM finance_asset_depreciations WHERE asset_id=? AND company_id=? UNION SELECT run_journal.value->>'id' id FROM finance_asset_policy_runs p CROSS JOIN LATERAL jsonb_array_elements(p.journal_ids_json::jsonb) AS run_journal(value) WHERE p.asset_id=? AND p.company_id=? UNION SELECT jsonb_array_elements_text(p.reversal_ids_json::jsonb) id FROM finance_asset_policy_runs p WHERE p.asset_id=? AND p.company_id=? ORDER BY id`).bind(assetId,actor.companyId,assetId,actor.companyId,assetId,actor.companyId,assetId,actor.companyId,assetId,actor.companyId).all<{id:string}>()).results.map(row=>row.id);}
export async function assetsFinancialRetainedJournalImage(database:SqlDatabase,actor:WorkContext,ids:string[]){
 const value=await database.prepare(`WITH primary_ids AS MATERIALIZED(${jsonbArrayTextSql(' id')}),books AS MATERIALIZED(SELECT b.* FROM finance_book_postings b JOIN primary_ids p ON p.id=b.primary_journal_id),adjustments AS MATERIALIZED(SELECT a.* FROM finance_book_adjustments a JOIN primary_ids p ON p.id=a.primary_journal_id),all_ids AS MATERIALIZED(SELECT id FROM primary_ids UNION SELECT secondary_journal_id FROM books UNION SELECT journal_id FROM adjustments WHERE journal_id IS NOT NULL UNION SELECT reversal_journal_id FROM adjustments WHERE reversal_journal_id IS NOT NULL)
 SELECT jsonb_build_object('journals',(SELECT jsonb_agg(to_jsonb(j) ORDER BY j.id) FROM finance_journals j JOIN all_ids p ON p.id=j.id),'lines',(SELECT jsonb_agg(to_jsonb(l) ORDER BY l.id) FROM finance_journal_lines l JOIN all_ids p ON p.id=l.journal_id),'captures',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.id) FROM finance_financial_events e JOIN all_ids p ON p.id=e.journal_id),'books',(${BOOKS_AGGREGATE_IMAGE_SQL}),'adjustments',(SELECT jsonb_agg(to_jsonb(a) ORDER BY a.id) FROM adjustments a))::text image,
 EXISTS(SELECT 1 FROM all_ids p LEFT JOIN finance_journals j ON j.id=p.id AND j.company_id=? WHERE j.id IS NULL) OR EXISTS(SELECT 1 FROM books b WHERE b.company_id<>?) OR EXISTS(SELECT 1 FROM adjustments a WHERE a.company_id<>?) OR EXISTS(SELECT 1 FROM finance_financial_events e JOIN all_ids p ON p.id=e.journal_id WHERE e.company_id<>?) invalid`).bind(JSON.stringify(ids),actor.companyId,actor.companyId,actor.companyId,actor.companyId).first<{image:string;invalid:boolean}>();
 if(!value)throw new ApiError(503,'ASSETS_FINANCIAL_SOURCE_UNAVAILABLE','The original Asset financial history is unavailable.');return value;
}
export async function assetsFinancialOriginalSource(database:SqlDatabase,actor:WorkContext,assetId:string){
 const [owner,physical,ids]=await Promise.all([assetsFinancialOwnerImage(database,actor,assetId),assetsFinancialPhysicalSource(database,actor.companyId,assetId),assetsFinancialJournalIds(database,actor,assetId)]),journals=await assetsFinancialRetainedJournalImage(database,actor,ids);
 const invalid=await database.prepare(`SELECT EXISTS(SELECT 1 FROM finance_assets a LEFT JOIN finance_accounts c ON c.id=a.account_id AND c.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND c.id IS NULL) OR EXISTS(SELECT 1 FROM finance_asset_disposals d JOIN finance_assets a ON a.id=d.asset_id WHERE a.id=? AND a.company_id=? AND d.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_events e JOIN finance_assets a ON a.id=e.asset_id WHERE a.id=? AND a.company_id=? AND e.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_depreciations d JOIN finance_assets a ON a.id=d.asset_id WHERE a.id=? AND a.company_id=? AND d.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_policy_editions p JOIN finance_assets a ON a.id=p.asset_id WHERE a.id=? AND a.company_id=? AND p.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_policy_runs r JOIN finance_assets a ON a.id=r.asset_id JOIN finance_asset_policy_editions p ON p.id=r.policy_id WHERE a.id=? AND a.company_id=? AND (r.company_id<>a.company_id OR p.company_id<>a.company_id OR p.asset_id<>a.id)) invalid`).bind(...Array.from({length:6},()=>[assetId,actor.companyId]).flat()).first<boolean>('invalid');
 if(invalid||physical.invalid||journals.invalid)throw new ApiError(409,'ASSETS_FINANCIAL_SOURCE_CHANGED','The original Asset financial/physical owner relationship requires review.');
 return {owner,physical,ids,journals};
}
