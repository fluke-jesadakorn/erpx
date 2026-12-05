import { nativeSupportRuntime } from "@erpx/support-server/adapters/command-runtime";
import { supportTicketSourceIdSets } from "@erpx/support-server/adapters/ticket-source-read-policy";
import { nativeSupportReadAll, SUPPORT_RD_EXEC_INCIDENT_EVIDENCE_SEARCH, SUPPORT_RD_EXEC_TICKET_EVIDENCE_SEARCH_OPEN, SUPPORT_RD_EXEC_TICKET_EVIDENCE_SEARCH_OVERDUE, SUPPORT_RD_EXEC_TICKET_EVIDENCE_READ_OPEN, SUPPORT_RD_EXEC_TICKET_EVIDENCE_READ_OVERDUE } from "@erpx/support-server/adapters/native-support-read";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { SupportIncidentEvidenceRow, SupportTicketEvidenceRow } from '@erpx/platform-runtime-server/public/executive/evidence-contract';

type Cursor = { updatedAt: number; id: string } | null;
const optional = (value: string) => value || null;
const cursorValues = (cursor: Cursor) => cursor ? [cursor.updatedAt, cursor.updatedAt, cursor.updatedAt, cursor.id] : [null, null, null, null];
const searchKind = (overdue: boolean) => overdue ? SUPPORT_RD_EXEC_TICKET_EVIDENCE_SEARCH_OVERDUE : SUPPORT_RD_EXEC_TICKET_EVIDENCE_SEARCH_OPEN;
const readKind = (overdue: boolean) => overdue ? SUPPORT_RD_EXEC_TICKET_EVIDENCE_READ_OVERDUE : SUPPORT_RD_EXEC_TICKET_EVIDENCE_READ_OPEN;
const scope = (actor: WorkContext) => [actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId];
const ticketSearchValues = (actor: WorkContext, source: Awaited<ReturnType<typeof supportTicketSourceIdSets>>, query: string, cursor: Cursor, limit: number) => [
    ...scope(actor), actor.assignmentId, actor.userId, actor.role,
    JSON.stringify(source.posSale), JSON.stringify(source.asset), JSON.stringify(source.pmsRecord),
    optional(query), optional(query), ...cursorValues(cursor), limit,
];
/** The owner plans one fixed statement per closed projection/state variant.
 * Optional query and cursor values are NULL-safe positional binds; only scalar
 * scope values and the three owner-resolved source-id sets cross the wire. */
export function executiveMainEvidenceSources(db: SqlDatabase) {
    return { async factsSearchSupportIncidentEvidence(cursor: {
            updatedAt: number;
            id: string;
        } | null, input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "active-support-incidents";
            cursor?: string | undefined;
        }, actor: WorkContext): Promise<{
            rows: SupportIncidentEvidenceRow[];
        }> {
            if (!(await nativeSupportRuntime(actor, db).purchase("support.incidents")).history) return { rows: [] };
            const rows = (await nativeSupportReadAll<SupportIncidentEvidenceRow>(SUPPORT_RD_EXEC_INCIDENT_EVIDENCE_SEARCH, [
                ...scope(actor), actor.assignmentId, actor.userId, actor.role,
                optional(input.query), optional(input.query), ...cursorValues(cursor), input.limit + 1,
            ], db)).results;
            return { rows };
        }, async factsSearchSupportTicketEvidence(input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "open-support-tickets" | "overdue-support-sla";
            cursor?: string | undefined;
        }, cursor: {
            updatedAt: number;
            id: string;
        } | null, overdue: boolean, actor: WorkContext): Promise<{
            rows: SupportTicketEvidenceRow[];
        }> {
            if (!(await nativeSupportRuntime(actor, db).purchase(overdue ? "support.sla" : "support.tickets")).history) return { rows: [] };
            const source = await supportTicketSourceIdSets(actor, db);
            const rows = (await nativeSupportReadAll<SupportTicketEvidenceRow>(searchKind(overdue), ticketSearchValues(actor, source, input.query, cursor, input.limit + 1), db)).results;
            return { rows };
        }, async factsReadSupportTicketEvidence(overdue: boolean, metric: "open-support-tickets" | "overdue-support-sla", id: string, actor: WorkContext): Promise<{
            row: SupportTicketEvidenceRow | null;
        }> {
            if (!(await nativeSupportRuntime(actor, db).purchase(overdue ? "support.sla" : "support.tickets")).history) return { row: null };
            const source = await supportTicketSourceIdSets(actor, db);
            const row = (await nativeSupportReadAll<SupportTicketEvidenceRow>(readKind(overdue), [
                id, ...scope(actor), actor.assignmentId, actor.userId, actor.role,
                JSON.stringify(source.posSale), JSON.stringify(source.asset), JSON.stringify(source.pmsRecord),
            ], db)).results[0] ?? null;
            return { row };
        } };
}
