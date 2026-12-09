import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import type {Row} from '@erpx/people-payroll-server/public/people-evaluation-contract';
import {operationsChildJsonSql,operationsChildAggJsonSql} from './task-delegation-source';
import {nativeOperationsLock,OPERATIONS_LOCK_EVALUATION_TASK_SOURCES} from './native-operations-plan';
import {nativeOperationsReadAll,nativeOperationsReadFirst,nativeOperationsFragmentReadAll,nativeOperationsFragmentReadFirst,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_TRUE_TRUE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTH_M0,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTH_M1,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTHHR_M0,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTHHR_M1,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_TRUE_TRUE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTH_M0,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTH_M1,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTHHR_M0,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTHHR_M1,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_NONE,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_RECORDS,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_BOTH,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_FRAG,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_FRAG} from './native-operations-read';
import {engineeringVerificationPredicate} from '@erpx/platform-administration-server/public/engineering-verification';
async function scope(database:SqlDatabase,actor:WorkContext){const ordinary=await (await import('@erpx/operations-server/public/evaluation-source-policy')).evaluationOrdinaryTaskReadScope(database,actor),project=await (await import('@erpx/projects-server/public/people-evaluation-facts')).peopleEvaluationProjectTaskReadScope(database,actor);return {where:`CASE WHEN evaluation_task.project_id IS NULL THEN (${ordinary.where}) ELSE (${project.where}) END`,args:[...ordinary.args,...project.args],ordinary:ordinary.where,project:project.where,ordinaryArgs:ordinary.args.length,projectArgs:project.args.length};}
const IMAGE_KINDS=new Map<string,string>([
 ['TRUE_TRUE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_TRUE_TRUE],
 ['WNOT_PENF_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_NONE],
 ['WNOT_PENF_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_RECORDS],
 ['WNOT_PENF_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_BOTH],
 ['WENF_PNOT_AUTH_M0',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTH_M0],
 ['WENF_PNOT_AUTH_M1',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTH_M1],
 ['WENF_PNOT_AUTHHR_M0',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTHHR_M0],
 ['WENF_PNOT_AUTHHR_M1',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTHHR_M1],
 ['WENF_PENF_AUTH_M0_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_NONE],
 ['WENF_PENF_AUTH_M0_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_RECORDS],
 ['WENF_PENF_AUTH_M0_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_BOTH],
 ['WENF_PENF_AUTH_M1_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_NONE],
 ['WENF_PENF_AUTH_M1_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_RECORDS],
 ['WENF_PENF_AUTH_M1_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_BOTH],
 ['WENF_PENF_AUTHHR_M0_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_NONE],
 ['WENF_PENF_AUTHHR_M0_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_RECORDS],
 ['WENF_PENF_AUTHHR_M0_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_BOTH],
 ['WENF_PENF_AUTHHR_M1_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_NONE],
 ['WENF_PENF_AUTHHR_M1_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_RECORDS],
 ['WENF_PENF_AUTHHR_M1_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_BOTH],
]);
const ROWS_KINDS=new Map<string,string>([
 ['TRUE_TRUE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_TRUE_TRUE],
 ['WNOT_PENF_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_NONE],
 ['WNOT_PENF_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_RECORDS],
 ['WNOT_PENF_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_BOTH],
 ['WENF_PNOT_AUTH_M0',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTH_M0],
 ['WENF_PNOT_AUTH_M1',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTH_M1],
 ['WENF_PNOT_AUTHHR_M0',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTHHR_M0],
 ['WENF_PNOT_AUTHHR_M1',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTHHR_M1],
 ['WENF_PENF_AUTH_M0_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_NONE],
 ['WENF_PENF_AUTH_M0_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_RECORDS],
 ['WENF_PENF_AUTH_M0_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_BOTH],
 ['WENF_PENF_AUTH_M1_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_NONE],
 ['WENF_PENF_AUTH_M1_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_RECORDS],
 ['WENF_PENF_AUTH_M1_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_BOTH],
 ['WENF_PENF_AUTHHR_M0_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_NONE],
 ['WENF_PENF_AUTHHR_M0_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_RECORDS],
 ['WENF_PENF_AUTHHR_M0_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_BOTH],
 ['WENF_PENF_AUTHHR_M1_NONE',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_NONE],
 ['WENF_PENF_AUTHHR_M1_RECORDS',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_RECORDS],
 ['WENF_PENF_AUTHHR_M1_BOTH',OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_BOTH],
]);
/** Exact native dispatch for both sites (20 web-auth census kinds per site,
 *  <=24 budget). Census: 45 distinct statements per site over all actor
 *  shapes x records/finance x Work/Projects/PMS enforced flags (shadow
 *  renders identically to disabled); 25 are web-auth shapes. Registered
 *  shapes exclude the finance-only permission combo (5/site). A kind is
 *  selected only when the scope rendered above is byte-identical to the
 *  registered statement: ordinary/project TRUE sentinels and arg counts,
 *  the auth shape's ordinary arg count (53/61), the PMS enforced flag the
 *  social scope was rendered with, and the records/finance permission
 *  literals. Base/HR shapes (41/49), handover-unit variants (+2 args:
 *  43/51/55/63), unselected-actor shapes, and production/engineering
 *  shapes (scheduledFeaturePredicate is not fixed text there) keep the
 *  retained prepare below. Binds/order and the scope calls above (incl.
 *  shadow purchase observations) are unchanged. */
async function pickKind(kinds:Map<string,string>,actor:WorkContext,current:Awaited<ReturnType<typeof scope>>){
 if(process.env.NODE_ENV==='production')return '';
 const wEnf=current.ordinary!=='TRUE',pEnf=current.project!=='TRUE';
 if(!wEnf&&current.ordinaryArgs!==0)return '';
 if(pEnf?current.projectArgs!==5:current.projectArgs!==0)return '';
 if(!wEnf&&!pEnf)return kinds.get('TRUE_TRUE')??'';
 let perm='NONE';
 if(pEnf){
  const {hasPermission}=await import('@erpx/identity-access-ui/lib/permissions');
  const records=hasPermission(actor,'records.read'),finance=hasPermission(actor,'finance.read');
  if(!records&&finance)return '';
  perm=records?(finance?'BOTH':'RECORDS'):'NONE';
 }
 if(!wEnf)return kinds.get(`WNOT_PENF_${perm}`)??'';
 const shape=current.ordinaryArgs===53?'AUTH':current.ordinaryArgs===61?'AUTHHR':'';
 if(!shape)return '';
 const mEnf=await (await import('@erpx/commercial-server/public/purchase-command-boundary')).pmsPackageEnforcementMode()==='enforced',m=mEnf?'M1':'M0';
 return kinds.get(pEnf?`WENF_PENF_${shape}_${m}_${perm}`:`WENF_PNOT_${shape}_${m}`)??'';
}
/** Fragment gate for the shapes the flat dispatch above declines (base/HR,
 *  finance-only, handover, unselected): the Rust template owns every fixed
 *  byte of each site and the already-rendered CASE scope fragment is spliced
 *  verbatim (census-verified byte-identical across all shapes). Production/
 *  engineering scheduled forms, empty or unsafe fragments, and
 *  placeholder/bind mismatches keep the retained prepares below. */
function evalFragmentKind(current: Awaited<ReturnType<typeof scope>>, kind: string) {
 if (process.env.NODE_ENV === 'production' && engineeringVerificationPredicate('engineering_subject.company_id') !== 'FALSE') return '';
 if (!current.where || current.where.includes(';') || current.where.includes('engineering_subject')) return '';
 if ((current.where.match(/\?/g) ?? []).length !== current.args.length) return '';
 return kind;
}
/** Query-free before the Evaluation owner's first snapshot. Social/approval
 * participants and native included-owner policies are sources of Task access. */
export async function peopleEvaluationTaskSourceLocks(database:SqlDatabase){const {workTaskApprovalSourceLocks}=await import('@erpx/workflow-server/public/work-package-obligation-sources'),{workTaskSocialSourceLocks,workTaskSocialAudienceSourceLocks}=await import('@erpx/collaboration-server/public/work-task-purchase-source'),{socialPmsSourceReadLocks}=await import('@erpx/pms-server/public/social-source-facts'),{lockScheduledFeatureSources}=await import('@erpx/pms-server/public/scheduled-feature-source-locks');await database.batch([nativeOperationsLock(OPERATIONS_LOCK_EVALUATION_TASK_SOURCES,database),workTaskApprovalSourceLocks(database),await workTaskSocialSourceLocks(database),await workTaskSocialAudienceSourceLocks(database),socialPmsSourceReadLocks(database)]);await lockScheduledFeatureSources(database);}
export async function peopleEvaluationTaskSourceImage(database:SqlDatabase,actor:WorkContext){const current=await scope(database,actor),kind=await pickKind(IMAGE_KINDS,actor,current);if(kind)return nativeOperationsReadFirst<{image:string}>(kind,[...current.args,actor.companyId],database).then(row=>row?.image??null);const fragKind=evalFragmentKind(current,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_FRAG);if(fragKind)return nativeOperationsFragmentReadFirst<{image:string}>(fragKind,[...current.args,actor.companyId],current.where,database).then(row=>row?.image??null);const {workTaskSocialFileSourceRows}=await import('@erpx/collaboration-server/public/work-task-purchase-source');return database.prepare(`SELECT jsonb_agg(jsonb_build_object('task',to_jsonb(evaluation_task),'visible',${current.where},'template',${operationsChildJsonSql('routine_templates','template','template_id','evaluation_task')},'schedule',${operationsChildJsonSql('routine_schedules','schedule','schedule_id','evaluation_task')},'delegations',${operationsChildAggJsonSql('staff_task_delegations','d','evaluation_task')},'social',social.image) ORDER BY evaluation_task.id)::text image FROM staff_tasks evaluation_task LEFT JOIN (${workTaskSocialFileSourceRows}) social ON social.id=evaluation_task.id AND social.company_id=evaluation_task.company_id WHERE evaluation_task.company_id=?`).bind(...current.args,actor.companyId).first<string>('image');}
export function peopleEvaluationStaffWorkFacts(database:SqlDatabase){return {
 async readEvaluationEvidenceSourcesTasksprojectslearning(companyId:string,userId:string|null,sourceId:string|null,sourceId2:string|null,branchId:string|null,branchId2:string|null,departmentId:string|null,departmentId2:string|null,actor:WorkContext){const current=await scope(database,actor),kind=await pickKind(ROWS_KINDS,actor,current);if(kind)return nativeOperationsReadAll<Row>(kind,[companyId,userId,sourceId,sourceId2,branchId,branchId2,departmentId,departmentId2,...current.args],database);const fragKind=evalFragmentKind(current,OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_FRAG);if(fragKind)return nativeOperationsFragmentReadAll<Row>(fragKind,[companyId,userId,sourceId,sourceId2,branchId,branchId2,departmentId,departmentId2,...current.args],current.where,database);return database.prepare(`SELECT evaluation_task.id,evaluation_task.title,evaluation_task.state,evaluation_task.completion_note,evaluation_task.version,evaluation_task.updated_at FROM staff_tasks evaluation_task WHERE evaluation_task.company_id=? AND evaluation_task.assignee_user_id=? AND evaluation_task.state='completed' AND (?::text IS NULL OR evaluation_task.id=?) AND (?::text IS NULL OR evaluation_task.branch_id=?) AND (?::text IS NULL OR evaluation_task.department_id=?) AND (${current.where}) ORDER BY evaluation_task.updated_at DESC LIMIT 100`).bind(companyId,userId,sourceId,sourceId2,branchId,branchId2,departmentId,departmentId2,...current.args).all<Row>();}
};}
