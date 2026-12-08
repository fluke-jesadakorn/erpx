import 'server-only';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import { executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { planIdentityStatement, PC_ATTACHMENT_READ_LOCKS } from './native-control-read-plan';
import { PC_ATTACHMENT_MIGRATION_IMAGE, PC_ATTACHMENT_REVIEW_IMAGE, planIdentityControlRead } from './native-control-read-plan';

/** Native sanitized review/migration evidence, with the exact optional directory
 * connection. This private witness grants neither IAM nor directory authority. */
export function isIamAttachmentReadTarget(target:string){return target==='iam_review'||target==='iam_migration';}
export function iamAttachmentReadSourceLocks(database:SqlDatabase){return [planIdentityStatement(database, PC_ATTACHMENT_READ_LOCKS, [])];}
export async function iamAttachmentReadSourceImage(database:SqlDatabase,actor:WorkContext,type:string,id:string){
 if(!isIamAttachmentReadTarget(type))return null;
 if(type==='iam_review')return executeNativeFirst<string>(database, await planIdentityControlRead(PC_ATTACHMENT_REVIEW_IMAGE,[id,actor.companyId]), 'image');
 return executeNativeFirst<string>(database, await planIdentityControlRead(PC_ATTACHMENT_MIGRATION_IMAGE,[id,actor.companyId]), 'image');
}
