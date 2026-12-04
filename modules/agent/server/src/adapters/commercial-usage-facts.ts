import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {CommercialAiUsageRow as AiRow} from "@erpx/commercial-server/public/usage-contract";
import {AGENT_RD_COMMERCIAL_AI_USAGE,AGENT_RD_COMMERCIAL_EARLIEST_AI_USAGE,nativeAgentReadAll,nativeAgentReadFirst} from './native-agent-read';
export function commercialAIUsage(db:SqlDatabase,binding:{id:string},start:number,end:number,branchId:string|null){
  return nativeAgentReadAll<AiRow>(AGENT_RD_COMMERCIAL_AI_USAGE,[start,end,binding.id,branchId,branchId],db);
}
export function commercialEarliestAIUsage(db:SqlDatabase){
  return nativeAgentReadFirst<{ earliest: number | null }>(AGENT_RD_COMMERCIAL_EARLIEST_AI_USAGE,[],db);
}
