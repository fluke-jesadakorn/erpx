import "server-only";
import { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeAll } from "@erpx/platform-runtime-server/public/native-plan";
import { approvedVersionMetric, approvedVersionFields, invocationFields, inputSchema, type ApprovedVersionRow, type InvocationRow, parseCursor } from '@erpx/platform-runtime-server/public/executive/agent-evidence-contract';
import {nativeAgentReadFirst,nativeAgentReadPlan,AGENT_RD_EXECUTIVE_APPROVED_VERSION,AGENT_RD_EXECUTIVE_APPROVED_VERSION_ROWS,AGENT_RD_EXECUTIVE_INVOCATION,AGENT_RD_EXECUTIVE_INVOCATION_ROWS} from './native-agent-read';
export function executiveEvidenceSources(database: SqlDatabase) {
    const db = database;
    return { async searchRows0(actor: WorkContext, input: z.infer<typeof inputSchema>, cursor: ReturnType<typeof parseCursor>): Promise<{
            rows: ApprovedVersionRow[] | InvocationRow[];
            fields: string[];
        }> {
            const conditions: string[] = ["a.company_id=?", "a.status='approved'", "v.status='approved'"], values: unknown[] = [actor.companyId];
            let rows: ApprovedVersionRow[] | InvocationRow[];
            let fields: string[];
            if (input.metric === approvedVersionMetric) {
                if (input.query) {
                    conditions.push("(position(lower(?) in lower(a.name))>0 OR position(lower(?) in lower(v.version_number::text))>0)");
                    values.push(input.query, input.query);
                }
                if (cursor) {
                    conditions.push("(v.created_at<? OR (v.created_at=? AND v.id<?))");
                    values.push(cursor.createdAt, cursor.createdAt, cursor.id);
                }
                const base = await nativeAgentReadPlan(AGENT_RD_EXECUTIVE_APPROVED_VERSION_ROWS);
                rows = (await executeNativeAll<ApprovedVersionRow>(db, {
                    sql: `${base.sql}
      WHERE ${conditions.join(" AND ")} ORDER BY v.created_at DESC,v.id DESC LIMIT ?`,
                    values: [...values, input.limit + 1],
                })).results;
                fields = approvedVersionFields;
            }
            else {
                const invocationConditions = ["e.company_id=?", "e.created_at>=?", "e.created_at<?"];
                const invocationValues: unknown[] = [actor.companyId, Date.parse(input.filters.from), Date.parse(input.filters.to) + 86400000];
                if (input.query) {
                    invocationConditions.push("(position(lower(?) in lower(e.outcome))>0 OR position(lower(?) in lower(e.turn_id))>0)");
                    invocationValues.push(input.query, input.query);
                }
                if (cursor) {
                    invocationConditions.push("(e.created_at<? OR (e.created_at=? AND e.id<?))");
                    invocationValues.push(cursor.createdAt, cursor.createdAt, cursor.id);
                }
                const base = await nativeAgentReadPlan(AGENT_RD_EXECUTIVE_INVOCATION_ROWS);
                rows = (await executeNativeAll<InvocationRow>(db, {
                    sql: `${base.sql}
      WHERE ${invocationConditions.join(" AND ")} ORDER BY e.created_at DESC,e.id DESC LIMIT ?`,
                    values: [...invocationValues, input.limit + 1],
                })).results;
                fields = invocationFields;
            }
            return { rows, fields };
        }, source1(companyId: string, id: string) {
            return nativeAgentReadFirst<ApprovedVersionRow>(AGENT_RD_EXECUTIVE_APPROVED_VERSION, [companyId, id], database);
        }, source2(companyId: string, value: number, value2: number, id: string) {
            return nativeAgentReadFirst<InvocationRow>(AGENT_RD_EXECUTIVE_INVOCATION, [companyId, value, value2, id], database);
        } };
}
