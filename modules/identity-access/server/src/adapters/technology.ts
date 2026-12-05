import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import { PC_ACTIVE_IAM_ROLE_REVISION, PC_BEGIN_REPEATABLE_READ_ONLY, PC_BEGIN_SERIALIZABLE, PC_COMMIT, PC_ROLLBACK, PC_TECHNOLOGY_ADVISORY_LOCK, PC_TECHNOLOGY_CONNECTION_INVENTORY, PC_TECHNOLOGY_DIRECTORY_CHILDREN, PC_TECHNOLOGY_DIRECTORY_MEMBERS, PC_TECHNOLOGY_MEMBERSHIP_SOURCES, PC_TECHNOLOGY_OPERATOR_AUTHORITY, PC_TECHNOLOGY_PARENT_EXPIRY, PC_UM_GROUP_TECHNOLOGY, planIdentityControlRead } from './native-control-read-plan';
import { executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import type { QueryResult } from 'pg';
import 'server-only';import {createHash,randomUUID} from 'node:crypto';import type {PoolClient} from 'pg';import type {TechnologyStore} from '@erpx/identity-access-server/public/technology-contracts';import type {DirectoryMembershipFact,ProvisionConnection,ProvisionChild} from '@erpx/identity-access-server/public/technology-contracts';
import type {PostgresDatabase} from '@erpx/platform-runtime-server/public/runtime/postgres';import {ApiError} from '@erpx/platform-runtime-server/public/http';import {iamDb} from '@erpx/identity-access-server/public/iam-db';import {assertCompanyScope} from '@erpx/identity-access-server/public/iam-context';import {requirePermission} from '@erpx/identity-access-server/public/iam-permissions';import {iamCommand} from '@erpx/identity-access-server/public/iam-transactions';import {requireFreshMfa} from '@erpx/identity-access-server/public/iam-mfa';import { grantInput, proposeIamReview } from '@erpx/identity-access-server/public/iam-service';
import {validateIamGrant,insertIamGrant} from '@erpx/identity-access-server/public/iam-grants';import {prepareDirectoryPreview} from '@erpx/identity-access-server/public/directory-operations';import {technologyProvisioningFacts} from '@erpx/people-payroll-server/public/technology-provisioning-facts';import {technologyVerifiedPersonUsersProjection,technologyRestorationAssignmentProjection} from '@erpx/people-payroll-server/public/technology-provisioning-projection';import {technologyProvisioningEffects} from '@erpx/workflow-server/public/technology-provisioning-effects';import {createTechnologyService} from '@erpx/identity-access-server/application/technology';const clients=new WeakMap<TechnologyStore,PoolClient>();function nativeStore(c:PoolClient):TechnologyStore{const store:TechnologyStore={...technologyProvisioningFacts(c),...technologyProvisioningEffects(c),parentExpiry:async(facts)=>{const{actor}=facts;const plan=await planIdentityControlRead(PC_TECHNOLOGY_PARENT_EXPIRY,[actor.assignmentId]);return (await executeNativeQuery<QueryResult<{valid_until:number}>>(c, plan)).rows[0];},
membershipSources:async(facts)=>{const{actor}=facts;const plan=await planIdentityControlRead(PC_TECHNOLOGY_MEMBERSHIP_SOURCES,[actor.companyId]);return (await executeNativeQuery<QueryResult<DirectoryMembershipFact>>(c, plan)).rows;},
groupAvailable:async(facts)=>{const{actor,groupId,e}=facts;const plan=await planIdentityControlRead(PC_UM_GROUP_TECHNOLOGY,[actor.companyId,groupId,e.person_id]);return (await executeNativeQuery<QueryResult<Record<string,unknown>>>(c, plan)).rowCount;},
verifiedUsers:async(facts)=>{const{actor,e,definition}=facts;return (await c.query<{user_id:string}>(
        `SELECT DISTINCT u.user_id FROM (${technologyVerifiedPersonUsersProjection()} UNION SELECT user_id FROM iam_members WHERE company_id=$1 AND person_id=$2) u LEFT JOIN iam_members m ON m.company_id=$1 AND m.user_id=u.user_id WHERE u.user_id IS NOT NULL AND COALESCE(m.status,'active')='active' AND (CASE WHEN $3='local' THEN COALESCE(m.login_policy,'local')!='directory' ELSE m.login_policy='directory' AND m.connection_id=$4 END) ORDER BY u.user_id`,
        [
          actor.companyId,
          e.person_id,
          definition.account,
          definition.connectionId,
        ],
      )).rows;},
roleRevision:async(facts)=>{const{grant,actor}=facts;const plan=await planIdentityControlRead(PC_ACTIVE_IAM_ROLE_REVISION,[grant.roleId,actor.companyId,grant.expectedRoleRevision]);return (await executeNativeQuery<QueryResult<Record<string,unknown>>>(c, plan)).rowCount;},
connectionInventory:async(facts)=>{const{connectionId,actor}=facts;const plan=await planIdentityControlRead(PC_TECHNOLOGY_CONNECTION_INVENTORY,[connectionId,actor.companyId]);return (await executeNativeQuery<QueryResult<ProvisionConnection>>(c, plan)).rows[0];},
directoryMembers:async(facts)=>{const{connectionId,actor,e}=facts;const plan=await planIdentityControlRead(PC_TECHNOLOGY_DIRECTORY_MEMBERS,[connectionId,actor.companyId,e.person_id]);return (await executeNativeQuery<QueryResult<{external_id:string}>>(c, plan)).rows;},
createDirectoryOperation:async(facts)=>{const{operationId,actor,d,now,id}=facts;return void await nativeIdentityWrite("w_55040a146062", [
            operationId,
            actor.companyId,
            d.change.connectionId,
            d.change.expectedVersion,
            d.stateVersion,
            JSON.stringify(d.change),
            JSON.stringify(d.evidence),
            actor.userId,
            actor.assignmentId,
            now,
            actor.sessionId,
            id,
          ]);},
sharedDirectoryLease:async()=>{const plan=await planIdentityControlRead(PC_TECHNOLOGY_ADVISORY_LOCK,[]);return (await executeNativeQuery<QueryResult<{available:boolean}>>(c, plan)).rows[0];},
directoryChildren:async(facts)=>{const{op}=facts;const plan=await planIdentityControlRead(PC_TECHNOLOGY_DIRECTORY_CHILDREN,[op.id]);return (await executeNativeQuery<QueryResult<ProvisionChild>>(c, plan)).rows;},
operatorAuthority:async(facts)=>{const{op,observedNow}=facts;const plan=await planIdentityControlRead(PC_TECHNOLOGY_OPERATOR_AUTHORITY,[op.assignment_id,op.created_by,op.company_id,observedNow]);return (await executeNativeQuery<QueryResult<Record<string,unknown>>>(c, plan)).rowCount;},
revokeOldGrants:async(facts)=>{const{op,plan,observedNow}=facts;return void await nativeIdentityWrite("w_tech_revoke_old_grants", [op.company_id, plan.personId, observedNow, op.id]);},
retireDirectorySources:async(facts)=>{const{plan}=facts;return void await nativeIdentityWrite("w_e38263fec07c", [plan.oldIds]);},
trackExternalMembership:async(facts)=>{const{plan,groupId,memberId,now}=facts;return void await nativeIdentityWrite("w_eb1c107068b8", [plan.definition.connectionId, groupId, memberId, now]);},
trackApplicationMembership:async(facts)=>{const{plan,groupId,memberId,applicationId,now}=facts;return void await nativeIdentityWrite("w_13b4ed2f8cc9", [
                plan.definition.connectionId,
                groupId,
                memberId,
                applicationId,
                now,
              ]);},
appendAppliedAudit:async(facts)=>{const{generatedId,op,steps,observedNow}=facts;return void await nativeIdentityWrite("w_ab81d9e8f333", [
          generatedId,
          op.company_id,
          op.created_by,
          op.assignment_id,
          op.id,
          JSON.stringify({ steps }),
          observedNow,
        ]);}};clients.set(store,c);return store;}function client(store:TechnologyStore){const c=clients.get(store);if(!c)throw Error('Technology transaction context is missing.');return c;}
function bind(raw:PostgresDatabase|null){const database=()=>{if(!raw)throw Error('Technology database context is missing.');return iamDb(raw);};return createTechnologyService({error:(s,c,m)=>new ApiError(s,c,m),now:Date.now,id:randomUUID,errorCode:error=>error instanceof ApiError?error.code:undefined,hash:v=>createHash('sha256').update(JSON.stringify(v)).digest('hex'),assertCompanyScope,authorize:requirePermission,fresh:requireFreshMfa,parseGrant:input=>grantInput.parse(input),directoryPreview:(store,actor,input)=>prepareDirectoryPreview(client(store),actor,input),validateGrant:(store,actor,input,parent)=>validateIamGrant(client(store),actor,input,parent),insertGrant:(store,actor,input,parent,source,sourceId)=>insertIamGrant(client(store),actor,input,parent,source,sourceId),proposeReview:(store,actor,operation,payload,reason)=>proposeIamReview(client(store),actor,operation,payload,reason),read:async run=>{const c=await database().pool.connect();try{return await run(nativeStore(c));}finally{c.release();}},preview:async run=>{const c=await database().pool.connect();let rollback:Awaited<ReturnType<typeof planIdentityControlRead>>|undefined;try{const [begin,rb]=await Promise.all([planIdentityControlRead(PC_BEGIN_REPEATABLE_READ_ONLY,[]),planIdentityControlRead(PC_ROLLBACK,[])]);rollback=rb;await executeNativeQuery<QueryResult<Record<string,unknown>>>(c,begin);return await run(nativeStore(c));}finally{if(rollback)await executeNativeQuery<QueryResult<Record<string,unknown>>>(c,rollback);c.release();}},command:(actor,key,operation,payload,permission,run)=>iamCommand(database(),actor,key,operation,payload,permission,c=>run(nativeStore(c))),due:async()=>{const c=await database().pool.connect();try{return await nativeStore(c).dueOperations({});}finally{c.release();}},worker:async()=>{const c=await database().pool.connect();let plans;try{plans=await Promise.all([planIdentityControlRead(PC_BEGIN_SERIALIZABLE,[]),planIdentityControlRead(PC_COMMIT,[]),planIdentityControlRead(PC_ROLLBACK,[])]);}catch(error){c.release();throw error;}const [begin,commit,rollback]=plans;return {store:nativeStore(c),begin:async()=>{await executeNativeQuery<QueryResult<Record<string,unknown>>>(c,begin);},commit:async()=>{await executeNativeQuery<QueryResult<Record<string,unknown>>>(c,commit);},rollback:async()=>{await executeNativeQuery<QueryResult<Record<string,unknown>>>(c,rollback);},release:()=>c.release()};}});}
export function technologyData(raw:PostgresDatabase,...args:Parameters<ReturnType<typeof bind>['technologyData']>){return bind(raw).technologyData(...args);}export function previewProvisioning(raw:PostgresDatabase,...args:Parameters<ReturnType<typeof bind>['previewProvisioning']>){return bind(raw).previewProvisioning(...args);}export function applyProvisioning(raw:PostgresDatabase,...args:Parameters<ReturnType<typeof bind>['applyProvisioning']>){return bind(raw).applyProvisioning(...args);}export function applyProvisioningReview(c:PoolClient,...args:Parameters<ReturnType<typeof bind>['applyProvisioningReview']> extends [TechnologyStore,...infer A]?A:never){return bind(null).applyProvisioningReview(nativeStore(c),...args);}export function drainProvisioning(raw:PostgresDatabase){return bind(raw).drainProvisioning();}export function retryProvisioning(raw:PostgresDatabase,...args:Parameters<ReturnType<typeof bind>['retryProvisioning']>){return bind(raw).retryProvisioning(...args);}