import {workflowFinalOwnerProjections as recordsFinalOwnerProjections} from "@erpx/records-server/public/workflow-final-owner-projections";
import {fill, fragments} from './read-fragments';
const recordsFinalSources=recordsFinalOwnerProjections();
export const financeAiRequestUsageSql=fill(fragments.financeAiRequestUsage,{from:recordsFinalSources.finance_ai_request_sources_request_ai_usage_from});
