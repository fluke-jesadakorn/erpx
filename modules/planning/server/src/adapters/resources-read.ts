import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {requirePermission} from "@erpx/identity-access-server/public/iam-permissions";

import {nativePlanningGuard,PLANNING_GUARD_ACTIVE_RESOURCE_VERSION,PLANNING_GUARD_ALLOCATED_CALENDAR_VERSION,PLANNING_GUARD_ALLOCATED_RESOURCE_VERSION,PLANNING_GUARD_CALENDAR_VERSION,PLANNING_GUARD_NO_ACTIVE_ALLOCATION,PLANNING_GUARD_RELEASED_CAPACITY,PLANNING_GUARD_RESOURCE_VERSION} from "./native-planning-read";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {PlanningContext} from "@erpx/planning-server/public/capacity";
import {BusinessRuleError} from '@erpx/platform-shared-server/index';import {createPlanningResourceApplication,type PlanningResourceRepository} from '@erpx/planning-server/application/resources';import {planningResourceSources as owner0} from '@erpx/organization-server/public/planning-resource-sources';
import {planningResourceSources as owner1} from '@erpx/commerce-server/public/planning-resource-sources';
import {nativePlanningCommand,type Operation} from './native-planning-command';
async function inward<T>(action:()=>Promise<T>){try{return await action();}catch(error){if(error instanceof ApiError)throw new BusinessRuleError(error.status,error.code,error.message);throw error;}}
async function exposed<T>(action:()=>Promise<T>){try{return await action();}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}}
function application(db:SqlDatabase){const repository:PlanningResourceRepository<SqlStatement>={guardResourceVersion(key:string,value:"resource",id:string,companyId:string,branchId:string,expectedVersion:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_RESOURCE_VERSION, [id, companyId, branchId, expectedVersion]);},
guardNoActiveAllocation(key:string,value:"active-resource-allocation",id:string){return nativePlanningGuard(db, key, value, PLANNING_GUARD_NO_ACTIVE_ALLOCATION, [id]);},
prepareResourceRevision(code:string,name:string,dailyMinutes:number,value:string,status:"active" | "archived",now:number,id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
prepareResource(resourceId:string,companyId:string,branchId:string,code:string,name:string,dailyMinutes:number,value:string,status:"active" | "archived",userId:string,now:number,now2:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
lockResource(id:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
guardActiveResourceVersion(key:string,value:"resource",id:string,companyId:string,resourceVersion:number,branchId:string | null,branchId2:string | null){return nativePlanningGuard(db, key, value, PLANNING_GUARD_ACTIVE_RESOURCE_VERSION, [id, companyId, resourceVersion, branchId, branchId2]);},
guardCalendarVersion(key:string,value:"calendar-version",id:string,workDate:string,expectedVersion:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_CALENDAR_VERSION, [id, workDate, expectedVersion]);},
guardReleasedCapacity(key:string,value:"released-capacity",id:string,workDate:string,availableMinutes:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_RELEASED_CAPACITY, [id, workDate, availableMinutes]);},
prepareCalendar(id:string,workDate:string,availableMinutes:number,reason:string,userId:string,now:number){throw new Error("NATIVE_PLANNING_REQUIRED");},
lockAllocatedResource(resourceId:string){throw new Error("NATIVE_PLANNING_REQUIRED");},
guardAllocatedResourceVersion(key:string,value:string,resourceId:string,companyId:string,resourceVersion:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_ALLOCATED_RESOURCE_VERSION, [resourceId, companyId, resourceVersion]);},
guardAllocatedCalendarVersion(key:string,value:string,resourceId:string,workDate:string,calendarVersion:number){return nativePlanningGuard(db, key, value, PLANNING_GUARD_ALLOCATED_CALENDAR_VERSION, [resourceId, workDate, calendarVersion]);},...owner0(db),...owner1(db)};return createPlanningResourceApplication({repository,clock:{now:()=>Date.now()},requirePermission:(...args)=>{try{return requirePermission(...args);}catch(error){if(error instanceof ApiError)throw new BusinessRuleError(error.status,error.code,error.message);throw error;}},commands:{replay:(...args)=>inward(()=>replayCommand(db,...args)),commit:<Result>(actor:WorkContext,key:string,operation:string,input:unknown,id:string)=>nativePlanningCommand<Result>(actor,operation as Operation,String(id),input,key)}});}
/**
 * The owner Rust command route is the sole write authority. Replay stays on
 * the caller's unit; purchase admission and work-scope guards stay in TS. The
 * business write, receipt, audit and outbox commit together in Rust.
 */
export async function saveProductionResource(a: WorkContext,id: string | null,raw: unknown,key: string){const {write:db}=await holdingResources(a.holdingId);const i=resourceSchema.parse(raw);const operation:Operation=id?"planning.resource.update":"planning.resource.create";const resourceId=id??`production-resource-${key}`;return withManufacturingPurchasedCommand(db,a,{key,operation,target:{kind:"resource",id:resourceId},purpose:id&&i.status==="archived"?"settle-existing":"new-work",permission:"records.review",module:"planning",existing:Boolean(id)},()=>exposed(async()=>{const prior=await inward(()=>replayCommand(db,a,key,operation,resourceId,i));if(prior)return prior;return nativePlanningCommand(a,operation,resourceId,i,key);}));}
export async function saveProductionResourceCalendar(a: WorkContext,id: string,raw: unknown,key: string){const {write:db}=await holdingResources(a.holdingId);const i=calendarSchema.parse(raw);const operation:Operation="planning.resource.calendar";return withManufacturingPurchasedCommand(db,a,{key,operation,target:{kind:"resource",id},purpose:"new-work",permission:"records.review",module:"planning",existing:true},()=>exposed(async()=>{const prior=await inward(()=>replayCommand(db,a,key,operation,id,i));if(prior)return prior;return nativePlanningCommand(a,operation,id,i,key);}));}
export function planningContextGuards(db: SqlDatabase,a: WorkContext,key: string,context: PlanningContext){return application(db).planningContextGuards(a,key,context);}


import {resourceSchema,calendarSchema} from "@erpx/planning-server/domain/resources";
import {withManufacturingPurchasedCommand} from "@erpx/manufacturing-server/public/purchases";
