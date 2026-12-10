import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { AGENT_GUARD_RECORDS_AI_QUOTA, AGENT_RD_RECORDS_AI_QUOTA, nativeAgentGuard, nativeAgentReadFirst } from './native-agent-read';
import { recordsFinanceUsageSql } from '@erpx/finance-server/public/records-ai-usage-projection';
import { recordsRequestUsageSql } from '@erpx/records-server/public/ai-usage-projection';
import { recordsExecutiveUsageSql } from '@erpx/platform-administration-server/public/records-ai-usage-projection';
import { agentMonthlyUsageColsSql } from './agent-monthly-usage-source';
import { agentMonthlyUnionCountHeadSql } from './read-tail-r19-source-sql';
/** The one owner-authored fixed SQL for the Agent workspace-turns monthly
 * usage projection. Every quota caller reuses the byte-identical shared core;
 * no adapter authors its own literal. */
export const agentWorkspaceMonthlyUsageSql = `${agentMonthlyUsageColsSql} AS month FROM ai_workspace_turns`;
/** One owner-authored count over the records quota union. The count casing and
 * the optional alias are the only differences between the quota read and the
 * collaboration guard; both call sites keep their own binds. */
export const recordsQuotaCountSql = (count: 'count' | 'COUNT', alias: 'calls' | '' = ''): string =>
  agentMonthlyUnionCountHeadSql(count, `${recordsRequestUsageSql} UNION ALL ${recordsFinanceUsageSql} UNION ALL ${agentWorkspaceMonthlyUsageSql} UNION ALL ${recordsExecutiveUsageSql}`, alias);
export function recordsAiQuota(database: SqlDatabase) {
    return {
        read(args: string[], companyId: string) {
            return nativeAgentReadFirst<{
                used: number;
                allowance: number;
            }>(AGENT_RD_RECORDS_AI_QUOTA, [...args, companyId], database);
        },
        guard(key: string, step: string, args: string[], companyId: string) {
            return nativeAgentGuard(AGENT_GUARD_RECORDS_AI_QUOTA, key, step, [...args, companyId], database, companyId);
        }
    };
}
