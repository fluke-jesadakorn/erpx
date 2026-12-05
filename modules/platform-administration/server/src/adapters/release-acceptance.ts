import {releaseRevisionTable,releaseCurrencyPredicate,releaseRevisionReadSql,latestReleaseIdSql,latestReleaseRowSql,releaseAcceptanceRowSql,activeBranchCountSql,businessAcceptanceSetupSql,releaseAcceptanceExistsSql,releaseTableExistsSql,derivedSourceExistsSql} from "@erpx/platform-administration-server/adapters/release-predicate";
import {executeNativeAll,executeNativeFirst} from "@erpx/platform-runtime-server/public/native-plan";
import {nativePlatformLock,PL_LOCK_LEGAL_RELEASE_REVISION_SHARE,PL_LOCK_RELEASE_ROW,PL_LOCK_RELEASE_REVISION_SHARE} from "./native-platform-lock";
import { platformOwnerProjectionSources as identity_accessPlatformSources } from "@erpx/identity-access-server/public/platform-owner-projection-sources";
import "server-only";
import {createHash} from "node:crypto";
import artifact from "@erpx/platform-catalogue/release-artifact.json";
import {productionScope,legalProductionScope,type ReleaseScopeVersion} from "@erpx/platform-catalogue/production-scope";
import { samePerson } from "@erpx/identity-access-ui/lib/iam";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {executeReleaseCommand} from "./native-release-command";
import { nativeOwnerWrite } from "./native-owner-write";
import {authorityGuard,companyAuthority} from "@erpx/operations-server/public/staff-policy";
import {prepareAttachmentBinding} from "@erpx/files-server/public/attachments/service";
import {createReleaseAcceptanceApplication,type ReleaseRepository} from "@erpx/platform-administration-server/application/release-acceptance";
import type {ReleaseRow,ReviewRow} from "@erpx/platform-administration-server/domain/release-acceptance";
import { nativeReleaseEvents } from '@erpx/collaboration-server/public/native/native-release-events';

/** Code-owned guard SQL repeated across release command steps. Kept here once so
 * owner guards never repeat the same fixed statement in every command step. */
export const RELEASE_VERSION_GUARD_SQL = releaseAcceptanceExistsSql('company_id=? AND id=? AND version=? AND revoked_at IS NULL');

/** Code-owned SQL expressions only. Used by owner, API, queue and scheduled guards. */


async function inputsGuard(db: SqlDatabase, actor: WorkContext, key: string, revision: number, setupVersion: number, scope: ReleaseScopeVersion) {
  return [
    await nativeOwnerWrite(db,scope===legalProductionScope.version?'pl_legal_release_revision_init':'pl_release_revision_init',[actor.companyId],`pl-revision:${key}:${scope}`,{companyId:actor.companyId}),
    nativePlatformLock(db,scope===legalProductionScope.version?PL_LOCK_LEGAL_RELEASE_REVISION_SHARE:PL_LOCK_RELEASE_REVISION_SHARE,[actor.companyId]),
    assertion(db, key, 'release-configuration', releaseTableExistsSql(releaseRevisionTable(scope), 'company_id=? AND revision=?'), [actor.companyId, revision]),
    assertion(db, key, 'release-setup', `EXISTS(${businessAcceptanceSetupSql('?', { acceptedVersion: '?' })})`, [actor.companyId, setupVersion]),
    ...(scope === productionScope.version ? [assertion(db, key, 'release-establishment', `(${activeBranchCountSql('?')})=1`, [actor.companyId]),
    assertion(db, key, 'release-currency', releaseCurrencyPredicate('?'), [actor.companyId])] : []),
  ];
}


function repository(db:SqlDatabase,companyId:string,work?:WorkContext):ReleaseRepository {
  const workActor=()=>{if(!work)throw new ApiError(403,'RELEASE_REVIEW_AUTHORITY_REQUIRED','Open the Company workspace.');return work;};
  return {
  inputFacts:async scope=>{const [revision,setup,branches,currency]=await Promise.all([
  executeNativeFirst<{revision:number}>(db,{sql:releaseRevisionReadSql(scope),values:[companyId]}),
  executeNativeFirst<{version:number;status:string}>(db,{sql:businessAcceptanceSetupSql('?', { columns: 'version,status' }),values:[companyId]}),
  executeNativeFirst<{count:number}>(db,{sql:activeBranchCountSql('?', { countAlias: 'count' }),values:[companyId]}),
  executeNativeFirst<{compatible:boolean}>(db,{sql:`SELECT ${releaseCurrencyPredicate('?')} AS compatible`,values:[companyId]})]);return {revision,setup,branches,currency};},
  row:(releaseId,scope)=>executeNativeFirst<ReleaseRow>(db,{sql:latestReleaseRowSql('*', releaseId?'AND id=?':'AND scope_version=?'),values:[companyId,releaseId??scope]}),
  latest:scope=>executeNativeFirst<{id:string}>(db,{sql:latestReleaseRowSql('id','AND scope_version=?'),values:[companyId,scope]}),
  reviews:async row=>(await executeNativeAll<ReviewRow>(db,{sql:`SELECT g.*,EXISTS(${derivedSourceExistsSql(identity_accessPlatformSources.assignments,'a',`a.id=g.assignment_id
     AND a.company_id=g.company_id AND a.user_id=g.reviewer_id AND a.scope_kind='holding'
     AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
     AND iam_principal_active(a.user_id,a.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
     AND iam_role_allows(a.role,a.company_id,g.permission)
     AND NOT iam_same_person(g.reviewer_id,?,g.company_id)`)}) authority_current
     FROM company_release_gate_reviews g WHERE g.company_id=? AND g.release_id=?`,values:[row.requested_by, companyId, row.id]})).results,
  replay:command=>replayCommand(db,workActor(),command.key,command.operation,command.id,command.input),
  submit:async(command,facts)=>{const {key,operation,input}=command,{id,now,current,evidence,digest}=facts,a=workActor(),actor=a,result={id,version:1,state:'pending' as const};return executeReleaseCommand(db,actor,key,operation,id,input,result,{
    now,
    guards:[
      authorityGuard(db,key,actor,'organization.manage'),
      ...(await inputsGuard(db,actor,key,current.configurationRevision,current.setupVersion,input.scopeVersion)),
    ],
    writes:[{kind:'pl_release_acceptance_insert',values:[
      id,actor.companyId,input.scopeVersion,input.softwareVersion,current.configurationRevision,
      current.setupVersion,digest,evidence,actor.userId,input.reason,now,now,
    ]}],
    events:[await nativeReleaseEvents(db).submitted({key,companyId:actor.companyId,releaseId:id,version:1,userId:actor.userId,detail:JSON.stringify({reason:input.reason,evidenceSha256:digest}),now})],
  }) as Promise<typeof result>;},
  review:async(command,row,facts)=>{const {key,operation,id,input}=command,{inputs,scope,version,now}=facts,a=workActor(),actor=a,criterion={permission:facts.permission},result={id,version,criterionId:input.criterionId,state:input.state};return executeReleaseCommand(db,actor,key,operation,id,input,result,{
    now,
    guards:[
      authorityGuard(db,key,actor,criterion.permission),
      ...(await inputsGuard(db,actor,key,inputs.configurationRevision,inputs.setupVersion,scope)),
      nativePlatformLock(db,PL_LOCK_RELEASE_ROW,[actor.companyId,id]),
      assertion(db,key,'release-version',RELEASE_VERSION_GUARD_SQL,[actor.companyId,id,input.expectedVersion]),
      assertion(db,key,'release-latest',releaseAcceptanceExistsSql(`company_id=? AND id=? AND id=${latestReleaseIdSql('?','?')}`),[actor.companyId,id,actor.companyId,scope]),
      assertion(db,key,'release-independent','NOT iam_same_person(?,?,?)',[actor.userId,row.requested_by,actor.companyId]),
    ],
    writes:[
      {kind:'pl_release_gate_review_upsert',values:[
        actor.companyId,id,input.criterionId,input.state,actor.userId,actor.assignmentId,criterion.permission,input.reason,now,
      ]},
      {kind:'pl_release_version_step',values:[version,now,actor.companyId,id]},
    ],
    events:[await nativeReleaseEvents(db).reviewed({key,companyId:actor.companyId,releaseId:id,version,userId:actor.userId,detail:JSON.stringify(input),now})],
  }) as Promise<typeof result>;},
  revoke:async(command,facts)=>{const {key,operation,id,input}=command,{version,now}=facts,a=workActor(),actor=a,result={id,version,state:'pending' as const};return executeReleaseCommand(db,actor,key,operation,id,input,result,{
    now,
    guards:[
      authorityGuard(db,key,actor,'organization.manage'),
      nativePlatformLock(db,PL_LOCK_RELEASE_ROW,[actor.companyId,id]),
      assertion(db,key,'release-version',RELEASE_VERSION_GUARD_SQL,[actor.companyId,id,input.expectedVersion]),
    ],
    writes:[{kind:'pl_release_revoke',values:[now,version,now,actor.companyId,id]}],
    events:[await nativeReleaseEvents(db).revoked({key,companyId:actor.companyId,releaseId:id,version,userId:actor.userId,detail:JSON.stringify(input),now})],
  }) as Promise<typeof result>;},
  evidenceRow:id=>executeNativeFirst<{version:number;revoked_at:number|null}>(db,{sql:releaseAcceptanceRowSql('version,revoked_at','company_id=? AND id=?'),values:[companyId,id]}),
  prepareEvidence:async(command,version)=>{const {key,operation,id,input}=command,a=workActor(),actor=a,prepared=await prepareAttachmentBinding(db,actor,{
  attachmentSetIds:input.attachmentSetIds,
  bindingContract:{targetType:'company_release_acceptance',bindingType:'release_acceptance_evidence',contexts:[{purposeKey:'sanitized_release_evidence',componentKind:'action',componentRef:'company_release_acceptance:evidence'}]},
  targetId:id,expectedTargetVersion:input.expectedVersion,commandId:key,bindingId:`${id}:evidence:${version}`,
  });return {commit:async now=>(await executeReleaseCommand(db,actor,key,operation,id,input,{id,version,manifest:prepared.manifest},{
    now,
    guards:[
      authorityGuard(db,key,actor,'organization.manage'),
      assertion(db,key,'release-evidence-current',RELEASE_VERSION_GUARD_SQL,[actor.companyId,id,input.expectedVersion]),
      ...prepared.guards,
    ],
    writes:[{kind:'pl_release_version_step',values:[version,now,actor.companyId,id]}],
    events:prepared.steps,
  })) as Record<string,unknown> };},
  };}
function application(db:SqlDatabase,companyId:string,actor?:WorkContext){return createReleaseAcceptanceApplication({companyId,companyScope:Boolean(actor&&!actor.branchId&&!actor.departmentId&&actor.scope.kind==='holding'),samePerson:id=>Boolean(actor&&samePerson(actor,id)),authority:async permission=>Boolean(actor&&await companyAuthority(db,actor,permission)),softwareVersion:artifact.softwareVersion,clock:{now:()=>Date.now()},identifiers:{next:()=>crypto.randomUUID()},hash:value=>createHash('sha256').update(value).digest('hex'),repository:repository(db,companyId,actor),error:(status,code,message)=>new ApiError(status,code,message)});}
export function currentReleaseInputs(db:SqlDatabase,companyId:string,scope:ReleaseScopeVersion=productionScope.version){return application(db,companyId).currentReleaseInputs(scope);}
export function companyReleaseStatus(db:SqlDatabase,companyId:string,releaseId?:string,scope:ReleaseScopeVersion=productionScope.version){return application(db,companyId).companyReleaseStatus(releaseId,scope);}
export function releaseAcceptance(db:SqlDatabase,actor:WorkContext,releaseId?:string,scope:ReleaseScopeVersion=productionScope.version){return application(db,actor.companyId,actor).releaseAcceptance(releaseId,scope);}
export function submitReleaseAcceptance(db:SqlDatabase,actor:WorkContext,raw:unknown,key:string){return application(db,actor.companyId,actor).submitReleaseAcceptance(raw,key);}
export function reviewReleaseAcceptance(db:SqlDatabase,actor:WorkContext,id:string,raw:unknown,key:string){return application(db,actor.companyId,actor).reviewReleaseAcceptance(id,raw,key);}
export function revokeReleaseAcceptance(db:SqlDatabase,actor:WorkContext,id:string,raw:unknown,key:string){return application(db,actor.companyId,actor).revokeReleaseAcceptance(id,raw,key);}
export function bindReleaseEvidence(db:SqlDatabase,actor:WorkContext,id:string,raw:unknown,key:string){return application(db,actor.companyId,actor).bindReleaseEvidence(id,raw,key);}
