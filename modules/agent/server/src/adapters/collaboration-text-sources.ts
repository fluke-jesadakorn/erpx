import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {AGENT_RD_HOME_AI_NAME,AGENT_RD_HOME_NAME_HISTORY_EXISTS,nativeAgentReadFirst} from './native-agent-read';
type HomeNameRow={home_ai_name:string};
export function collaborationTextSources(db: SqlDatabase) {
    return {
        async assistantName(companyId: string) {
            return nativeAgentReadFirst<HomeNameRow>(AGENT_RD_HOME_AI_NAME, [companyId], db);
        },
        async currentAssistantName(companyId: string) {
            return nativeAgentReadFirst<HomeNameRow>(AGENT_RD_HOME_AI_NAME, [companyId], db);
        },
        async previousAssistantName(companyId: string, label: string) {
            return nativeAgentReadFirst<Record<string, unknown>>(AGENT_RD_HOME_NAME_HISTORY_EXISTS, [companyId, label], db);
        },
    };
}
