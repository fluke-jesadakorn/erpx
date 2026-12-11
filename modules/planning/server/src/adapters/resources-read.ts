import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {requirePermission} from "@erpx/identity-access-server/public/iam-permissions";

import {nativePlanningGuard} from "./native-planning-read";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {PlanningContext} from "@erpx/planning-server/public/capacity";
import {BusinessRuleError} from '@erpx/platform-shared-server/index';import {createPlanningResourceApplication,type PlanningResourceRepository} from '@erpx/planning-server/application/resources';import {planningResourceSources as owner0} from '@erpx/organization-server/public/planning-resource-sources';
import {planningResourceSources as owner1} from '@erpx/commerce-server/public/planning-resource-sources';
import {nativePlanningCommand,type Operation} from './native-planning-command';
async function inward<T>(action:()=>Promise<T>){try{return await action();}catch(error){if(error instanceof ApiError)throw new BusinessRuleError(error.status,error.code,error.message);throw error;}}
function application(db:SqlDatabase){const repository:PlanningResourceRepository<SqlStatement>={guardResourceVersion(key:string,value:"resource",id:string,companyId:string,branchId:string,expectedVersion:number){return nativePlanningGuard(db, key, value, 'resources.guard-resource-version', [id, companyId, branchId, expectedVersion]);},
guardNoActiveAllocation(key:string,value:"active-resource-allocation",id:string){return nativePlanningGuard(db, key, value, 'resources.guard-no-active-allocation', [id]);},
prepareResourceRevision(code:string,name:string,dailyMinutes:number,value:string,status:"active" | "archived",now:number,id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareResource(resourceId:string,companyId:string,branchId:string,code:string,name:string,dailyMinutes:number,value:string,status:"active" | "archived",userId:string,now:number,now2:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
lockResource(id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
guardActiveResourceVersion(key:string,value:"resource",id:string,companyId:string,resourceVersion:number,branchId:string | null,branchId2:string | null){return nativePlanningGuard(db, key, value, 'resources.guard-active-resource-version', [id, companyId, resourceVersion, branchId, branchId2]);},
guardCalendarVersion(key:string,value:"calendar-version",id:string,workDate:string,expectedVersion:number){return nativePlanningGuard(db, key, value, 'resources.guard-calendar-version', [id, workDate, expectedVersion]);},
guardReleasedCapacity(key:string,value:"released-capacity",id:string,workDate:string,availableMinutes:number){return nativePlanningGuard(db, key, value, 'resources.guard-released-capacity', [id, workDate, availableMinutes]);},
prepareCalendar(id:string,workDate:string,availableMinutes:number,reason:string,userId:string,now:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
lockAllocatedResource(resourceId:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
guardAllocatedResourceVersion(key:string,value:string,resourceId:string,companyId:string,resourceVersion:number){return nativePlanningGuard(db, key, value, 'resources.guard-allocated-resource-version', [resourceId, companyId, resourceVersion]);},
guardAllocatedCalendarVersion(key:string,value:string,resourceId:string,workDate:string,calendarVersion:number){return nativePlanningGuard(db, key, value, 'resources.guard-allocated-calendar-version', [resourceId, workDate, calendarVersion]);},...owner0(db),...owner1(db)};return createPlanningResourceApplication({repository,clock:{now:()=>Date.now()},requirePermission:(...args)=>{try{return requirePermission(...args);}catch(error){if(error instanceof ApiError)throw new BusinessRuleError(error.status,error.code,error.message);throw error;}},commands:{replay:(...args)=>inward(()=>replayCommand(db,...args)),commit:<Result>(actor:WorkContext,key:string,operation:string,input:unknown,id:string)=>nativePlanningCommand<Result>(actor,operation as Operation,String(id),input,key)}});}
export function planningContextGuards(db: SqlDatabase,a: WorkContext,key: string,context: PlanningContext){return application(db).planningContextGuards(a,key,context);}


