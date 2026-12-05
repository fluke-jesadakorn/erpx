import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {hasModuleAccess} from "@erpx/platform-catalogue/module-access";
import {assignmentReadSql} from "@erpx/identity-access-server/public/record-source-authority";
import {learningPackageEnforcementMode,readPurchasedAccesses} from "@erpx/commercial-server/public/purchase-command-boundary";
import {purchasedCapabilityPredicate} from "@erpx/commercial-server/public/purchased-capability-sql";
import {clockedSourceCte,keyedRowRead,sourceLiteral} from "./learning-read-sql";
import {LEARNING_RD_METRIC_CURRENT_ASSIGNMENT,nativeLearningReadFirst} from "./native-learning-plan";
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
const capabilities={'learning-completions':'learn.results','overdue-required-learning':'learn.assignments'} as const;
export async function learningMetricHistoryAccess(database:SqlDatabase,actor:WorkContext){
 const mode=await learningPackageEnforcementMode(),access=await readPurchasedAccesses(database,mode,actor.companyId,['learn.assignments','learn.results']);if(mode!=='enforced')return {'learning-completions':true,'overdue-required-learning':true};
 const current=hasModuleAccess(actor.modules,'learning')&&hasPermission(actor,'records.read')&&!!await nativeLearningReadFirst<{allowed:boolean}>(LEARNING_RD_METRIC_CURRENT_ASSIGNMENT,[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId],database);
 return {'learning-completions':current&&access['learn.assignments'].history&&access['learn.results'].history,'overdue-required-learning':current&&access['learn.assignments'].history};
}
export async function learningMetricSource(database:SqlDatabase,actor:WorkContext,id:string){
 const access=await learningMetricHistoryAccess(database,actor);if(!access[id as keyof typeof capabilities])throw new ApiError(403,'METRIC_SOURCE_UNAVAILABLE','This Learning metric requires its purchased history and current source authority.');if(await learningPackageEnforcementMode()!=='enforced')return {sql:sourceLiteral('learning_assignments'),args:[] as unknown[]};
 const clock='learning_metric_clock.now_ms',capability=capabilities[id as keyof typeof capabilities];return {sql:`${clockedSourceCte('learning_metric_clock')} ${keyedRowRead('learning_metric_owned.*', ' FROM learning_assignments learning_metric_owned CROSS JOIN learning_metric_clock', ` WHERE ${assignmentReadSql('learning_metric_owned','records.read')} AND ${purchasedCapabilityPredicate('learning_metric_owned.company_id','learn.assignments','history',clock)} AND ${purchasedCapabilityPredicate('learning_metric_owned.company_id',capability,'history',clock)} AND ${scheduledFeaturePredicate('learning_metric_owned.company_id','learning')}`)}`,args:[actor.assignmentId,actor.userId,actor.role]};
}
