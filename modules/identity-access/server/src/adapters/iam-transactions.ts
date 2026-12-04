import 'server-only';
import { assignmentActiveQuerySql, memberForShareSql, revokedSessionProbeSql } from "./iam-probe-sql";
import { iamRoleAllowsAliasSql } from "./read-tail-family-r35";
import { executeNativeQuery } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_ROLE_POLICY_LOCK, PC_TRANSACTION_DIRECTORY_IDENTITY, PC_TRANSACTION_RECEIPT, planIdentityControlRead } from "./native-control-read-plan";
import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import {createHash} from 'node:crypto';
import type {PoolClient,QueryResult} from 'pg';
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {requireFreshMfa} from "@erpx/identity-access-server/public/iam-mfa";
import {iamDb} from "@erpx/identity-access-server/public/iam-db";
import type {IamActor} from "@erpx/identity-access-server/domain/iam-actor";
import type {IamCommandDirectoryIdentity,IamCommandReceipt} from "@erpx/identity-access-server/domain/command-policy";
import {createIamCommand} from "@erpx/identity-access-server/application/iam-command";
/** Owner extensions are registered only on this command's original client.
 * They run after the complete IAM decision, receipt and audit, before commit. */
const ownerChecks = new WeakMap<PoolClient, (() => Promise<void>)[]>();
export function assertIamOwnerTransaction(client: PoolClient) {
 if (!ownerChecks.has(client)) throw new ApiError(503, "IAM_OWNER_COMPOSITION_REQUIRED", "This operation requires its complete owned IAM transaction.");
}
export function deferIamOwnerCheck(client: PoolClient, check: () => Promise<void>) {
 assertIamOwnerTransaction(client); ownerChecks.get(client)!.push(check);
}
export type IamOwnerPreparation = (client: PoolClient) => Promise<(() => Promise<void>) | undefined>;
export async function iamCommand<T>(db:PostgresDatabase,actor:IamActor,key:string,operation:string,payload:unknown,permission:string,action:(client:PoolClient)=>Promise<T>,prepareOwner?:IamOwnerPreparation):Promise<T>{db=iamDb(db);return createIamCommand<T>({error:(status,code,message)=>new ApiError(status,code,message),now:Date.now,digest:value=>createHash('sha256').update(value).digest('hex'),transaction:async(actor,run)=>{const client=await db.pool.connect();try{await client.query('BEGIN ISOLATION LEVEL SERIALIZABLE');ownerChecks.set(client,[]);const capture=await prepareOwner?.(client);const table=actor.platform?'platform_assignments':'assignments',recoveryQuery=`SELECT 1 FROM iam_members m JOIN ${table} a ON a.user_id=m.user_id ${actor.platform ? "" : "AND a.company_id=m.company_id"} WHERE m.company_id=$1 AND m.status='active' AND m.login_policy='emergency' AND a.role=$2 AND iam_assignment_active(a.id,$3) LIMIT 1`;const result=await run({assignment:async actor=>(
      await client.query(
        `SELECT * FROM ${table} WHERE id=$1 AND user_id=$2 ${actor.platform ? "" : "AND company_id=$3"} FOR SHARE`,
        actor.platform
          ? [actor.assignmentId, actor.userId]
          : [actor.assignmentId, actor.userId, actor.companyId],
      )
    ).rows[0],active:async(assignmentId,now)=>Boolean((await client.query(assignmentActiveQuerySql, [
          assignmentId,
          now,
        ])).rows[0].ok),allowed:async(role,companyId,permission)=>Boolean((await client.query(iamRoleAllowsAliasSql('ok'), [
          role,
          companyId,
          permission,
        ])).rows[0].ok),rolePolicy:async(role,companyId)=>{const plan=await planIdentityControlRead(PC_ROLE_POLICY_LOCK,[role,companyId]);return (await executeNativeQuery<QueryResult<any>>(client, plan)).rows[0];},member:async actor=>(
      await client.query(
        memberForShareSql,
        [actor.companyId, actor.userId],
      )
    ).rows[0],directoryIdentity:async(actor,member)=>{const plan=await planIdentityControlRead(PC_TRANSACTION_DIRECTORY_IDENTITY,[member.identity_id,actor.userId,actor.companyId]);return (await executeNativeQuery<QueryResult<IamCommandDirectoryIdentity>>(client, plan)).rows[0];},revoked:async actor=>Boolean((await client.query(
          revokedSessionProbeSql('$1','$2','$3'),
          [actor.sessionId, actor.companyId, actor.userId],
        )).rowCount),workContext:async actor=>(
        await client.query(
          "SELECT * FROM active_work_contexts WHERE session_id=$1 AND company_id=$2 FOR UPDATE",
          [actor.sessionId, actor.companyId],
        )
      ).rows[0],receipt:async key=>{const plan=await planIdentityControlRead(PC_TRANSACTION_RECEIPT,[key]);return (await executeNativeQuery<QueryResult<IamCommandReceipt>>(client, plan)).rows[0];},recovery:async(actor,now)=>Boolean((
      await client.query(recoveryQuery, [
        actor.companyId,
        actor.platform ? "platform_admin" : "holding_owner",
        now,
      ])
    ).rowCount),perform:async()=>{const result=await action(client);await capture?.();return result;},freshMfa:requireFreshMfa,recordReceipt:async(request,result,now)=>{const{actor,key,digest}=request;await nativeIdentityWrite("w_e60a5a1fc21d", [
      key,
      actor.companyId,
      actor.userId,
      digest,
      JSON.stringify(result),
      now,
    ]);},recordAudit:async(request,result,now)=>{const{actor,key,operation,payload}=request;await nativeIdentityWrite("w_4db5f896c556", [
        crypto.randomUUID(),
        actor.companyId,
        actor.userId,
        actor.assignmentId,
        operation,
        key,
        JSON.stringify({
          input: payload,
          result,
          role: actor.role,
          scope: actor.scopeKind,
          roleRevision: actor.iam?.roleRevision,
        }),
        now(),
      ]);}});for(const check of ownerChecks.get(client)!)await check();await client.query('COMMIT');return result;}catch(error){await client.query('ROLLBACK');if(['40001','40P01','23505'].includes((error as{code?:string}).code??''))throw new ApiError(409,'IAM_CONFLICT','Access changed. Refresh and review before retrying.');throw error;}finally{ownerChecks.delete(client);client.release();}}})(actor,key,operation,payload,permission);}
