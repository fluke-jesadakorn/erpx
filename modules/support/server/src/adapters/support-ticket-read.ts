
import 'server-only';
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type {Row} from '@erpx/commerce-server/public/commerce';

import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";

import { createGetSupportTicket, createSupportTicketSourceGuards } from "@erpx/support-server/application/support";

import{nativeSupportReadRuntime}from '@erpx/support-server/adapters/read-runtime';
import{nativeSupportGuard,nativeSupportLock,nativeSupportReadFirst,SUPPORT_GD_TICKET_VERSION_ACCESS,SUPPORT_LOCK_TICKET_SOURCE_ROW,SUPPORT_RD_TICKET_BY_ID}from '@erpx/support-server/adapters/native-support-read';
import { supportAssignmentAccessSql } from './eligibility-projection-sources';
import{args}from '@erpx/support-server/adapters/support-ticket-read-sources';
import type{SourceRecordReadServices}from '@erpx/records-server/public/source-record-contract';
export function supportTicketReadPredicate(a: WorkContext, alias = 't') {
    return { sql: supportAssignmentAccessSql(alias, '   ', `   AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=${alias}.branch_id OR g.scope_kind='department' AND g.scope_node_id=${alias}.department_id)
   AND (iam_role_allows(g.role,g.company_id,'support.read') OR ${alias}.source_kind<>'sales_order' AND ${alias}.created_by=g.user_id AND iam_role_allows(g.role,g.company_id,'records.read'))`), bindings: [a.assignmentId, a.userId, a.role] };
}
export function createNativeSupportTicketRead(sources:SourceRecordReadServices<WorkContext,SqlDatabase,SqlStatement>){const{read:readSourceRecord,visible:visibleSourceRecord,guards:sourceRecordGuards}=sources;
async function sourceVisible(a: WorkContext, row: Row, provided?:SqlDatabase):Promise<boolean> { if (!row.source_record_json)
    return true; const input = JSON.parse(String(row.source_record_json)); return Boolean(await visibleSourceRecord(a, { kind: input.kind, id: input.id },provided)); }
async function supportTicketSourceGuards(db: SqlDatabase, a: WorkContext, key: string, id: string, version: number, step: string):Promise<SqlStatement[]> { const mutation = await createSupportTicketSourceGuards({ ticket: (actor,id)=>getSupportTicket(actor,id,db), current: async (a, id, version, key, step) => { const access = supportTicketReadPredicate(a); return { native: [...await nativeSupportLock(SUPPORT_LOCK_TICKET_SOURCE_ROW, [id, a.companyId], db), await nativeSupportGuard(SUPPORT_GD_TICKET_VERSION_ACCESS, key, step, [id, version, a.companyId, ...access.bindings], db)] }; }, source: async (a, input) => readSourceRecord(a, input, db), origin: async (a, key, source, step) => ({ native: await sourceRecordGuards(db, a, key, source, step) }), combine: (current, origin) => ({ native: [...current.native as SqlStatement[], ...origin.native as SqlStatement[]] }) })(a, key, id, version, step); return mutation.native as SqlStatement[]; }
async function getSupportTicket(a: WorkContext, id: string, provided?:SqlDatabase):Promise<Row> { const runtime = nativeSupportReadRuntime(a,provided); await runtime.requirePurchase("support.tickets"); return createGetSupportTicket({ ...runtime, ticket: async (a, id) => { const write = await runtime.database(); return nativeSupportReadFirst<Row>(SUPPORT_RD_TICKET_BY_ID, [id, ...args(a), ...supportTicketReadPredicate(a).bindings], write); }, sourceVisible:(a,row)=>sourceVisible(a,row,provided) })(a, id); }
return{getSupportTicket,supportTicketSourceGuards,sourceVisible};}
