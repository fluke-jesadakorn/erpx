import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import type {StoredSubscription} from '@erpx/collaboration-server/public/web-push';import { executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { planIdentityControlRead } from './native-control-read-plan';export async function currentPushSession(control:SqlDatabase,db:SqlDatabase,
  s:Pick<StoredSubscription,"session_id"|"user_id"|"company_id">,now:number) {
  const session=await executeNativeFirst(control, await planIdentityControlRead('pc_push_session_exists', [s.session_id, s.user_id, new Date(now).toISOString()]));
  if(!session)return false;
  return Boolean(await executeNativeFirst(db, await planIdentityControlRead('pc_push_session_guard', [s.session_id, s.company_id, s.user_id, now, now, now])));
}
