import {nativeFinanceLockEffect} from './native-finance-read';
import {FINANCE_LOCK_PAYROLL_OTHER_CHARTS_SHARE,FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SHARE,FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SRE,FINANCE_LOCK_PAYROLL_OTHER_SETTINGS_SHARE} from './native-finance-lock';
import 'server-only';
import {FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE,FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE,nativeFinanceReadAll,nativeFinanceReadScalarFirst,FINANCE_RD_PAYROLL_JOURNAL_LINE_IMAGE,FINANCE_RD_PAYROLL_OTHER_CHARTS,FINANCE_RD_PAYROLL_OTHER_ACCOUNTS,FINANCE_RD_PAYROLL_OTHER_PERIODS,FINANCE_RD_PAYROLL_OTHER_MONEY,FINANCE_RD_PAYROLL_OTHER_SCALES,FINANCE_RD_PAYROLL_OTHER_RATES,FINANCE_RD_PAYROLL_OTHER_RULES,FINANCE_RD_PAYROLL_OTHER_MAPPINGS,FINANCE_RD_PAYROLL_OTHER_REMITTANCES,FINANCE_RD_PAYROLL_OTHER_JOURNAL_SOURCE} from './native-finance-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {payrollOtherRemittanceTables,type PayrollOtherSource} from '@erpx/people-payroll-server/public/payroll-other-remittance-read-sources';
export const payrollOtherBankMarker='__payrollOtherLiabilityBankEvidence';
export type NativeRow=Record<string,unknown>;
export function payrollOtherFinanceLeases(database:SqlDatabase,write:boolean){return [nativeFinanceLockEffect(FINANCE_LOCK_PAYROLL_OTHER_CHARTS_SHARE,[],database),nativeFinanceLockEffect(write?FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SRE:FINANCE_LOCK_PAYROLL_OTHER_EVIDENCE_SHARE,[],database),nativeFinanceLockEffect(FINANCE_LOCK_PAYROLL_OTHER_SETTINGS_SHARE,[],database)];}
const nativeRows=async(database:SqlDatabase,kind:string,args:(string|number|null)[]) =>(await nativeFinanceReadAll<{image:string}>(kind,args,database)).results.map(row=>JSON.parse(row.image) as NativeRow);
export async function payrollOtherFinanceState(database:SqlDatabase,companyId:string,source:PayrollOtherSource){
 const journal=await nativeFinanceReadScalarFirst<string>(FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE, [source.journalId,companyId,source.run.id,source.run.currency], database, 'image');
 if(!journal)throw new ApiError(409,'PAYROLL_POSTING_MISSING','Use the original posted Payroll accrual journal.');const header=JSON.parse(journal) as NativeRow;
 const [lines,charts,accounts,periods,money,scales,rates,rules,mappings,remittances,evidence]=await Promise.all([
  (await nativeFinanceReadAll<{image:string}>(FINANCE_RD_PAYROLL_JOURNAL_LINE_IMAGE,[source.journalId],database)).results.map(row=>JSON.parse(row.image) as NativeRow),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_CHARTS,[String(header.chart_id),companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_ACCOUNTS,[String(header.chart_id),companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_PERIODS,[companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_MONEY,[companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_SCALES,[companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_RATES,[companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_RULES,[companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_MAPPINGS,[companyId]),
  nativeRows(database,FINANCE_RD_PAYROLL_OTHER_REMITTANCES,[companyId,source.run.id]),
  nativeFinanceReadAll<{command_id:string;actor_id:string;request_hash:string;result_json:string;authority_json:string;statement:string;movement:string;ignored_receipts:string|null}>(FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE, [companyId,source.run.id], database),
 ]);
 const references={charts,accounts,periods,money,scales,rates,rules,mappings};
 return {header,lines,accrualImage:JSON.stringify([header,lines]),references,referenceImage:JSON.stringify(references),remittances,evidence:evidence.results};
}
export type PayrollOtherFinanceState=Awaited<ReturnType<typeof payrollOtherFinanceState>>;
export function payrollOtherReferencesUnchanged(before:PayrollOtherFinanceState,after:PayrollOtherFinanceState,bankPromotion?:string){
 const original=structuredClone(before.references),current=structuredClone(after.references);if(bankPromotion){const left=original.accounts.find(row=>row.id===bankPromotion),right=current.accounts.find(row=>row.id===bankPromotion);if(left&&right&&left.control_kind==='none'&&right.control_kind==='bank'&&Number(right.version)===Number(left.version)+1&&Number(right.is_control)===1){for(const field of ['control_kind','is_control','version','updated_at']){delete left[field];delete right[field];}}}return JSON.stringify(original)===JSON.stringify(current);
}
export async function payrollOtherJournalImage(database:SqlDatabase,companyId:string,id:string){return {journal:await nativeFinanceReadScalarFirst<string>(FINANCE_RD_PAYROLL_OTHER_JOURNAL_SOURCE,[id,companyId],database,'image'),lines:(await nativeFinanceReadAll<{image:string}>(FINANCE_RD_PAYROLL_JOURNAL_LINE_IMAGE,[id],database)).results};}
