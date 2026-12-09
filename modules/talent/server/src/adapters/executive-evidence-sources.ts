import {talentMetricSource} from "@erpx/talent-server/adapters/metric-purchases";
import "server-only";
import { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { inputSchema, type RequisitionCursor, type ApplicationCursor, type TalentEvidenceRow, parseCursor, utcRange } from '@erpx/platform-runtime-server/public/executive/talent-evidence-contract';
import { nativeTalentReadAll, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_CURSOR, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_DEFAULT, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_QUERY, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_QUERY_CURSOR, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_CURSOR, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_DEFAULT, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_QUERY, TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_QUERY_CURSOR, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_CURSOR, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_DEFAULT, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_QUERY, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_QUERY_CURSOR, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_CURSOR, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_DEFAULT, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_QUERY, TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_QUERY_CURSOR } from "./native-talent-read";
export function executiveEvidenceSources(database: SqlDatabase) {
    const db = database;
    return { async searchRows0(actor: WorkContext, input: z.infer<typeof inputSchema>, cursor: ReturnType<typeof parseCursor>): Promise<TalentEvidenceRow[]> {
            const source=await talentMetricSource(db,actor,input.metric);
            const values: unknown[] = [...source.args,actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId];
            let rows: TalentEvidenceRow[];
            if (input.metric === "open-requisitions") {
                if (input.query) {
                    values.push(input.query, input.query, input.query);
                }
                if (cursor) {
                    const requisitionCursor = cursor as RequisitionCursor;
                    values.push(requisitionCursor.jobTitle, requisitionCursor.jobTitle, requisitionCursor.id);
                }
                const kind = source.args.length === 6
                    ? input.query ? cursor ? TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_QUERY_CURSOR : TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_QUERY
                        : cursor ? TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_CURSOR : TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_ENFORCED_DEFAULT
                    : source.args.length === 0
                        ? input.query ? cursor ? TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_QUERY_CURSOR : TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_QUERY
                            : cursor ? TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_CURSOR : TALENT_RD_EXEC_EVIDENCE_OPEN_REQUISITIONS_OPEN_DEFAULT
                        : '';
                rows = await nativeTalentReadAll<TalentEvidenceRow>(kind, [...values, input.limit + 1], db);
            }
            else {
                const range = utcRange(input.filters);
                values.push(range.from, range.toExclusive);
                if (input.query) {
                    values.push(input.query, input.query, input.query);
                }
                if (cursor) {
                    const applicationCursor = cursor as ApplicationCursor;
                    values.push(applicationCursor.updatedAt, applicationCursor.updatedAt, applicationCursor.id);
                }
                const kind = source.args.length === 6
                    ? input.query ? cursor ? TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_QUERY_CURSOR : TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_QUERY
                        : cursor ? TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_CURSOR : TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_ENFORCED_DEFAULT
                    : source.args.length === 0
                        ? input.query ? cursor ? TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_QUERY_CURSOR : TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_QUERY
                            : cursor ? TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_CURSOR : TALENT_RD_EXEC_EVIDENCE_APPLICATION_STAGE_COUNTS_OPEN_DEFAULT
                        : '';
                rows = await nativeTalentReadAll<TalentEvidenceRow>(kind, [...values, input.limit + 1], db);
            }
            return rows;
        } };
}
