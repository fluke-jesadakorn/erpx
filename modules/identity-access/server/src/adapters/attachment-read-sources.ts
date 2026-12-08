import 'server-only';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import { executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_ATTACHMENT_MIGRATION_IMAGE, PC_ATTACHMENT_REVIEW_IMAGE, planIdentityControlRead } from './native-control-read-plan';

/** Native sanitized review/migration evidence, with the exact optional directory
 * connection. This private witness grants neither IAM nor directory authority. */
export function isIamAttachmentReadTarget(target:string){return target==='iam_review'||target==='iam_migration';}
export function iamAttachmentReadSourceLocks(database:SqlDatabase){return [database.prepare('LOCK TABLE iam_reviews,iam_migrations,iam_connections,iam_connection_previews,iam_mappings,iam_audit IN SHARE ROW EXCLUSIVE MODE')];}
export async function iamAttachmentReadSourceImage(database:SqlDatabase,actor:WorkContext,type:string,id:string){
 if(!isIamAttachmentReadTarget(type))return null;
 if(type==='iam_review')return executeNativeFirst<string>(database, await planIdentityControlRead(PC_ATTACHMENT_REVIEW_IMAGE,[id,actor.companyId]), 'image');
 return executeNativeFirst<string>(database, await planIdentityControlRead(PC_ATTACHMENT_MIGRATION_IMAGE,[id,actor.companyId]), 'image');
}
