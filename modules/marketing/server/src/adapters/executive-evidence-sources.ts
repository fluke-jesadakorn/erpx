import "server-only";
import {marketingMetricSource} from "@erpx/marketing-server/adapters/metric-purchases";
import { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { inputSchema, type CandidateCursor, type EventCursor, type MarketingEvidenceRow, parseCursor, timeRange } from '@erpx/platform-runtime-server/public/executive/marketing-evidence-contract';
import { nativeMarketingReadAll, type NativeMarketingReadScope, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_CURSOR, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_DEFAULT, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY_CURSOR, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_CURSOR, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_DEFAULT, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY, MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY_CURSOR, MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_CURSOR, MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_DEFAULT, MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY, MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY_CURSOR, MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_CURSOR, MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_DEFAULT, MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY, MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY_CURSOR } from "./native-marketing-read";
export function executiveEvidenceSources(database: SqlDatabase) {
    const db = database;
    return { async searchRows0(actor: WorkContext, input: z.infer<typeof inputSchema>, cursor: ReturnType<typeof parseCursor>, query: string): Promise<MarketingEvidenceRow[]> {
            const purchased=await marketingMetricSource(db,actor,input.metric);
            const enforced = purchased.args.length === 4;
            let rows: MarketingEvidenceRow[];
            if (input.metric === "marketing-lead-candidates") {
                const scope: NativeMarketingReadScope = {companyId:actor.companyId, branchId:actor.branchId, departmentId:actor.departmentId, version:input.limit+1,
                    ...(enforced ? {assignmentId:actor.assignmentId, userId:actor.userId, role:actor.role} : {}),
                    ...(query ? {assetId:query} : {}),
                    ...(cursor ? {campaignId:(cursor as CandidateCursor).name, recordId:(cursor as CandidateCursor).id} : {})};
                const kind = enforced
                    ? query ? cursor ? MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY
                        : cursor ? MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_DEFAULT
                    : purchased.args.length === 0
                        ? query ? cursor ? MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY
                            : cursor ? MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_DEFAULT
                        : '';
                rows = (await nativeMarketingReadAll<MarketingEvidenceRow>(kind, scope, db)).results;
            }
            else {
                const range = timeRange(input.filters);
                const scope: NativeMarketingReadScope = {companyId:actor.companyId, branchId:actor.branchId, departmentId:actor.departmentId, version:input.limit+1, commandId:String(range.from), operation:String(range.toExclusive),
                    ...(enforced ? {assignmentId:actor.assignmentId, userId:actor.userId, role:actor.role} : {}),
                    ...(query ? {assetId:query} : {}),
                    ...(cursor ? {actorId:String((cursor as EventCursor).createdAt), recordId:(cursor as EventCursor).id} : {})};
                const kind = enforced
                    ? query ? cursor ? MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY
                        : cursor ? MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_DEFAULT
                    : purchased.args.length === 0
                        ? query ? cursor ? MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY
                            : cursor ? MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_CURSOR : MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_DEFAULT
                        : '';
                rows = (await nativeMarketingReadAll<MarketingEvidenceRow>(kind, scope, db)).results;
            }
            return rows;
        } };
}
