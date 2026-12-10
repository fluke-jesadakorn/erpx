import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import type {Source} from '@erpx/people-payroll-server/public/people-handoff-contract';import {nativeTalentGuard,nativeTalentReadAll,nativeTalentReadFirst,nativeTalentStatement,nativeTalentWriteStatement,TALENT_WRITE_HIRE_CONSUMPTION_RECEIPT} from "./native-talent-read";
// The hire-consumption receipt insert is planned by the native Talent write
// registry and executed by the People Payroll hire-consume caller on its own
// already-open unit beside its person/engagement/compensation effects; no
// SQL is composed here.
export function peopleHireHandoffFacts(database:SqlDatabase){return {readHireSourceRow(id:string,companyId:string){return nativeTalentReadFirst<Source>('talent_rd_hire_source_row',[id,companyId],database);},
async readHireHandoffQueueEffect(companyId:string){const results=await nativeTalentReadAll<Record<string,unknown>>('talent_rd_hire_handoff_queue',[companyId],database);return {results};},
readConsumeHireHandoffReceipt(id:string,companyId:string){return nativeTalentReadFirst<Record<string,unknown>>('talent_rd_consume_hire_handoff_receipt',[id,companyId],database);},
stageConsumeHireHandoffEffect2(candidate_id:string){return nativeTalentStatement(database,"talent_rd_consume_hire_candidate_lock",[candidate_id]);},
guard9(key:string,value:"hire-source",id:string,companyId:string,expectedOfferVersion:number,expectedCandidateVersion:number,today:string){return nativeTalentGuard(database,key,value,"talent_gd_hire_source",[id,companyId,expectedOfferVersion,expectedCandidateVersion,today]);},
guard10(key:string,value:"hire-not-consumed",id:string){return nativeTalentGuard(database,key,value,"talent_gd_hire_not_consumed",[id]);},
stageConsumeHireHandoffEffect6(id:string,handoffId:string,companyId:string,personId:string,engagementId:string,compensationId:string,offerVersion:number,candidateVersion:number,digest:string,evidenceRef:string,userId:string,key:string,now:number){return nativeTalentWriteStatement(database,TALENT_WRITE_HIRE_CONSUMPTION_RECEIPT,[id,handoffId,companyId,personId,engagementId,compensationId,offerVersion,candidateVersion,digest,evidenceRef,userId,key,now]);}};}
