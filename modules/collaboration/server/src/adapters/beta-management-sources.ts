import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {socialAiMonthlyUsageCount} from './read-tail-sql';
import {nativeOwnerReadFirst} from './native-owner-read';
export function betaManagementCollaborationSources(db:SqlDatabase){return {
 aiUsageSource:socialAiMonthlyUsageCount('input_tokens,output_tokens'),
 draftFileOwner:'EXISTS(SELECT 1 FROM social_post_drafts p WHERE p.id=a.owner_id AND p.company_id=?)',
 async taskOrigin(id:string){return nativeOwnerReadFirst<{task_id:string}>(db,'system','social_task_origin_task_by_post',[id]);},
};}
