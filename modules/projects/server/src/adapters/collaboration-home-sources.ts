import 'server-only';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import type {StaffActor} from '@erpx/operations-server/public/staff-policy';
import {currentAssignmentReadScope} from '@erpx/identity-access-server/public/record-source-authority';
import {projectsPackageEnforcementMode,readPurchasedAccess,checkPurchasedCapability} from '@erpx/commercial-server/public/purchase-command-boundary';
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {hasPermission} from '@erpx/identity-access-ui/lib/permissions';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {projectMemberScopeGuard,projectMemberScopeSql} from '@erpx/projects-server/adapters/project-read-projections';
import {projectOwnerOrMemberColumnSql} from '@erpx/projects-server/adapters/project-read-projections';
import {projectAssignmentScopeSql} from '@erpx/projects-server/adapters/package-obligations';
import {membersJsonSql} from '@erpx/projects-server/adapters/social-purchase-sources';
import {staffProjectByRefHead} from './read-tail-r34';
import {clockNowMsHead} from './read-tail-r41';
import {nativeProjectReadAll,nativeProjectReadFirst,PROJECTS_RD_COLLABORATION_HOME_PROJECTS,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_AUTH,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_AUTH_HR,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_HR,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_HR,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_HR,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_HR,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_HR,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_HR_PROD,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_ENG,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR_ENG,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_ENG,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR_ENG,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_ENG,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR_ENG,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_ENG,PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR_ENG} from './native-projects-read';

/** Owner-local fixed SQL for the Projects collaboration-home read family. The
 * selected-audience and home reads reuse the owner's shared membership,
 * actor-scope, members and id/title options fragments; the clock CTE keeps its
 * own MATERIALIZED frame while sharing the closed clock head. Every source
 * relation and bind order is unchanged. */
const workforceActorScope = `CROSS JOIN ${projectAssignmentScopeSql('workforce_actor_scope')}`;
const projectAudienceClock = `WITH project_audience_clock AS MATERIALIZED(${clockNowMsHead()})`;

function audienceScope(actor:StaffActor,enforced:boolean){
    const current=currentAssignmentReadScope(actor,'workforce_actor_scope');
    return {where:`p.company_id=workforce_actor_scope.company_id AND ${current.where}
      AND ${projectMemberScopeSql}
      AND ${enforced?`${hasPermission(actor,'records.read')?'TRUE':'FALSE'} AND ${purchasedCapabilityPredicate('p.company_id','projects.wbs','history','project_audience_clock.now_ms')}
      AND ${scheduledFeaturePredicate('p.company_id','projects')} AND iam_role_allows(?::text,p.company_id,'records.read')`:'TRUE'}`,
      args:[actor.companyId,actor.branchId,actor.departmentId,...current.args,actor.userId,actor.userId,...(enforced?[actor.role]:[])]};
}

/** Census dispatch for the native audience reads (see the Rust registry
 * blocks): the kind splits on enforced mode, the records.read arm, current
 * work-context authority and the HR appointment version, mirroring the
 * fragment conditions in audienceScope/currentAssignmentReadScope exactly.
 * At this site the fixed production `FALSE` render selects the `_PROD`
 * kinds and any other (engineering) render selects the `_ENG` template
 * with the exact predicate string returned as the trailing wire value;
 * the native planner strictly validates it. Site 2 below keeps its
 * TRUE/FALSE-only gate with the retained fallback for eng renders. */
function audienceOptionsKind(actor:StaffActor,enforced:boolean){
    const scheduled=enforced?scheduledFeaturePredicate('p.company_id','projects'):null;
    const auth=!!actor.authority,hr=actor.iam?.hrAppointmentVersion!==undefined;
    if(!enforced)return {kind:auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_AUTH_HR:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_AUTH):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_HR:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN),scheduled:null};
    if(scheduled==='FALSE')return {kind:hasPermission(actor,'records.read')?(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_PROD):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_PROD)):(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_PROD):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_PROD)),scheduled:null};
    if(scheduled==='TRUE')return {kind:hasPermission(actor,'records.read')?(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF)):(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM)),scheduled:null};
    return {kind:hasPermission(actor,'records.read')?(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR_ENG:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_ENG):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR_ENG:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_ENG)):(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR_ENG:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_ENG):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR_ENG:PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_ENG)),scheduled};
}
function audienceSourceKind(actor:StaffActor){
    const scheduled=scheduledFeaturePredicate('p.company_id','projects');
    if(scheduled!=='TRUE'&&scheduled!=='FALSE')return null;
    const auth=!!actor.authority,hr=actor.iam?.hrAppointmentVersion!==undefined;
    if(scheduled==='FALSE')return hasPermission(actor,'records.read')?(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_PROD):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_PROD)):(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_PROD):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_HR_PROD:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_PROD));
    return hasPermission(actor,'records.read')?(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_HR:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_HR:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF)):(auth?(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_HR:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH):(hr?PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_HR:PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM));
}

/** A Social audience is a member reference, not Project management. Keep the
 * original owner/member scope, with current selected authority and purchased
 * history checked in the source statement before its limit. */
export async function socialProjectAudienceOptions(db:SqlDatabase,actor:StaffActor){
    const mode=await projectsPackageEnforcementMode();
    if(mode==='shadow')await readPurchasedAccess(db,mode,{companyId:actor.companyId,capability:'projects.wbs'});
    const scope=audienceScope(actor,mode==='enforced');
    const dispatch=audienceOptionsKind(actor,mode==='enforced');
    return (await nativeProjectReadAll<{id:string;title:string}>(dispatch.kind,dispatch.scheduled?[...scope.args,dispatch.scheduled]:scope.args,db)).results;
}

/** Called inside the existing source-first Social owner unit. That unit already
 * leases native Projects/members, purchase facts and IAM through final effects. */
export async function socialProjectAudienceSource(db:SqlDatabase,actor:StaffActor,id:string){
    const mode=await projectsPackageEnforcementMode();
    if(mode!=='enforced'){
      if(mode==='shadow')await readPurchasedAccess(db,mode,{companyId:actor.companyId,capability:'projects.wbs'});
      return null;
    }
    await checkPurchasedCapability(db,mode,{companyId:actor.companyId,capability:'projects.wbs',purpose:'history'});
    const scope=audienceScope(actor,true);
    const kind=audienceSourceKind(actor);
    const row=kind?await nativeProjectReadFirst<{image:string}>(kind,[...scope.args,id],db):await db.prepare(`${projectAudienceClock}
      SELECT jsonb_build_object('project',to_jsonb(p),${membersJsonSql})::text image
      FROM staff_projects p CROSS JOIN project_audience_clock
      ${workforceActorScope}
      WHERE ${scope.where} AND p.id=?`).bind(...scope.args,id).first<{image:string}>();
    if(!row)throw new ApiError(403,'PROJECT_AUDIENCE_FORBIDDEN','The original Project audience is unavailable in the current assignment.');
    return row.image;
}

/** Fixed native Social aliases; no caller-provided source label or authority. */
export function socialProjectAudienceReadPredicate(){
    return `(p.audience_kind IS DISTINCT FROM 'project' OR EXISTS(${staffProjectByRefHead('1','audience_project','p.audience_id','p.company_id','\n      ')}
      AND ${projectOwnerOrMemberColumnSql('audience_project','social_purchase_actor.user_id','m')}
      AND iam_role_allows(social_purchase_actor.role,p.company_id,'records.read')
      AND ${purchasedCapabilityPredicate('p.company_id','projects.wbs','history','social_purchase_actor.now_ms')}
      AND ${scheduledFeaturePredicate('p.company_id','projects')}))`;
}

export function collaborationHomeSources(db: SqlDatabase) {
    return { async projects(companyId: string, userId: string, userId2: string) {
            return nativeProjectReadAll<{
                id: string;
                title: string;
            }>(PROJECTS_RD_COLLABORATION_HOME_PROJECTS,[companyId,userId,userId2],db);
        }, guardProjectAudience(key: string, value: "audience-project", id: string, companyId: string, userId: string, userId2: string) {
            return assertion(db, key, value, projectMemberScopeGuard(projectMemberScopeSql), [id, companyId, userId, userId2]);
        } };
}
