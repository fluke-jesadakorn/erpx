import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import type {Source} from '@erpx/people-payroll-server/public/people-handoff-contract';import {ApiError} from "@erpx/platform-runtime-server/public/http";import {nativeTalentGuard,nativeTalentReadAll,nativeTalentReadFirst,nativeTalentStatement} from "./native-talent-read";
// Hire consumption writes are owned by the native People Payroll handoff port.
function nativeWriteUnavailable():never{throw new ApiError(503,'NATIVE_TALENT_HANDOFF_UNAVAILABLE','The native Talent handoff command is unavailable.');}
export function peopleHireHandoffFacts(database:SqlDatabase){return {readHireSourceRow(id:string,companyId:string){return nativeTalentReadFirst<Source>('talent_rd_hire_source_row',[id,companyId],database);},
async readHireHandoffQueueEffect(companyId:string){const results=await nativeTalentReadAll<Record<string,unknown>>('talent_rd_hire_handoff_queue',[companyId],database);return {results};},
readConsumeHireHandoffReceipt(id:string,companyId:string){return nativeTalentReadFirst<Record<string,unknown>>('talent_rd_consume_hire_handoff_receipt',[id,companyId],database);},
stageConsumeHireHandoffEffect2(candidate_id:string){return nativeTalentStatement(database,"talent_rd_consume_hire_candidate_lock",[candidate_id]);},
guard9(key:string,value:"hire-source",id:string,companyId:string,expectedOfferVersion:number,expectedCandidateVersion:number,today:string){return nativeTalentGuard(database,key,value,"talent_gd_hire_source",[id,companyId,expectedOfferVersion,expectedCandidateVersion,today]);},
guard10(key:string,value:"hire-not-consumed",id:string){return nativeTalentGuard(database,key,value,"talent_gd_hire_not_consumed",[id]);},
stageConsumeHireHandoffEffect6(..._args:unknown[]):never{return nativeWriteUnavailable();}};}
