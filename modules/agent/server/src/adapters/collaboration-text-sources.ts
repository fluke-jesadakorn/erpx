import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeAgentReadFirst} from './native-agent-read';
type HomeNameRow={home_ai_name:string};
export function collaborationTextSources(db: SqlDatabase) {
    return {
        async assistantName(companyId: string) {
            return nativeAgentReadFirst<HomeNameRow>('ag_rd_home_ai_name', [companyId], db);
        },
        async currentAssistantName(companyId: string) {
            return nativeAgentReadFirst<HomeNameRow>('ag_rd_home_ai_name', [companyId], db);
        },
        async previousAssistantName(companyId: string, label: string) {
            return nativeAgentReadFirst<Record<string, unknown>>('ag_rd_home_name_history_exists', [companyId, label], db);
        },
    };
}
