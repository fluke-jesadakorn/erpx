import { nativeOwnerWrite, nativeOwnerWriteNoop } from './native-owner-write';
import { nativeAgentGuard, nativeAgentReadFirst, AGENT_GUARD_ASSISTANT_RATE, AGENT_RD_GUIDED_INTAKE_PREVIOUS } from './native-agent-read';
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
/** The one owner-authored fixed head for the executive workspace-turn count
 * guard. The comparator is the only textual difference from the retired
 * assistant-rate guard, which now lives in the native Agent read registry. Each
 * call site keeps its own two binds. */
export const agentTurnCountGuardSql = (op: '>=' | '>'): string =>
  `(SELECT count(*) FROM ai_workspace_turns WHERE company_id=? AND created_at${op}?)`;
export function GuidedIntakeAgentFacts(database: SqlDatabase) {
    return { readPrepareGuidedIntakePrevious(id: string) {
            return nativeAgentReadFirst<{
                user_id: string;
                company_id: string;
                assignment_id: string;
                scope_key: string;
                question: string;
                paths_json: string;
                state: string;
                sources_json: string | null;
                answer_json: string | null;
                private_session_id: string | null;
                governance_snapshot_json: string | null;
            }>(AGENT_RD_GUIDED_INTAKE_PREVIOUS, [id], database);
        },
        guard3(id: string, value: "assistant-rate", companyId: string, value2: number) { return nativeAgentGuard(AGENT_GUARD_ASSISTANT_RATE, id, value, [companyId, value2], database, companyId); },
        async stagePrepareGuidedIntakeEffect(id: string, companyId: string, userId: string, assignmentId: string, value: string, value2: string, message: string, value3: string, now: number, now2: number, sessionId: string) {
            return nativeOwnerWrite('ag_workspace_turn_insert',[id,companyId,userId,assignmentId,value,value2,message,value3,now,now2,sessionId],`ag-guided-turn:${id}`,{companyId,now},()=>nativeOwnerWriteNoop(database));
        },
        async stagePrepareGuidedIntakeEffect3(value: string, sourcesJson: string, now: number, id: string) {
            return nativeOwnerWrite('ag_workspace_turn_ready',[value,sourcesJson,now,id],`ag-guided-ready:${id}`,{now},()=>nativeOwnerWriteNoop(database));
        },
        async stagePrepareGuidedIntakeEffect4(value: string, now: number, id: string) {
            return nativeOwnerWrite('ag_workspace_turn_failed',[value,now,id],`ag-guided-failed:${id}`,{now},()=>nativeOwnerWriteNoop(database));
        } };
}
