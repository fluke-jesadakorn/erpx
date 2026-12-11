import 'server-only';
import {workOperationsSettlementSources} from '@erpx/operations-server/public/work-package-obligation-sources';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {workSocialNativePostPredicate} from '@erpx/collaboration-server/adapters/work-social-source';
import {socialTaskOriginGuard} from './read-tail-sql';
import {nativeInboxSqlFragment} from './native-inbox-statements';
import {nativeCollaborationLock,COLLABORATION_LOCK_WORK_TASK_SOCIAL_SOURCES,COLLABORATION_LOCK_WORK_TASK_SOCIAL_AUDIENCE} from './native-collaboration-lock';
import {nativeOwnerReadFirst} from './native-owner-read';
export function workTaskSocialSourceLocks(database:SqlDatabase){return nativeCollaborationLock(database,'system',COLLABORATION_LOCK_WORK_TASK_SOCIAL_SOURCES);}
/** Original team audience membership is a source of private conversation
 * authority. Its lease must precede a consumer's first Holding snapshot. */
export function workTaskSocialAudienceSourceLocks(database:SqlDatabase){return nativeCollaborationLock(database,'system',COLLABORATION_LOCK_WORK_TASK_SOCIAL_AUDIENCE);}
/** A linked-module label never licenses freeform social content. Native
 * non-system posts require Work Social unless actual PMS/Project source FKs
 * prove their included owner. Unknown lineage stays conservative. Resolve
 * native Company + persisted task
 * origin, and return only a private source witness to its command owner. */
export async function workTaskSocialPurchaseSource(database:SqlDatabase,companyId:string,taskId:string,requestedPostId?:string){
 const row=await nativeOwnerReadFirst<{work_social:boolean;posts_image:string;origin_image:string}>(database,companyId,'work_task_social_purchase_source',[taskId,requestedPostId??null,requestedPostId??null,companyId]);
 return {workSocial:row?.work_social??false,postsImage:row?.posts_image??'',originImage:row?.origin_image??''};
}

/** Fixed native task alias for the owner list statement, before LIMIT. */
async function workTaskSocialPurchasePredicate(){return socialTaskOriginGuard('EXISTS(','origin',' JOIN social_posts post ON post.id=origin.post_id AND post.company_id=t.company_id WHERE origin.task_id=t.id AND '+(await workSocialNativePostPredicate('post'))+')');}

/** Closed existing-task source facts for private evidence consumers. Origins
 * without a live same-Company post remain in the witness rather than silently
 * disappearing. This is never a client authority snapshot. */
export async function workTaskSocialFileSourceRows(){const originExists=await nativeInboxSqlFragment('system','social_task_origin_post_exists'),revisionsAgg=await nativeInboxSqlFragment('system','work_task_social_file_revisions_agg');return `SELECT t.id,t.company_id,${await workTaskSocialPurchasePredicate()} work_social,
 jsonb_build_object('origins',(SELECT jsonb_agg(to_jsonb(origin) ORDER BY origin.post_id) FROM social_task_origins origin WHERE origin.task_id=t.id),
 'posts',(SELECT jsonb_agg(to_jsonb(post) ORDER BY post.id) FROM social_posts post WHERE post.company_id=t.company_id AND ${originExists}),
 'comments',(SELECT jsonb_agg(to_jsonb(comment) ORDER BY comment.id) FROM social_comments comment JOIN social_posts post ON post.id=comment.post_id WHERE post.company_id=t.company_id AND ${originExists}),
 'sources',(SELECT jsonb_agg(to_jsonb(source) ORDER BY source.post_id,source.ordinal) FROM social_post_sources source JOIN social_posts post ON post.id=source.post_id WHERE post.company_id=t.company_id AND ${originExists}),
 'revisions',${revisionsAgg}) image
 FROM (${workOperationsSettlementSources.tasks}) t`;}
