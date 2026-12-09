import {manufacturingMetricSource} from "@erpx/manufacturing-server/public/metric-purchases";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ManufacturingCostEvidenceRow } from '@erpx/platform-runtime-server/public/executive/evidence-contract';
import { nativeManufacturingReadAll, type NativeManufacturingReadScope, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_CURSOR, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY_CURSOR, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_ENFORCED, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY_ENFORCED, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_CURSOR_ENFORCED, MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY_CURSOR_ENFORCED, MANUFACTURING_RD_EXECUTIVE_COST_READ, MANUFACTURING_RD_EXECUTIVE_COST_READ_ENFORCED } from './native-manufacturing-read';
async function manufacturingCostEvidenceRows(db: SqlDatabase, actor: WorkContext, filters: {
    from: string;
    to: string;
    currency: string;
}, query: string, cursor: {
    postedAt: number;
    id: string;
} | undefined, limit = 25, recordId?: string) {
    const purchased = await manufacturingMetricSource(db, actor, "production-cost"), enforced = purchased.args.length > 0;
    const kind = recordId ? (enforced ? MANUFACTURING_RD_EXECUTIVE_COST_READ_ENFORCED : MANUFACTURING_RD_EXECUTIVE_COST_READ)
        : query ? (cursor ? (enforced ? MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY_CURSOR_ENFORCED : MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY_CURSOR) : (enforced ? MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY_ENFORCED : MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_QUERY))
        : cursor ? (enforced ? MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_CURSOR_ENFORCED : MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_CURSOR) : (enforced ? MANUFACTURING_RD_EXECUTIVE_COST_SEARCH_ENFORCED : MANUFACTURING_RD_EXECUTIVE_COST_SEARCH);
    const scope: NativeManufacturingReadScope = {
        companyId: actor.companyId,
        branchId: actor.branchId ?? undefined,
        currency: filters.currency,
        fromMs: Date.parse(filters.from),
        toMs: Date.parse(filters.to) + 86400000,
        ...(query ? { query } : {}),
        ...(cursor ? { cursorPostedAt: cursor.postedAt, cursorId: cursor.id } : {}),
        ...(recordId ? { recordId } : {}),
        ...(enforced ? { departmentId: actor.departmentId ?? undefined, assignmentId: actor.assignmentId, userId: actor.userId, role: actor.role } : {}),
        limit: recordId ? 1 : limit + 1,
    };
    return (await nativeManufacturingReadAll<ManufacturingCostEvidenceRow>(kind, scope, db)).results;
}
export function executiveMainEvidenceSources(db: SqlDatabase) { return { async factsSearchManufacturingCostEvidence(actor: WorkContext, input: {
        filters: {
            from: string;
            to: string;
            currency: string;
        };
        query: string;
        limit: number;
        metric: "production-cost";
        cursor?: string | undefined;
    }, cursor: {
        postedAt: number;
        id: string;
    } | null): Promise<{
        rows: ManufacturingCostEvidenceRow[];
    }> { const rows = await manufacturingCostEvidenceRows(db, actor, input.filters, input.query, cursor ?? undefined, input.limit); return { rows }; }, async factsReadManufacturingCostEvidence(actor: WorkContext, filters: {
        from: string;
        to: string;
        currency: string;
    }, recordId: string): Promise<{
        row: ManufacturingCostEvidenceRow;
    }> { const [row] = await manufacturingCostEvidenceRows(db, actor, filters, "", undefined, 1, recordId); return { row }; } }; }
