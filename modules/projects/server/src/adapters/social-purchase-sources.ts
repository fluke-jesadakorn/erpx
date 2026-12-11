import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {workOperationsSettlementSources} from '@erpx/operations-server/public/work-package-obligation-sources';
import {nativeOperationsReadSql,OPERATIONS_RD_PROJECT_SOCIAL_PURCHASE_SOURCES,OPERATIONS_RD_PROJECT_SOCIAL_SOURCE_READ_POLICY} from '@erpx/operations-server/adapters/native-operations-read';
import {orderedImageAggregateHead} from './read-tail-r29';
import {nativeProjectLockStatement,PROJECTS_LOCK_PROJECT_MEMBERS_SHARE,PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE} from './native-projects-read';
/** r19 retained lock-bearing remainder: the five read fragments below
 * (members image, project/task purchase sources, source-viewer policy,
 * attachment source) are members-share sources, textually lock-free but
 * semantically lock-gated. Consumers must first take
 * projectSocialSourceReadLocks (or the attachment variant), which emit the
 * native staff_projects/staff_project_members table locks in SHARE MODE
 * (SHARE ROW EXCLUSIVE MODE for attachment audits). Do not move these
 * fragments into the lock-free read-head contract or relax either lock
 * mode without explicit instruction. */
/** Actual native source identity. An ordinary Task or missing Project never
 * becomes included Project work because a caller supplied its source label. */
export async function projectSocialPurchaseSources(){return (await nativeOperationsReadSql(OPERATIONS_RD_PROJECT_SOCIAL_PURCHASE_SOURCES)).sql;}
/** Fixed social source/viewer aliases preserve each original owner policy:
 * explicit Project membership, or the native Task participant categories. */
export async function projectSocialSourceReadPolicy(){return (await nativeOperationsReadSql(OPERATIONS_RD_PROJECT_SOCIAL_SOURCE_READ_POLICY)).sql;}
export function projectSocialSourceReadLocks(database:SqlDatabase){return nativeProjectLockStatement(PROJECTS_LOCK_PROJECT_MEMBERS_SHARE,[],database);}

/** Private evidence reads retain actual Project identity and membership while
 * the Operations owner consumes bytes and completes its access audit. */
export const projectTaskAttachmentReadSources=`SELECT task.id task_id,task.company_id,
 jsonb_build_object('project',to_jsonb(project),'members',(${orderedImageAggregateHead('member','user_id')} FROM staff_project_members member WHERE member.project_id=project.id)) image
 FROM (${workOperationsSettlementSources.tasks}) task JOIN staff_projects project ON project.id=task.project_id AND project.company_id=task.company_id`;

/** Private-file access audits can have deferred owner effects. */
export function projectSocialAttachmentSourceReadLocks(database:SqlDatabase){return nativeProjectLockStatement(PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE,[],database);}
