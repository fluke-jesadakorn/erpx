import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {AGENT_RD_HOME_AI_NAME,nativeAgentReadFirst} from './native-agent-read';
export function collaborationHomeSources(db: SqlDatabase) {
    return { async aiName(companyId: string) {
            return nativeAgentReadFirst<{
                home_ai_name: string;
            }>(AGENT_RD_HOME_AI_NAME, [companyId], db);
        } };
}
