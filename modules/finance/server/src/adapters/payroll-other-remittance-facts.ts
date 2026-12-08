import { bookAccountMappingImageSql } from './finance-read-tail-r40-sql';
import {nativeFinanceLockEffect} from './native-finance-read';
import {FINANCE_LOCK_PAYROLL_OTHER_CHARTS_SHARE,FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SHARE,FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SRE,FINANCE_LOCK_PAYROLL_OTHER_SETTINGS_SHARE} from './native-finance-lock';
import 'server-only';
import {FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE,FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE,nativeFinanceReadAll,nativeFinanceReadScalarFirst,FINANCE_RD_PAYROLL_JOURNAL_LINE_IMAGE} from './native-finance-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {payrollOtherRemittanceTables,type PayrollOtherSource} from '@erpx/people-payroll-server/public/payroll-other-remittance-read-sources';
import {imageByTailSql} from './finance-read-tail-r54-sql';
export const payrollOtherBankMarker='__payrollOtherLiabilityBankEvidence';
export type NativeRow=Record<string,unknown>;
export function payrollOtherFinanceLeases(database:SqlDatabase,write:boolean){return [nativeFinanceLockEffect(FINANCE_LOCK_PAYROLL_OTHER_CHARTS_SHARE,[],database),nativeFinanceLockEffect(write?FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SRE:FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SHARE,[],database),nativeFinanceLockEffect(FINANCE_LOCK_PAYROLL_OTHER_SETTINGS_SHARE,[],database)];}
const rows=async(database:SqlDatabase,sql:string,args:string[]) =>(await database.prepare(sql).bind(...args).all<{image:string}>()).results.map(row=>JSON.parse(row.image) as NativeRow);
export async function payrollOtherFinanceState(database:SqlDatabase,companyId:string,source:PayrollOtherSource){
 const journal=await nativeFinanceReadScalarFirst<string>(FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE, [source.journalId,companyId,source.run.id,source.run.currency], database, 'image');
 if(!journal)throw new ApiError(409,'PAYROLL_POSTING_MISSING','Use the original posted Payroll accrual journal.');const header=JSON.parse(journal) as NativeRow;
 const [lines,charts,accounts,periods,money,scales,rates,rules,mappings,remittances,evidence]=await Promise.all([
  (await nativeFinanceReadAll<{image:string}>(FINANCE_RD_PAYROLL_JOURNAL_LINE_IMAGE,[source.journalId],database)).results.map(row=>JSON.parse(row.image) as NativeRow),
  rows(database,imageByTailSql('c','finance_charts','c.id=? AND c.company_id=?'),[String(header.chart_id),companyId]),
  rows(database,imageByTailSql('a','finance_accounts','a.chart_id=? AND a.company_id=? ORDER BY a.id'),[String(header.chart_id),companyId]),
  rows(database,imageByTailSql('p','finance_periods','p.company_id=? ORDER BY p.id'),[companyId]),
  rows(database,imageByTailSql('m','company_money_settings','m.company_id=?'),[companyId]),
  rows(database,imageByTailSql('m','company_currency_scales','m.company_id=? ORDER BY m.currency'),[companyId]),
  rows(database,imageByTailSql('r','company_fx_rates','r.company_id=? ORDER BY r.id'),[companyId]),
  rows(database,imageByTailSql('r','finance_book_rules','r.company_id=? ORDER BY r.id'),[companyId]),
  rows(database,bookAccountMappingImageSql('image'),[companyId]),
  rows(database,`SELECT to_jsonb(r)::text image FROM (${payrollOtherRemittanceTables.remittances}) r WHERE r.company_id=? AND r.run_id=? ORDER BY r.id`,[companyId,source.run.id]),
  nativeFinanceReadAll<{command_id:string;actor_id:string;request_hash:string;result_json:string;authority_json:string;statement:string;movement:string;ignored_receipts:string|null}>(FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE, [companyId,source.run.id], database),
 ]);
 const references={charts,accounts,periods,money,scales,rates,rules,mappings};
 return {header,lines,accrualImage:JSON.stringify([header,lines]),references,referenceImage:JSON.stringify(references),remittances,evidence:evidence.results};
}
export type PayrollOtherFinanceState=Awaited<ReturnType<typeof payrollOtherFinanceState>>;
export function payrollOtherReferencesUnchanged(before:PayrollOtherFinanceState,after:PayrollOtherFinanceState,bankPromotion?:string){
 const original=structuredClone(before.references),current=structuredClone(after.references);if(bankPromotion){const left=original.accounts.find(row=>row.id===bankPromotion),right=current.accounts.find(row=>row.id===bankPromotion);if(left&&right&&left.control_kind==='none'&&right.control_kind==='bank'&&Number(right.version)===Number(left.version)+1&&Number(right.is_control)===1){for(const field of ['control_kind','is_control','version','updated_at']){delete left[field];delete right[field];}}}return JSON.stringify(original)===JSON.stringify(current);
}
export async function payrollOtherJournalImage(database:SqlDatabase,companyId:string,id:string){return {journal:await database.prepare(imageByTailSql('j','finance_journals','j.id=? AND j.company_id=?')).bind(id,companyId).first<string>('image'),lines:(await nativeFinanceReadAll<{image:string}>(FINANCE_RD_PAYROLL_JOURNAL_LINE_IMAGE,[id],database)).results};}
