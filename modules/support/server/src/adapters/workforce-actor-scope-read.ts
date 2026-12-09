import 'server-only';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {identityAccessWorkforceActorScope} from '@erpx/identity-access-server/public/record-source-authority';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';

/** Shared byte-identical workforce-actor-scope current read for private attachment/ticket reads. */
export async function workforceActorScopeCurrent(database:SqlDatabase,actor:WorkContext):Promise<boolean>{
 return !!await (await identityAccessWorkforceActorScope(database,actor)).first();
}
