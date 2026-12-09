import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { getQualityHold } from "@erpx/quality-server/public/quality";
import { nativeQualityPlanAll, nativeQualityPlanFirst, RD_EXEC_EVIDENCE_QUALITY_HOLDS_CURSOR, RD_EXEC_EVIDENCE_QUALITY_HOLDS_DEFAULT, RD_EXEC_EVIDENCE_QUALITY_HOLDS_QUERY, RD_EXEC_EVIDENCE_QUALITY_HOLDS_QUERY_CURSOR, RD_EXEC_EVIDENCE_QUALITY_RELEASES_CURSOR, RD_EXEC_EVIDENCE_QUALITY_RELEASES_DEFAULT, RD_EXEC_EVIDENCE_QUALITY_RELEASES_QUERY, RD_EXEC_EVIDENCE_QUALITY_RELEASES_QUERY_CURSOR, RD_HOLD_EVIDENCE_PARENT, RD_INSPECTION_EVIDENCE } from "./native-quality-read";
import { QualityInspectionRow } from '@erpx/platform-runtime-server/public/executive/evidence-contract';
export function executiveMainEvidenceSources(db: SqlDatabase) {
    return { async factsSearchQualityHoldEvidence(releases: boolean, input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "quality-holds" | "quality-releases" | "inspection-pass-rate";
            cursor?: string | undefined;
        }, actor: WorkContext, cursor: {
            createdAt: number;
            id: string;
        } | null): Promise<{
            rows: QualityInspectionRow[];
        }> {
            const values: unknown[] = [actor.companyId, actor.branchId, actor.branchId];
            if (releases) {
                values.push(Date.parse(input.filters.from), Date.parse(input.filters.to) + 86400000);
            }
            if (input.query) {
                values.push(input.query, input.query);
            }
            if (cursor) {
                values.push(cursor.createdAt, cursor.id);
            }
            values.push(input.limit + 1);
            const kind = releases
                ? input.query ? cursor ? RD_EXEC_EVIDENCE_QUALITY_RELEASES_QUERY_CURSOR : RD_EXEC_EVIDENCE_QUALITY_RELEASES_QUERY
                    : cursor ? RD_EXEC_EVIDENCE_QUALITY_RELEASES_CURSOR : RD_EXEC_EVIDENCE_QUALITY_RELEASES_DEFAULT
                : input.query ? cursor ? RD_EXEC_EVIDENCE_QUALITY_HOLDS_QUERY_CURSOR : RD_EXEC_EVIDENCE_QUALITY_HOLDS_QUERY
                    : cursor ? RD_EXEC_EVIDENCE_QUALITY_HOLDS_CURSOR : RD_EXEC_EVIDENCE_QUALITY_HOLDS_DEFAULT;
            const rows = (await nativeQualityPlanAll<QualityInspectionRow>(kind, values, db)).results;
            return { rows };
        }, async factsReadQualityInspectionEvidence(recordId: string, actor: WorkContext, filters: {
            from: string;
            to: string;
            currency: string;
        }): Promise<{
            row: (QualityInspectionRow & {
                evidence: string;
                inspected_by: string;
            }) | null;
        }> {
            const parent = await nativeQualityPlanFirst<{hold_id: string}>(RD_HOLD_EVIDENCE_PARENT, [recordId, actor.companyId, actor.branchId, actor.branchId, Date.parse(filters.from), Date.parse(filters.to) + 86400000], db);
            if (!parent)
                throw new ApiError(404, "EVIDENCE_NOT_FOUND", "This source record is unavailable in the selected role, scope or filters.");
            await getQualityHold(actor, parent.hold_id);
            const row = await nativeQualityPlanFirst<QualityInspectionRow & {evidence: string;inspected_by: string;}>(RD_INSPECTION_EVIDENCE, [recordId, parent.hold_id, actor.companyId, actor.branchId, actor.branchId, Date.parse(filters.from), Date.parse(filters.to) + 86400000], db);
            return { row };
        } };
}
