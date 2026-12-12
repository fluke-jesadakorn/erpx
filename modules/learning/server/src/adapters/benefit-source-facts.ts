import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeLearningLock,nativeLearningReadFirst} from "./native-learning-plan";


/** Benefits consumes reviewed evidence through its original included contract.
 * These private source facts never confer Learning management authority. */
export function benefitEligibilitySourceLocks(database:SqlDatabase){
 return [nativeLearningLock('learning_lock_benefit_eligibility_sources',[],database)];
}
export async function benefitEligibilitySourceWitness(database:SqlDatabase,companyId:string,electionId:string){
 return nativeLearningReadFirst<string>('learning_rd_benefit_eligibility_witness',[companyId,electionId],database);
}

export function benefitEligibilitySettlementLocks(database:SqlDatabase){
 return [nativeLearningLock('learning_lock_benefit_eligibility_settlement',[],database)];
}
