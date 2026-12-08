import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import type {StoredSubscription} from '@erpx/collaboration-server/public/web-push';import {sessionExistsSql} from './iam-probe-sql';import { executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_PUSH_SESSION_GUARD, planIdentityControlRead } from './native-control-read-plan';export async function currentPushSession(control:SqlDatabase,db:SqlDatabase,
  s:Pick<StoredSubscription,"session_id"|"user_id"|"company_id">,now:number) {
  const session=await control.prepare(sessionExistsSql(' AND "expiresAt">?'))
    .bind(s.session_id,s.user_id,new Date(now).toISOString()).first();
  if(!session)return false;
  return Boolean(await executeNativeFirst(db, await planIdentityControlRead(PC_PUSH_SESSION_GUARD, [s.session_id, s.company_id, s.user_id, now, now, now])));
}
