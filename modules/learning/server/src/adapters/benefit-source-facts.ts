import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {LEARNING_LOCK_BENEFIT_ELIGIBILITY_SETTLEMENT,LEARNING_LOCK_BENEFIT_ELIGIBILITY_SOURCES,LEARNING_RD_BENEFIT_ELIGIBILITY_WITNESS,nativeLearningLock,nativeLearningReadFirst} from "./native-learning-plan";


/** Benefits consumes reviewed evidence through its original included contract.
 * These private source facts never confer Learning management authority. */
export function benefitEligibilitySourceLocks(database:SqlDatabase){
 return [nativeLearningLock(LEARNING_LOCK_BENEFIT_ELIGIBILITY_SOURCES,[],database)];
}
export async function benefitEligibilitySourceWitness(database:SqlDatabase,companyId:string,electionId:string){
 return nativeLearningReadFirst<string>(LEARNING_RD_BENEFIT_ELIGIBILITY_WITNESS,[companyId,electionId],database);
}

export function benefitEligibilitySettlementLocks(database:SqlDatabase){
 return [nativeLearningLock(LEARNING_LOCK_BENEFIT_ELIGIBILITY_SETTLEMENT,[],database)];
}
