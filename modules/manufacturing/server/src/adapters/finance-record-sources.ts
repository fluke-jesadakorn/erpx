import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {manufacturingLockStatement,nativeManufacturingPlan} from './native-manufacturing-read';
const manufacturingSumSelect=(column:string,tail:string)=>`(SELECT sum(${column})${tail})`;
/** Text-only full owner posting select for the immutable posting identity.
 * The former accounting-profile (`posting`) variant had no prod consumer
 * (lane170 census: finance splices only `journal`) and was deleted; the
 * parameterized emitter now has this sole caller. Nothing is cached or
 * executed here and it stays outside the RD_* read registry. */
const manufacturingJournalSelect=(columns:string)=>`SELECT ${columns} FROM manufacturing_order_postings posting
 JOIN manufacturing_orders production ON production.id=posting.order_id AND production.company_id=posting.company_id AND production.version>=posting.source_order_version
 JOIN planning_recommendations recommendation ON recommendation.id=production.recommendation_id
 JOIN planning_scenarios scenario ON scenario.id=recommendation.scenario_id AND scenario.company_id=production.company_id AND scenario.branch_id=production.branch_id AND scenario.warehouse_id=production.warehouse_id AND scenario.specification_id=production.specification_id AND scenario.specification_version=production.specification_version AND scenario.status='released'
 JOIN manufacturing_specifications specification ON specification.id=production.specification_id AND specification.company_id=production.company_id
 JOIN manufacturing_order_events event ON event.order_id=production.id AND event.version=posting.source_order_version AND event.actor_id=posting.created_by AND event.id='mfg-event-'||substring(posting.id FROM length('mfg-posting-')+1)
 JOIN command_receipts receipt ON receipt.command_id=substring(posting.id FROM length('mfg-posting-')+1) AND receipt.record_id=production.id AND receipt.actor_id=event.actor_id AND receipt.authority_json::jsonb->>'companyId'=production.company_id AND receipt.operation='manufacturing.order.'||event.action
 JOIN manufacturing_accounting_profiles profile ON profile.id=posting.profile_id AND profile.company_id=posting.company_id AND profile.version>=posting.profile_version
 JOIN finance_journals journal ON journal.id=posting.journal_id AND journal.company_id=posting.company_id AND journal.chart_id=profile.chart_id AND journal.currency=posting.currency AND journal.currency=profile.currency AND journal.source_type='manufacturing_'||posting.phase AND journal.source_id=production.id AND journal.status='posted'
 WHERE posting.amount_minor>0 AND event.action=CASE posting.phase WHEN 'issue' THEN 'issue' WHEN 'report' THEN 'report' WHEN 'output' THEN 'pass-qc' ELSE 'scrap' END
 AND (event.details_json::jsonb->>'expectedVersion')::bigint=posting.source_order_version-1
 AND ${manufacturingSumSelect("debit_minor"," FROM finance_journal_lines WHERE journal_id=journal.id")}=posting.amount_minor AND ${manufacturingSumSelect("credit_minor"," FROM finance_journal_lines WHERE journal_id=journal.id")}=posting.amount_minor
 AND ${manufacturingSumSelect("amount_minor"," FROM manufacturing_cost_movements movement WHERE movement.company_id=posting.company_id AND movement.order_id=production.id AND movement.source_type='production_event' AND movement.source_id=event.id AND movement.journal_id=journal.id")}=posting.amount_minor`;
const journal=manufacturingJournalSelect("posting.company_id,posting.journal_id id");
export const manufacturingFinanceRecordSources={journal} as const;
/** Native-plan successor of the retained `journal` text above: planned by
 * the owner registry (kind `finance-journal-sources`, zero binds) and
 * executed/spliced by the Finance consumer on its own unit. Retained until
 * the Finance document-purchases consumer repoints to it (lead-owned,
 * `retire.manufacturing`); then `manufacturingFinanceRecordSources` and the
 * two private emitters above are deletable. */
export function manufacturingFinanceJournalSourceStatement(){
 return nativeManufacturingPlan("finance-journal-sources");
}
/** Named relation leases precede the first source snapshot in the complete
 * Finance/Files transaction, including an initially absent posting relation. */
export function manufacturingFinanceSourceReadLocks(database:SqlDatabase){return [manufacturingLockStatement("manufacturing_lock_planning_sources",[],database),manufacturingLockStatement("manufacturing_lock_sources",[],database)];}
