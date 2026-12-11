import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {Row} from '@erpx/commerce-server/public/commerce';
import {nativePlanningGuard,nativePlanningReadAll,PLANNING_GUARD_CAPACITY_RESERVATION,PLANNING_GUARD_COMPARISON,PLANNING_GUARD_INDEPENDENT_RECOMMENDATION,PLANNING_GUARD_ROUTING_RESOURCE,PLANNING_GUARD_UNRELEASED_SCENARIO,PLANNING_RD_SCENARIOS} from './native-planning-read';
import {nativeRecommendations,nativeResources,nativeCalendar,nativeScenario,nativeScopedRecommendation,nativeComparison,nativeExecutiveShortage,nativeExecutiveRecommendation} from './native-lane-36/client';

export function productionCommandSources(db:SqlDatabase){return {async scenarios(companyId:string,branchId:string | null,branchId2:string | null){return {results:await nativePlanningReadAll<Row>(PLANNING_RD_SCENARIOS,[companyId,branchId,branchId2],db)};},
async recommendations(companyId:string,branchId:string | null,branchId2:string | null){return nativeRecommendations(companyId,branchId,branchId2);},
async resources(companyId:string,branchId:string | null,branchId2:string | null){return nativeResources(companyId,branchId,branchId2);},
async calendar(companyId:string,branchId:string | null,branchId2:string | null){return nativeCalendar(companyId,branchId,branchId2);},
async executiveShortage(recordId:string,companyId:string,branchId:string | null,branchId2:string | null,from:string,to:string){return nativeExecutiveShortage(recordId,companyId,branchId,from,to);},
async executiveRecommendation(recordId:string,companyId:string,branchId:string | null,branchId2:string | null,from:string,to:string,eligibilityKind:"proposed"|"capacity"){return nativeExecutiveRecommendation(recordId,companyId,branchId,from,to,eligibilityKind);},
guardRoutingResource(key:string,value:string,resourceId:string,companyId:string,branchId:string | null,branchId2:string | null){return nativePlanningGuard(db, key, value, PLANNING_GUARD_ROUTING_RESOURCE, [resourceId, companyId, branchId, branchId2]);},
async comparison(comparisonScenarioId:string,companyId:string,branch_id:string | number | null,specificationId:string){return nativeComparison({comparisonScenarioId,specificationId},companyId,branch_id===null?null:String(branch_id));},
guardComparison(key:string,value:"comparison",comparisonScenarioId:string,companyId:string,value2:string,specificationId:string,value3:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_COMPARISON, [comparisonScenarioId, companyId, value2, specificationId, value3]);},
prepareScenario(id:string,companyId:string,branch_id:string | number | null,warehouseId:string,specificationId:string,specificationVersion:number,demand:number,dueDate:string,capacityMinutes:number,value:string,userId:string,now:number,now2:number,value2:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareRecommendation(recommendationId:string,id:string,value:1,demand:number,requiredMinutes:number,feasible:string,userId:string,now:number,now2:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareCalculateEvent(value:string,id:string,userId:string,value2:"Calculated from confirmed Sales demand and captured supply/capacity" | "Calculated from declared manual demand and captured supply/capacity",now:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
async scenario(id:string,companyId:string,branchId:string | null,branchId2:string | null){return nativeScenario({id},companyId,branchId);},
lockScenarioRecommendations(id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
guardUnreleasedScenario(key:string,value:"scenario",id:string,companyId:string,expectedVersion:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_UNRELEASED_SCENARIO, [id, companyId, expectedVersion]);},
prepareScenarioCancellation(now:number,id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareRecommendationCancellation(userId:string,now:number,id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareCancelEvent(value:string,id:string,value2:number,userId:string,reason:string,now:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
async scopedRecommendation(id:string,companyId:string,branchId:string | null,branchId2:string | null){return nativeScopedRecommendation({id},companyId,branchId);},
lockRecommendation(id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
guardIndependentRecommendation(key:string,value:"recommendation",id:string,expectedVersion:number,userId:string){return nativePlanningGuard(db, key, value, PLANNING_GUARD_INDEPENDENT_RECOMMENDATION, [id, expectedVersion, userId]);},
prepareRecommendationReview(status:"approved" | "rejected",userId:string,now:number,id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
guardCapacityReservation(key:string,value:string,resourceId:string,workDate:string,minutes:number,availableMinutes:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_CAPACITY_RESERVATION, [resourceId, workDate, minutes, availableMinutes]);},
prepareCapacityReservation(value:string,scenario_id:string | number | null,resourceId:string,workDate:string,minutes:number,userId:string,now:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareScenarioRelease(now:number,scenario_id:string | number | null){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareReleaseEvent(value:string,userId:string,reason:string,now:number,scenario_id:string | number | null){throw new Error("NATIVE_PLANNING_REQUIRED");},
};}
