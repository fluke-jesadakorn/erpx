import 'server-only';
import {runtimeEnv} from '../../../../../platform/runtime/server/src/public/runtime';
import {transactionDatabase,type PostgresDatabase} from '@erpx/platform-runtime-server/public/runtime/postgres';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {assertAccountPreferenceSession} from '@erpx/identity-access-server/adapters/account-preference-session';
import {verifiedUserEmailSql} from './iam-probe-sql';

type Actor={userId:string;sessionId:string;email:string;audience:string|null};
const phases=new WeakMap<SqlDatabase,string>();
export function assertPrivateSessionPreferenceUnit(database:SqlDatabase,userId:string){if(phases.get(database)!==userId)throw new ApiError(503,'SESSION_PREFERENCE_COMPOSITION_REQUIRED','Personal preferences require their current owned session transaction.');}

/** Portal identity requires the currently verified recipient email. Holding
 * document validation is an earlier independent read, never a distributed
 * commit; a Front or Account picker reads its preference through the mounted
 * native `account/session-preferences` command instead of this unit. */
async function currentSessionPreferences<Result>(actor:Actor,run:(database:SqlDatabase)=>Promise<Result>,assertRequestContext:()=>void){
  const owner=(await runtimeEnv()).CONTROL_DB as PostgresDatabase;
  if(!owner.pool)throw new ApiError(503,'SESSION_PREFERENCE_TRANSACTION_REQUIRED','Personal preferences require their native session transaction.');
  const client=await owner.pool.connect(),context=JSON.stringify({actor,email:actor.email});let database:SqlDatabase|undefined;
  try{
    await client.query('BEGIN ISOLATION LEVEL READ COMMITTED');await client.query("SET LOCAL lock_timeout='5s'");
    await client.query('LOCK TABLE session IN EXCLUSIVE MODE');
    await client.query('LOCK TABLE sso_session_bindings IN SHARE MODE');
    await client.query('LOCK TABLE quick_access_preferences,quick_access_preference_receipts IN SHARE ROW EXCLUSIVE MODE');
    const transaction=transactionDatabase(client);database=transaction;
    const current=async()=>{assertRequestContext();if(JSON.stringify({actor,email:actor.email})!==context)throw new ApiError(401,'SESSION_REVOKED','The current personal account changed.');await assertAccountPreferenceSession(transaction,actor);const user=await transaction.prepare(verifiedUserEmailSql).bind(actor.userId).first<{email:string;verified:number}>();if(!user||!Number(user.verified)||user.email.toLowerCase()!==actor.email.toLowerCase())throw new ApiError(401,'SESSION_REVOKED','Sign in again to edit your personal shortcuts.');};
    await current();phases.set(transaction,actor.userId);const result=await run(transaction);
    await client.query('SET CONSTRAINTS ALL IMMEDIATE');await current();await client.query('COMMIT');return result;
  }catch(error){await client.query('ROLLBACK').catch(()=>{});if(['55P03','40P01'].includes((error as {code?:string}).code??''))throw new ApiError(409,'SESSION_AUTHORITY_BUSY','Your sign-in is changing. Reload and try again.');throw error;}
  finally{if(database)phases.delete(database);client.release();}
}
/** Portal identity still requires the currently verified recipient email. */
export function withCurrentPrivateSessionPreferences<Result>(actor:Actor,run:(database:SqlDatabase)=>Promise<Result>,assertRequestContext:()=>void){return currentSessionPreferences(actor,run,assertRequestContext);}