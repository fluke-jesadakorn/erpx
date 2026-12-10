import{visibleTask,authority}from '@erpx/operations-server/adapters/evaluation-source-policy';
import {nativeWorkforceActorScopeExists,operationsViewerClockHead,OPERATIONS_TASK_SCOPE_SQL,operationsClockProbe,operationsActorScopeInput,operationsPurchasedActorScopeClockExists} from './workforce-actor-scope-source';
import {nativeOperationsReadFirst,nativeOperationsFragmentReadFirst,OPERATIONS_RD_RECORD_TASK_PROJECT,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_TRUE,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR,OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_AUTH,OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_AUTH_HR,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P1M1,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_BASE,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_HR,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_BASE,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_HR,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_BASE,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_HR,OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_BASE,OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_HR,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P1M1,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P1M1,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR_HANDOVER,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P1M1,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_BASE_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_HR_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH_UNSELECTED,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH_HR_UNSELECTED,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P1M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P0M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P0M1,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P1M0,OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P1M1,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_UNSELECTED_HANDOVER,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR_UNSELECTED_HANDOVER,OPERATIONS_RD_RECORD_WORK_PROBE_FRAG,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_FRAG,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_FRAG} from './native-operations-read';
import {units} from '@erpx/collaboration-server/adapters/work-social-unit-state';
import {engineeringVerificationContext} from '@erpx/platform-administration-server/public/engineering-verification';
import 'server-only';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';

import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import type {WorkItem} from '@erpx/work-projection-ui/lib/work-item';
import {appsPackageEnforcementMode,projectsPackageEnforcementMode,pmsPackageEnforcementMode,readPurchasedAccess,readPurchasedAccesses} from '@erpx/commercial-server/public/purchase-command-boundary';
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';

import {projectTaskRecordPolicy} from '@erpx/operations-server/adapters/project-task-record-policy';
import {workTaskPurchaseAccess,workTaskReadScope} from '@erpx/operations-server/adapters/work-task-purchases';
import {projectTaskReadScope} from '@erpx/projects-server/public/task-purchases';
import {routineSourceReadScope} from '@erpx/operations-server/adapters/routine-source-read';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {workTaskSocialReadScope} from '@erpx/collaboration-server/public/work-task-read-policy';
import {nativeHandbookReads} from '@erpx/collaboration-ui/lib/native-handbook-page';
import {currentAssignmentReadScope} from '@erpx/identity-access-server/public/record-source-authority';
import {operationsStaffTaskExists} from './operations-staff-task-exists';
import {operationsTableExists} from './identity-policy-version-guard';
import {OPERATIONS_SELECT_1_FROM} from './read-tail-r56-sources';

/** Canonical project-source history probe shared by the Work and routine
 * metric gates. Both sites rendered the exact same bytes; only the source
 * table and the caller's scope predicate vary. Binds and SQL are unchanged. */
export const projectSourceProbe = (table: string, scopeWhere: string) => `${OPERATIONS_SELECT_1_FROM(`${table} t`)} WHERE t.company_id=? AND t.project_id IS NOT NULL AND ${scopeWhere} LIMIT 1`;

/**
 * Operations-owned policy fragment for records that point at a handbook
 * article. The native handbook service is the sole article reader; this
 * predicate only confines the already-visible Work/Records/Inbox rows to the
 * current assignment and purchase scope, and is owned here until a native
 * scope-predicate port replaces it.
 */
async function handbookReadScope(actor:WorkContext){
 if(await appsPackageEnforcementMode()!=='enforced')return {where:'TRUE',args:[] as (string|number|null)[]};
 const current=currentAssignmentReadScope(actor,'workforce_actor_scope');
 return {where:`EXISTS(${operationsClockProbe("handbook_clock")} CROSS JOIN LATERAL${operationsActorScopeInput('a.company_id','?::text branch_id','?::text department_id')}workforce_actor_scope WHERE ${current.where} AND ${scheduledFeaturePredicate('a.company_id','collaboration')} AND ${purchasedCapabilityPredicate('a.company_id','work.handbook','history','handbook_clock.now_ms')})`,args:[actor.branchId,actor.departmentId,...current.args]};
}
async function handbookSourceReadScope(actor:WorkContext,surface:'records'|'staff'|'inbox'){
 if(await appsPackageEnforcementMode()!=='enforced')return {where:'TRUE',args:[] as (string|number|null)[]};
 const id=surface==='records'?'workspace_records.id':surface==='staff'?'staff_notifications.record_id':'e.source_id',company=surface==='records'?'workspace_records.company_id':surface==='staff'?'staff_notifications.company_id':'e.company_id',scope=await handbookReadScope(actor),actual=operationsTableExists('handbook_articles original_handbook',`original_handbook.id=${id}`),visible=operationsTableExists('handbook_articles a',`a.id=${id} AND a.company_id=${company} AND ${scope.where} AND ((a.archived=0 AND a.published_revision IS NOT NULL) OR ?::text='holding_owner' OR ${operationsTableExists('handbook_editors editor','editor.company_id=a.company_id AND editor.user_id=?')}))`);
 const type=surface==='staff'?'staff_notifications.record_type':'e.source_type';
 return {where:surface==='records'?`(NOT ${actual} OR ${visible})`:`(${type} NOT IN ('handbook','handbook_article') OR ${visible})`,args:[...scope.args,actor.role,actor.userId]};
}
/** Native handbook read guard for a single original source. */
async function requireHandbookWorkspaceRead(actor:WorkContext,id:string){
 if(await appsPackageEnforcementMode()==='disabled')return;
 try{await (await nativeHandbookReads(actor,actor.holdingSlug)).handbookArticle(actor,id);}
 catch(error){if(error instanceof ApiError&&[403,404].includes(error.status))throw new ApiError(404,'ARTICLE_NOT_FOUND','This original handbook source is unavailable.');throw error;}
}

/** Fixed completed-task reference alias; actual Project tasks use their named
 * Project reader instead of acquiring ordinary Work purchases. */

/** Native identity determines Task ownership. Project foundations continue
 * through their own reader; a source label cannot grant ordinary Work access. */
export async function workSourceReadScope(database:SqlDatabase,actor:WorkContext,surface:'records'|'staff'|'inbox'){
 const mode=await appsPackageEnforcementMode();if(mode!=='enforced'){
  if(mode==='shadow')await readPurchasedAccess(database,mode,{companyId:actor.companyId,capability:'work.actions'});
  return {where:'TRUE',args:[] as unknown[]};
 }
 const id=surface==='records'?'workspace_records.id':surface==='staff'?'staff_notifications.record_id':'e.source_id',company=surface==='records'?'workspace_records.company_id':surface==='staff'?'staff_notifications.company_id':'e.company_id';
 const projectTaskExists=operationsStaffTaskExists('work_record_project',id,`work_record_project.company_id=${company} AND work_record_project.project_id IS NOT NULL`);
 const task=await visibleTask(database,actor,id,company),handbook=await handbookSourceReadScope(actor,surface),actual=operationsStaffTaskExists('work_record_task',id,'work_record_task.project_id IS NULL');
 if(surface!=='records'){
  const type=surface==='staff'?'staff_notifications.record_type':'e.source_type';
  return {where:`(${type} NOT IN ('task','staff_task','staff_task_alert') OR ${projectTaskExists} OR ${task.where}) AND ${handbook.where}`,args:[...task.args,...handbook.args]};
 }
 const current=authority(actor);
 return {where:`(NOT ${actual} OR ${task.where}) AND (module_id<>'operations' OR ${projectTaskExists} OR ${operationsPurchasedActorScopeClockExists(`${company} company_id`,'workspace_records.branch_id','workspace_records.department_id',current.where)}) AND ${handbook.where}`,args:[...task.args,...current.args,...handbook.args]};
}
/** Fragment gate for the three probes below: the Rust template owns the
 *  fixed probe head/tail and the already-rendered scope fragment is spliced
 *  verbatim (census-verified byte-identical for every modeled shape).
 *  Scope fragments that reach this gate are unreachable when rejected:
 *  every producer (the task/no-task record scopes, the projection scope and
 *  the routine scope) renders a non-empty, semicolon-free fragment with
 *  placeholders in lockstep with its args, and an engineering_subject
 *  marker appears only through the production scheduled-form wrap, which
 *  is rendered only under the same engineering context checked here.
 *  Exact-kind-unmodeled shapes (authority-absent base, handover and
 *  unselected witnesses, remaining mode/flag classes) are served by the
 *  registered FRAG templates; a rejected fragment fails closed with no
 *  fallback planner call. */
function probeFragmentKind(where: string, args: readonly unknown[], kind: string) {
 if (!where || where.includes(';')) return '';
 if (where.includes('engineering_subject') && !(process.env.NODE_ENV === 'production' && engineeringVerificationContext())) return '';
 if ((where.match(/\?/g) ?? []).length !== args.length) return '';
 return kind;
}
function probeFragmentUnavailable(): never {
 throw new ApiError(503, 'OPERATIONS_NATIVE_READ_UNAVAILABLE', 'The native Operations read service is unavailable.');
}
export async function requireWorkWorkspaceRecordRead(database:SqlDatabase,actor:WorkContext,moduleId:string,id:string){
 const mode=await appsPackageEnforcementMode();if(mode==='disabled')return;
 if(moduleId==='collaboration')await requireHandbookWorkspaceRead(actor,id);
 const task=await nativeOperationsReadFirst<{project_id:string|null}>(OPERATIONS_RD_RECORD_TASK_PROJECT,[id,actor.companyId],database);
 if(task?.project_id||!task&&moduleId!=='operations')return;
 if(mode==='shadow'){await readPurchasedAccess(database,mode,{companyId:actor.companyId,capability:'work.actions'});return;}
 const source=task?await visibleTask(database,actor,'work_record_input.id','work_record_input.company_id'):null,current=authority(actor);
 const where=source?.where??operationsPurchasedActorScopeClockExists('?::text company_id','?::text branch_id','?::text department_id',current.where),args=source?.args??[actor.companyId,actor.branchId,actor.departmentId,...current.args];
 /** Exact native dispatch for the Work record guard (68 census statements:
  * 20 selected non-handover + 16 handover-selected + 16 unselected +
  * 16 unselected-handover). A kind is selected only when the rendered
  * where/args are byte-identical to the registered statement: no-task
  * shapes (args 19 base / 25 auth / 23 HR / 29 auth+HR — the no-task
  * branch has no social scope, so neither a handover unit nor unselection
  * can shift it), or task-branch shapes under the same Projects/PMS
  * enforced flags the social scope was rendered with (shadow renders
  * identically to disabled there): selected 41/53/49/61 with args
  * 43/51/55/63 on the handover witness, unselected 22/26/28/32 without
  * it, and unselected+handover 24/28/30/34 only when BOTH witnesses hold
  * (handover unit present and the actorScope `selected()` predicate
  * false). The handover witness branch is narrowed by its exact length
  * set so unselected+handover shapes fall through to their own branch;
  * every other shape keeps its existing kind or the registered FRAG
   * template; a gate-rejected fragment is unreachable (see
   * probeFragmentKind) and fails closed with no fallback planner call.
  * Binds/order unchanged; the retired `.first('allowed')` truthiness is
  * `!row?.allowed`. */
 let workKind='';
 if(!source){if(args.length===25)workKind=OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_AUTH;else if(args.length===29)workKind=OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_AUTH_HR;else if(args.length===19)workKind=OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_BASE;else if(args.length===23)workKind=OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_HR;}
 else if(units.get(database)?.handover&&[43,51,55,63].includes(args.length)){
  if([43,51,55,63].includes(args.length)){
   const pEnf=await projectsPackageEnforcementMode()==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced';
   workKind=args.length===43?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_HANDOVER_P0M0))
    :args.length===51?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_HANDOVER_P0M0))
    :args.length===55?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HANDOVER_P0M0))
    :(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_HANDOVER_P0M0));
  }
 }
 else if(units.get(database)?.handover&&!(typeof actor.assignmentId==='string'&&typeof actor.role==='string'&&'branchId' in actor&&'departmentId' in actor)){
  if([24,28,30,34].includes(args.length)){
   const pEnf=await projectsPackageEnforcementMode()==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced';
   workKind=args.length===24?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_HANDOVER_P0M0))
    :args.length===28?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_HANDOVER_P0M0))
    :args.length===30?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_HANDOVER_P0M0))
    :(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_HANDOVER_P0M0));
  }
 }
 else if(!(typeof actor.assignmentId==='string'&&typeof actor.role==='string'&&'branchId' in actor&&'departmentId' in actor)){
  if([22,26,28,32].includes(args.length)){
   const pEnf=await projectsPackageEnforcementMode()==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced';
   workKind=args.length===22?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_UNSELECTED_P0M0))
    :args.length===26?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_UNSELECTED_P0M0))
    :args.length===28?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_UNSELECTED_P0M0))
    :(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_UNSELECTED_P0M0));
  }
 }
 else if(args.length===53||args.length===61){
  const pEnf=await projectsPackageEnforcementMode()==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',hr=args.length===61;
  workKind=!hr?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P0M0))
   :(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P0M0));
 }
 else if(args.length===41||args.length===49){
  const pEnf=await projectsPackageEnforcementMode()==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',hr=args.length===49;
  workKind=!hr?(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_BASE_P0M0))
   :(pEnf?(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P1M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P1M0):(mEnf?OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P0M1:OPERATIONS_RD_RECORD_WORK_PROBE_TASK_HR_P0M0));
 }
 if(workKind){const row=await nativeOperationsReadFirst<{allowed:unknown}>(workKind,[...args,id,actor.companyId],database);if(!row?.allowed)throw new ApiError(404,'WORK_SOURCE_NOT_FOUND','The original Work source is unavailable to this current assignment.');}
 else if(probeFragmentKind(where,args,OPERATIONS_RD_RECORD_WORK_PROBE_FRAG)){const row=await nativeOperationsFragmentReadFirst<{allowed:unknown}>(OPERATIONS_RD_RECORD_WORK_PROBE_FRAG,[...args,id,actor.companyId],where,database);if(!row?.allowed)throw new ApiError(404,'WORK_SOURCE_NOT_FOUND','The original Work source is unavailable to this current assignment.');}
 else probeFragmentUnavailable();
}
export async function filterWorkTaskWork(database:SqlDatabase,actor:WorkContext,items:WorkItem[]){
 if(await appsPackageEnforcementMode()==='disabled'||!items.some(item=>item.type==='staff_task'))return items;
 const output:WorkItem[]=[];
 for(const item of items){
  if(item.type!=='staff_task'){output.push(item);continue;}
  try{
   const access=await workTaskPurchaseAccess(database,actor,item.id);if(!access){output.push(item);continue;}
   const owner=await import('@erpx/operations-server/public/staff-task-read'),task=await (await import('@erpx/operations-server/public/staff-task-read')).getTask(database,actor,item.id),state=await owner.taskWorkState(database,actor,task);
   if(state.permittedActions.some(action=>['edit','submit','start','save-progress','complete','approve','reject'].includes(action))){output.push(item);continue;}
   output.push({...item,canAct:false,actionKind:'work',queue:item.queue==='completed'?'completed':'waiting',relationships:(item.relationships??[]).filter(value=>!['assigned','approval'].includes(value)),flow:item.flow?{...item.flow,canAct:false,canManage:false}:undefined});
  }catch(error){if(error instanceof ApiError&&[403,404].includes(error.status))continue;throw error;}
 }
 return output;
}
/** Fixed native alias t, shared by metric rows and later evidence pages. The
 * original metric cohort still determines which visible tasks are counted. */
export async function workTaskProjectionReadScope(database:SqlDatabase,actor:WorkContext){
 if(await appsPackageEnforcementMode()==='disabled'&&await projectsPackageEnforcementMode()==='disabled')return {where:'TRUE',args:[] as unknown[]};
 const work=await workTaskReadScope(database,actor),project=await projectTaskReadScope(database,actor),social=await workTaskSocialReadScope(database,actor),current=authority(actor),viewer='work_projection_viewer';
 return {where:`(${work.where}) AND (${project.where}) AND (${social.where}) AND ${operationsViewerClockHead(viewer,' ')}${viewer} CROSS JOIN LATERAL${OPERATIONS_TASK_SCOPE_SQL}workforce_actor_scope WHERE ${current.where} AND ${projectTaskRecordPolicy('t.id','t.company_id',viewer)})`,args:[...work.args,...social.args,actor.userId,actor.assignmentId,...current.args]};
}
export async function workMetricHistoryAccess(database:SqlDatabase,actor:WorkContext){
 const mode=await appsPackageEnforcementMode(),projectMode=await projectsPackageEnforcementMode();
 const result=(tasks:boolean,routines:boolean)=>({'my-tasks':tasks,'open-operations-exceptions':tasks,'exception-resolution-time':tasks,'operations-escalations':tasks,routines});
 if(mode==='disabled'&&projectMode==='disabled')return result(true,true);
 const work=await readPurchasedAccesses(database,mode,actor.companyId,['work.actions','work.advanced-routines']),project=await readPurchasedAccess(database,projectMode,{companyId:actor.companyId,capability:'projects.tasks'});
 const live=mode==='disabled'&&projectMode==='disabled'||await nativeWorkforceActorScopeExists(database,actor);
 if(!live)return result(false,false);
 const source=await workTaskProjectionReadScope(database,actor);
 /** Exact native dispatch for the Work task project probe (104 census
  * statements: 36 selected non-handover + 16 handover-selected + 36
  * unselected + 16 unselected-handover). A kind is selected only when the
  * rendered scope is byte-identical to the registered statement: the exact
  * source-args length for the shape (auth 24/53/82/107, authority+HR
  * 28/61/94/123, base 18/41/64/83, HR 22/49/76/99; unselected Wenf
  * 45/53/57/65, unselected non-Wenf 18/22/24/26/28/30/32/36 by class,
  * unselected-handover Wenf 49/57/61/69 by shape) under the mode class
  * that produced it (Work mode, Projects enforced flag — Projects shadow
  * is its own class only beside Work disabled — and PMS enforced flag;
  * shadow renders identically to disabled for the flag-only classes).
  * Handover-selected shapes are selected only on the unit-state witness
  * below with lengths 87/103/111/127 by shape (the Wenf classes shifted by
  * the handover social binds); unselected+handover shapes only when BOTH
  * witnesses hold (unit present and `selected()` false), behind the
  * handover branch narrowed to its exact length set so they fall through
  * to their own branch. The TRUE-purchase class is unreachable here (the
  * both-disabled early return above), and existing kinds keep priority
  * for every other shape; the rest take the registered FRAG template and
   * a gate-rejected fragment fails closed. Binds unchanged. */
 let taskKind='';
 if(units.get(database)?.handover&&mode==='enforced'&&[87,103,111,127].includes(source.args.length)){
  if(mode==='enforced'&&[87,103,111,127].includes(source.args.length)){
   const pEnf=projectMode==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',n=source.args.length;
   taskKind=n===87?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE_HANDOVER))
    :n===103?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR_HANDOVER))
    :n===111?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HANDOVER))
    :(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR_HANDOVER));
  }
 }
 else if(units.get(database)?.handover&&!(typeof actor.assignmentId==='string'&&typeof actor.role==='string'&&'branchId' in actor&&'departmentId' in actor)){
  if(mode==='enforced'&&[49,57,61,69].includes(source.args.length)){
   const pEnf=projectMode==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',n=source.args.length;
   taskKind=n===49?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE_UNSELECTED_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE_UNSELECTED_HANDOVER))
    :n===57?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR_UNSELECTED_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR_UNSELECTED_HANDOVER))
    :n===61?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_UNSELECTED_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_UNSELECTED_HANDOVER))
    :(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR_UNSELECTED_HANDOVER):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR_UNSELECTED_HANDOVER:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR_UNSELECTED_HANDOVER));
  }
 }
 else if(!(typeof actor.assignmentId==='string'&&typeof actor.role==='string'&&'branchId' in actor&&'departmentId' in actor)&&mode!=='enforced'){
  if([18,22,24,26,28,30,32,36].includes(source.args.length)){
   const pEnf=projectMode==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',n=source.args.length;
   taskKind=!pEnf&&!mEnf&&n===18?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_BASE_UNSELECTED
    :!pEnf&&!mEnf&&n===24?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH_UNSELECTED
    :!pEnf&&!mEnf&&n===22?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_HR_UNSELECTED
    :!pEnf&&!mEnf&&n===28?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH_HR_UNSELECTED
    :mode==='disabled'&&projectMode==='shadow'&&mEnf&&n===22?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_BASE_UNSELECTED
    :mode==='disabled'&&projectMode==='shadow'&&mEnf&&n===28?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH_UNSELECTED
    :mode==='disabled'&&projectMode==='shadow'&&mEnf&&n===26?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_HR_UNSELECTED
    :mode==='disabled'&&projectMode==='shadow'&&mEnf&&n===32?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH_HR_UNSELECTED
    :pEnf&&!mEnf&&n===26?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_BASE_UNSELECTED
    :pEnf&&!mEnf&&n===32?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH_UNSELECTED
    :pEnf&&!mEnf&&n===30?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_HR_UNSELECTED
    :pEnf&&!mEnf&&n===36?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH_HR_UNSELECTED
    :pEnf&&mEnf&&n===26?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_BASE_UNSELECTED
    :pEnf&&mEnf&&n===32?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH_UNSELECTED
    :pEnf&&mEnf&&n===30?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_HR_UNSELECTED
    :pEnf&&mEnf&&n===36?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH_HR_UNSELECTED
    :mode==='shadow'&&!pEnf&&mEnf&&n===26?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_BASE_UNSELECTED
    :mode==='shadow'&&!pEnf&&mEnf&&n===32?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH_UNSELECTED
    :mode==='shadow'&&!pEnf&&mEnf&&n===30?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_HR_UNSELECTED
    :mode==='shadow'&&!pEnf&&mEnf&&n===36?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH_HR_UNSELECTED:'';
  }
 }
 else if(!(typeof actor.assignmentId==='string'&&typeof actor.role==='string'&&'branchId' in actor&&'departmentId' in actor)){
  if(mode==='enforced'&&[45,53,57,65].includes(source.args.length)){
   const pEnf=projectMode==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',n=source.args.length;
   taskKind=n===45?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE_UNSELECTED):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE_UNSELECTED))
    :n===53?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR_UNSELECTED):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR_UNSELECTED))
    :n===57?(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_UNSELECTED):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_UNSELECTED))
    :(pEnf?(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR_UNSELECTED):(mEnf?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR_UNSELECTED:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR_UNSELECTED));
  }
 }
 else if([24,28,53,61,82,94,107,123].includes(source.args.length)){
  const pEnf=projectMode==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',hr=[28,61,94,123].includes(source.args.length),n=source.args.length;
  taskKind=mode!=='enforced'&&!pEnf&&!mEnf&&(n===24||n===28)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH)
   :mode==='disabled'&&projectMode==='shadow'&&mEnf&&(n===53||n===61)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH)
   :mode!=='enforced'&&pEnf&&!mEnf&&(n===82||n===94)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH)
   :mode!=='enforced'&&pEnf&&mEnf&&(n===82||n===94)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH)
   :mode==='shadow'&&!pEnf&&mEnf&&(n===82||n===94)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH)
   :mode==='enforced'&&!pEnf&&!mEnf&&(n===107||n===123)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH)
   :mode==='enforced'&&!pEnf&&mEnf&&(n===107||n===123)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH)
   :mode==='enforced'&&pEnf&&!mEnf&&(n===107||n===123)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH)
   :mode==='enforced'&&pEnf&&mEnf&&(n===107||n===123)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH):'';
 }
 else if([18,22,41,49,64,76,83,99].includes(source.args.length)){
  const pEnf=projectMode==='enforced',mEnf=await pmsPackageEnforcementMode()==='enforced',hr=[22,49,76,99].includes(source.args.length),n=source.args.length;
  taskKind=mode!=='enforced'&&!pEnf&&!mEnf&&(n===18||n===22)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_BASE)
   :mode==='disabled'&&projectMode==='shadow'&&mEnf&&(n===41||n===49)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_BASE)
   :mode!=='enforced'&&pEnf&&!mEnf&&(n===64||n===76)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_BASE)
   :mode!=='enforced'&&pEnf&&mEnf&&(n===64||n===76)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_BASE)
   :mode==='shadow'&&!pEnf&&mEnf&&(n===64||n===76)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_BASE)
   :mode==='enforced'&&!pEnf&&!mEnf&&(n===83||n===99)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_BASE)
   :mode==='enforced'&&!pEnf&&mEnf&&(n===83||n===99)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_BASE)
   :mode==='enforced'&&pEnf&&!mEnf&&(n===83||n===99)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_BASE)
   :mode==='enforced'&&pEnf&&mEnf&&(n===83||n===99)?(hr?OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_HR:OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_BASE):'';
 }
 const projectTask=project.history&&!!(taskKind?await nativeOperationsReadFirst(taskKind,[actor.companyId,...source.args],database):probeFragmentKind(source.where,source.args,OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_FRAG)?await nativeOperationsFragmentReadFirst(OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_FRAG,[actor.companyId,...source.args],source.where,database):probeFragmentUnavailable());
 const routineScope=await routineSourceReadScope(database,actor);
 /** Exact native dispatch for the routine project probe (13 census statements:
  * literal TRUE scope reaches every actor shape; the other twelve are keyed by
  * routine args length — 27/28 authority, 31/32 authority+HR, 21/22 base,
  * 25/26 HR-only — under the same enforced flags the scope was rendered with).
  * A kind is selected only when the rendered scope is byte-identical to the
  * registered statement; every other shape takes the registered FRAG template
  * below, and a gate-rejected fragment fails closed. Binds and
   * `.first()` truthiness unchanged. */
 const routineKind=routineScope.where==='TRUE'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_TRUE
  :routineScope.args.length===27&&mode==='enforced'&&projectMode!=='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH
  :routineScope.args.length===31&&mode==='enforced'&&projectMode!=='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR
  :routineScope.args.length===28&&mode!=='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH
  :routineScope.args.length===32&&mode!=='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR
  :routineScope.args.length===28&&mode==='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH
  :routineScope.args.length===32&&mode==='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR
  :routineScope.args.length===21&&mode==='enforced'&&projectMode!=='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_BASE
  :routineScope.args.length===25&&mode==='enforced'&&projectMode!=='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_HR
  :routineScope.args.length===22&&mode!=='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_BASE
  :routineScope.args.length===26&&mode!=='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_HR
  :routineScope.args.length===22&&mode==='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_BASE
  :routineScope.args.length===26&&mode==='enforced'&&projectMode==='enforced'?OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_HR:'';
 const projectRoutine=project.history&&!!(routineKind?await nativeOperationsReadFirst(routineKind,[actor.companyId,...routineScope.args],database):probeFragmentKind(routineScope.where,routineScope.args,OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_FRAG)?await nativeOperationsFragmentReadFirst(OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_FRAG,[actor.companyId,...routineScope.args],routineScope.where,database):probeFragmentUnavailable());
 const tasks=live&&(work['work.actions'].history||projectTask),routines=live&&(work['work.actions'].history&&work['work.advanced-routines'].history||projectRoutine);
 return result(tasks,routines);
}
