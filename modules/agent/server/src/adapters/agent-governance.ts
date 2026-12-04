export {agentSourceAllowed} from "@erpx/agent-server/domain/source-policy";
import "server-only";

import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
type Row=Record<string,unknown>;
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {requirePermission} from "@erpx/identity-access-server/public/iam-permissions";

import {nativeAgentGuard,nativeAgentReadAll,nativeAgentReadFirst,AGENT_GUARD_APPROVED_POLICY,AGENT_GUARD_DEFAULT_POLICY,AGENT_GUARD_PRIVATE_SESSION,AGENT_RD_ACTIVE_PRIVATE_SESSION,AGENT_RD_LATEST_PRIVATE_SESSION,AGENT_RD_POLICY_CANDIDATES} from './native-agent-read';
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {sha256} from "@erpx/platform-runtime-server/public/crypto";



import {BusinessRuleError} from '@erpx/platform-shared-server/index';
import {nativeOwnerWrite,nativeOwnerWriteNoop} from './native-owner-write';
import {createAgentGovernanceApplication,createAssistantGovernanceGuards,type AgentGovernanceRepository} from '@erpx/agent-server/application/governance';
import type {AssistantGovernance} from '@erpx/agent-server/domain/governance';
export type {AssistantGovernance} from '@erpx/agent-server/domain/governance';
async function exposed<T>(action:()=>Promise<T>){try{return await action();}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}}
function bindRepository(db:SqlDatabase):AgentGovernanceRepository<SqlStatement>{return {async policyCandidates(companyId:string,userId:string){return (await nativeAgentReadAll<Row>(AGENT_RD_POLICY_CANDIDATES,[companyId,userId,userId],db)).results;},
async activePrivateSession(sessionId:string,companyId:string,userId:string,assignmentId:string,now:number){return nativeAgentReadFirst(AGENT_RD_ACTIVE_PRIVATE_SESSION,[sessionId,companyId,userId,assignmentId,now],db);},
lockSession(sessionId:string){return db.prepare("SELECT session_id FROM ai_private_session_controls WHERE session_id=? FOR SHARE").bind(sessionId);},
guardPrivateSession(key:string,value:"private-session",sessionId:string,companyId:string,userId:string,assignmentId:string){return nativeAgentGuard(AGENT_GUARD_PRIVATE_SESSION,key,value,[sessionId,companyId,userId,assignmentId],db,companyId);},
guardDefaultPolicy(key:string,value:"agent-default",companyId:string,path:string,userId:string){return nativeAgentGuard(AGENT_GUARD_DEFAULT_POLICY,key,value,[companyId,path,path,path,userId,userId],db,companyId);},
lockApprovedAssignment(assignmentId:string){return db.prepare("SELECT x.id FROM agent_assignments x JOIN agent_versions v ON v.id=x.agent_version_id JOIN agent_catalog c ON c.id=v.agent_id WHERE x.id=? FOR SHARE OF x,v,c").bind(assignmentId);},
lockAssignedPool(poolId:string){return db.prepare("SELECT id FROM agent_pools WHERE id=? FOR SHARE").bind(poolId);},
guardApprovedPolicy(key:string,value:"approved-agent",assignmentId:string,companyId:string,assignmentVersion:number | null,agentVersionId:string | null,agentVersionRevision:number | null,catalogVersion:number | null,userId:string,poolId:string | null,poolVersion:number | null){return nativeAgentGuard(AGENT_GUARD_APPROVED_POLICY,key,value,[assignmentId,companyId,assignmentVersion,agentVersionId,agentVersionRevision,catalogVersion,userId,poolId,poolVersion,userId],db,companyId);},
/** The latest generation read is owned by the native Agent read registry. */
async latestPrivateSession(companyId:string,userId:string,assignmentId:string,scopeKey:string,conversationKey:string){return nativeAgentReadFirst<{id:string;generation:number;status:string;expires_at:number}>(AGENT_RD_LATEST_PRIVATE_SESSION,[companyId,userId,assignmentId,scopeKey,conversationKey],db);},
async preparePrivateSession(id:string,companyId:string,userId:string,assignmentId:string,scopeKey:string,conversationKey:string,assignmentId2:string | null,now:number,generation:number){return nativeOwnerWrite('ag_private_session_insert',[id,companyId,userId,assignmentId,scopeKey,conversationKey,assignmentId2,now,now,generation],`ag-session:${id}`,{companyId,now},()=>nativeOwnerWriteNoop(db));},
async preparePrivateSessionControls(id:string,value:number,now:number){return nativeOwnerWrite('ag_session_controls_insert',[id,value,now,now],`ag-session-controls:${id}`,{now},()=>nativeOwnerWriteNoop(db));},
async recordInvocation(value:string,sessionId:string,turnId:string,companyId:string,userId:string,agentVersionId:string | null,value2:string,value3:string,value4:string,value5:string,outcome:"succeeded" | "failed",value6:number | null,value7:number | null,value8:string | null,now:number,value9:string){
    await nativeOwnerWrite('ag_invocation_evidence_insert',[
      value,sessionId,turnId,companyId,userId,agentVersionId,value2,value3,value4,value5,
      outcome,value6,value7,value8,now,value9,
    ],`ag-invocation:${turnId}`,{companyId,now},()=>nativeOwnerWriteNoop(db));
  },
async batch(effects){await db.batch(effects);}};}
function application(db?:SqlDatabase){const repositories=new Map<string,Promise<AgentGovernanceRepository<SqlStatement>>>();return createAgentGovernanceApplication({repository:async actor=>{if(db)return bindRepository(db);if(!repositories.has(actor.holdingId))repositories.set(actor.holdingId,holdingResources(actor.holdingId).then(resources=>bindRepository(resources.write)));return repositories.get(actor.holdingId)!;},clock:{now:()=>Date.now()},hash:sha256,authorize:requirePermission});}
export async function validateAssistantGovernance(db:SqlDatabase,a:WorkContext,path:string,governance:AssistantGovernance){return exposed(()=>application(db).validateAssistantGovernance(a,path,governance));}
export async function assistantGovernanceContext(db: SqlDatabase,a: WorkContext,conversationKey: string,scopeKey: string,path: string){return exposed(()=>application(db).assistantGovernanceContext(a,conversationKey,scopeKey,path));}
export async function recordAssistantInvocation(db: SqlDatabase,a: WorkContext,input: {
    sessionId: string;
    agentVersionId: string | null;
    assignmentId?: string | null;
    assignmentVersion?: number | null;
    agentVersionRevision?: number | null;
    catalogVersion?: number | null;
    poolId?: string | null;
    poolVersion?: number | null;
    prompt?: string | null;
    allowedSources?: string[];
    turnId: string;
    question: string;
    sources: unknown;
    provider: unknown;
    outcome: "succeeded" | "failed";
    inputTokens?: number;
    outputTokens?: number;
    error?: string;
  }){return exposed(()=>application(db).recordAssistantInvocation(a,input));}
export function assistantGovernanceGuards(db:SqlDatabase,a:WorkContext,key:string,path:string,governance:AssistantGovernance):SqlStatement[]{return createAssistantGovernanceGuards(bindRepository(db))(a,key,path,governance);}
