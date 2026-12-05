import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {COLLABORATION_LOCK_WORK_SOCIAL_SETTLEMENT,nativeCollaborationLock} from './native-collaboration-lock';
import {settlementSourceRows} from './read-tail-sql';
/** Actual native social provenance, shared by Work task and social observers.
 * PMS/system records are explicitly separate from ordinary Work posts. */
export const workSocialSettlementSources={origins:settlementSourceRows('social_task_origins'),posts:settlementSourceRows('social_posts'),postSources:settlementSourceRows('social_post_sources')} as const;
export async function lockWorkSocialSettlementSources(database:SqlDatabase){return (await nativeCollaborationLock(database,'system',COLLABORATION_LOCK_WORK_SOCIAL_SETTLEMENT)).run();}
