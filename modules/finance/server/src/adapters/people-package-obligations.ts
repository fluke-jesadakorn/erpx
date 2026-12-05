import "server-only";
import {nativeFinanceLock,FINANCE_LOCK_MONEY_PEOPLE_SHARE} from './native-finance-lock';
import {payrollOtherRemittanceObligationFacts} from '@erpx/finance-server/adapters/payroll-other-remittance-obligations';
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {assertPeoplePackageObligationSources,peoplePackageSettlementSources as people} from "@erpx/people-payroll-server/public/package-obligations";
import {peopleRunsCteSql,peoplePostingsCteSql,payrollUnpostedFactSql,netPayableFactSql,statutoryLiabilityFactSql,statutoryLateralSql,secondaryJournalFactSql} from './finance-read-tail-r23-sql';
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};const sources=new WeakMap<SqlDatabase,string>();
export async function lockPeopleFinancePackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await database.batch(await nativeFinanceLock(FINANCE_LOCK_MONEY_PEOPLE_SHARE, [], database));sources.set(database,companyId);}
/** Only actual People money sources are inspected. Delivered reviewed Time/OT
 * has no payable itself; later Payroll settlement stays with that owner and
 * cannot force buying Payroll to end Workforce. No arbitrary source label can
 * make an unrelated journal into a settled People transaction. */
export async function peopleFinancePackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 owner.assertActiveTransaction(database);if(sources.get(database)!==input.companyId)throw Error("PEOPLE_FINANCE_PACKAGE_OBLIGATION_SOURCE_REQUIRED");assertPeoplePackageObligationSources(owner,database,input.companyId);
 if(input.moduleId!=="finance"||!["people","people-workforce"].includes(input.packageId)||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("PEOPLE_FINANCE_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await database.prepare(`WITH scope AS(SELECT ?::text company_id,?::boolean is_base),
 ${peopleRunsCteSql(people.runs)}
 ${peoplePostingsCteSql(people.postings)}
 batches AS MATERIALIZED(SELECT b.* FROM (${people.batches}) b,scope WHERE b.company_id=scope.company_id),
 journals AS MATERIALIZED(SELECT j.*,COALESCE((SELECT SUM(l.debit_minor)-SUM(l.credit_minor) FROM finance_journal_lines l WHERE l.journal_id=j.id),0) imbalance,
 (SELECT COUNT(*) FROM finance_journal_lines l WHERE l.journal_id=j.id) line_count FROM finance_journals j,scope WHERE j.company_id=scope.company_id),
 owned_journals AS MATERIALIZED(SELECT p.company_id,p.journal_id id FROM postings p UNION SELECT s.company_id,s.journal_id FROM (${people.settlements}) s,scope WHERE s.company_id=scope.company_id UNION SELECT s.company_id,s.journal_id FROM (${people.remittances}) s,scope WHERE s.company_id=scope.company_id UNION SELECT r.company_id,r.journal_id FROM (${people.recoveries}) r,scope WHERE r.company_id=scope.company_id AND r.journal_id IS NOT NULL UNION SELECT e.company_id,e.journal_id FROM finance_expenses e,scope WHERE e.company_id=scope.company_id AND e.journal_id IS NOT NULL),
 facts AS(
 SELECT 'compensation-capture' kind,c.id,c.version,c.status state,to_jsonb(c) image,c.status='draft' OR NOT EXISTS(SELECT 1 FROM money_transaction_snapshots money WHERE money.company_id=e.company_id AND money.source_id=c.id AND money.source_type IN ('hr_compensation_revision','talent_hire_compensation') AND money.amount_kind='base' AND money.amount_units=c.base_amount_minor AND money.currency=c.currency AND money.currency_scale=2 AND money.transaction_date=c.effective_from::date) pending
 FROM (${people.compensation}) c JOIN (${people.engagements}) e ON e.id=c.engagement_id CROSS JOIN scope WHERE e.company_id=scope.company_id
 UNION ALL SELECT 'payroll-posting',p.id,r.version,r.status,to_jsonb(p)||jsonb_build_object('journal',to_jsonb(j)),j.id IS NULL OR j.status<>'posted' OR j.currency<>r.currency OR j.imbalance<>0 OR j.line_count<2 OR j.source_type<>'payroll' OR j.source_id IS DISTINCT FROM r.id OR NOT EXISTS(SELECT 1 FROM command_receipts command WHERE command.operation='people.payroll.post' AND command.record_id=r.id AND command.actor_id=r.posted_by AND command.authority_json::jsonb->>'companyId'=r.company_id AND command.result_json::jsonb->>'id'=r.id AND command.result_json::jsonb->>'journalId'=p.journal_id AND command.result_json::jsonb->>'status'='posted')
 FROM postings p JOIN runs r ON r.id=p.run_id LEFT JOIN journals j ON j.id=p.journal_id
 ${payrollUnpostedFactSql()}
 UNION ALL SELECT 'payment-batch',b.id,b.version,b.status,to_jsonb(b),b.status NOT IN ('settled','cancelled') OR (b.source_type='payroll' AND NOT EXISTS(SELECT 1 FROM runs r WHERE r.id=b.source_id AND r.status='posted' AND r.currency=b.currency))
 OR (b.status='settled' AND (b.total_minor IS DISTINCT FROM (SELECT SUM(i.amount_minor) FROM (${people.batchItems}) i WHERE i.batch_id=b.id) OR EXISTS(SELECT 1 FROM (${people.batchItems}) i WHERE i.batch_id=b.id AND (i.currency<>b.currency OR i.status<>'settled' OR b.source_type='payroll' AND NOT EXISTS(SELECT 1 FROM (${people.settlements}) settlement JOIN journals j ON j.id=settlement.journal_id JOIN finance_bank_transactions bank ON bank.id=settlement.bank_transaction_id AND bank.company_id=settlement.company_id WHERE settlement.batch_id=b.id AND settlement.batch_item_id=i.id AND settlement.company_id=b.company_id AND j.status='posted' AND j.currency=b.currency AND j.imbalance=0 AND j.line_count>=2 AND j.source_type='payroll_payment' AND j.source_id=i.id AND bank.matched_id=i.id AND bank.match_status='matched' AND bank.matched_type='payroll_payment' AND bank.amount_minor=-i.amount_minor))))) FROM batches b
 ${netPayableFactSql(people.items,people.batchItems)}
 UNION ALL SELECT 'unmapped-liability',p.run_id||':'||line.account_id,1,line.description,to_jsonb(line),true FROM postings p JOIN finance_journal_lines line ON line.journal_id=p.journal_id JOIN finance_accounts account ON account.id=line.account_id WHERE account.category='liability' AND line.credit_minor>line.debit_minor AND line.description NOT IN ('Payroll tax','Payroll social security','Net payroll payable','Payroll benefit','Payroll deduction other','Payroll employer other')
 ${statutoryLiabilityFactSql(people.remittances)}
 ${statutoryLateralSql()}
 UNION ALL SELECT 'remittance',r.id,1,r.kind,to_jsonb(r)||jsonb_build_object('journal',to_jsonb(j)),run.id IS NULL OR run.status<>'posted' OR j.id IS NULL OR j.status<>'posted' OR j.imbalance<>0 OR j.line_count<2 OR j.currency<>run.currency OR bank.id IS NULL OR bank.company_id IS DISTINCT FROM r.company_id OR bank.match_status<>'matched' OR bank.matched_type<>'payroll_remittance' OR bank.amount_minor<>-r.amount_minor OR bank.matched_id IS DISTINCT FROM r.id OR j.source_type<>'payroll_remittance' OR j.source_id IS DISTINCT FROM r.id
 FROM (${people.remittances}) r CROSS JOIN scope LEFT JOIN runs run ON run.id=r.run_id LEFT JOIN journals j ON j.id=r.journal_id LEFT JOIN finance_bank_transactions bank ON bank.id=r.bank_transaction_id WHERE r.company_id=scope.company_id AND r.kind IN ('withholding_tax','social_security')
 ${payrollOtherRemittanceObligationFacts}
 UNION ALL SELECT 'recovery',r.id,r.version,r.status,to_jsonb(r)||jsonb_build_object('journal',to_jsonb(j)),r.status IN ('consent_pending','review_pending','approved') OR (r.status='recognized' AND (j.id IS NULL OR j.status<>'posted' OR j.imbalance<>0 OR j.line_count<2 OR j.currency<>r.currency OR a.id IS NULL OR a.recovery_id IS DISTINCT FROM r.id OR a.amount_minor IS DISTINCT FROM r.amount_minor OR a.company_id IS DISTINCT FROM r.company_id OR a.status<>'closed' OR EXISTS(SELECT 1 FROM (${people.repayments}) repayment WHERE repayment.advance_id=a.id AND repayment.status IN ('open','reserved'))))
 FROM (${people.recoveries}) r CROSS JOIN scope LEFT JOIN journals j ON j.id=r.journal_id LEFT JOIN (${people.advances}) a ON a.id=r.advance_id WHERE r.company_id=scope.company_id
 ${secondaryJournalFactSql()}
 UNION ALL SELECT 'expense',e.id,e.version,e.status,to_jsonb(e),COALESCE(e.cancelled_at IS NULL AND e.status NOT IN ('rejected','reimbursed'),true) OR (e.status='reimbursed' AND (j.id IS NULL OR j.status<>'posted' OR j.imbalance<>0 OR j.line_count<2 OR invoice.id IS NULL OR invoice.company_id IS DISTINCT FROM e.company_id OR invoice.status<>'paid'))
 FROM finance_expenses e CROSS JOIN scope LEFT JOIN journals j ON j.id=e.journal_id LEFT JOIN finance_invoices invoice ON invoice.id=e.invoice_id WHERE e.company_id=scope.company_id
 UNION ALL SELECT 'expense-payment',p.id,p.version,p.status,to_jsonb(p),p.status='draft' OR e.id IS NULL OR e.company_id IS DISTINCT FROM p.company_id FROM expense_payment_drafts p CROSS JOIN scope LEFT JOIN finance_expenses e ON e.id=p.expense_id WHERE p.company_id=scope.company_id
 ) SELECT kind,id,version,state,image,scope.is_base AND COALESCE(facts.pending,true) pending FROM facts CROSS JOIN scope ORDER BY kind,id`).bind(input.companyId,input.packageId==='people').all<{kind:string;id:string;version:number;state:string;image:unknown;pending:boolean}>()).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"finance",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageId:input.packageId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.filter(fact=>fact.pending).length};
}
