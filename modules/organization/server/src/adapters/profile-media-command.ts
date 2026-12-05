import 'server-only';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {sha256} from '@erpx/platform-runtime-server/public/crypto';
import {profileMediaFileOperations} from '@erpx/files-server/public/profile-media-storage';
import {replayCommand} from '@erpx/workflow-server/public/commands';
import {nativeOrganizationCommandCommit} from './native-organization-command';
import {BusinessRuleError} from '@erpx/platform-shared-server/index';
import {activeHoldingMember} from '@erpx/organization-server/adapters/member-profiles';
import {createProfileMediaCommandApplication} from '@erpx/organization-server/application/profile-media-command';
import { nativeOrgGuard, nativeOrgOne, nativeOrgStatement } from './native-organization-owner-write';
import type {ProfileMediaUpload, ProfileMediaRemoval, ProfileMediaResult} from '@erpx/organization-server/domain/profile-media-command';

function application(actor: WorkContext, readBody: (size: number) => Promise<ArrayBuffer>) {
  let write: SqlDatabase;
  const files = profileMediaFileOperations(actor);
  return createProfileMediaCommandApplication({actor, clock: {now: () => Date.now()}, identifiers: {next: () => crypto.randomUUID()},
    readyUpload: async () => { write = await activeHoldingMember(actor, actor.userId); await files.ready(); },
    readyRemoval: async () => { write = await activeHoldingMember(actor, actor.userId); },
    readyStoredRemoval: files.ready,
    readBody, digest: sha256, ...files,
    replayUpload: (key, input) => replayCommand<ProfileMediaResult>(write, actor, key, 'member.profile.media', actor.userId, input),
    replayRemoval: (key, input) => replayCommand<ProfileMediaResult>(write, actor, key, 'member.profile.media.remove', actor.userId, input),
    imageAtVersion: (kind, version) => nativeOrgOne<{key: string | null}>(write, actor.companyId, kind === 'avatar' ? 'profile_media_image_avatar' : 'profile_media_image_cover', [actor.userId, version]),
    commitUpload: async (commandId, input, objectKey, mediaType, nextVersion, now) => {
      const uploadKind = input.expectedVersion === 0
        ? (input.kind === 'avatar' ? 'profile_media_upload_avatar' : 'profile_media_upload_cover')
        : (input.kind === 'avatar' ? 'profile_media_update_avatar' : 'profile_media_update_cover');
      const statement = input.expectedVersion === 0
        ? await nativeOrgStatement(write, actor.companyId, uploadKind, [actor.userId, objectKey, mediaType, nextVersion, now], commandId, now)
        : await nativeOrgStatement(write, actor.companyId, uploadKind, [objectKey, mediaType, nextVersion, now, actor.userId, input.expectedVersion], commandId, now);
      return nativeOrganizationCommandCommit(write, actor, commandId, 'member.profile.media', input, actor.userId, nextVersion, {version: nextVersion}, [
        nativeOrgGuard(input.expectedVersion === 0 ? 'profile_media_version_absent' : 'profile_media_version', commandId, 'profile-version', input.expectedVersion === 0 ? [actor.userId] : [actor.userId, input.expectedVersion], write, actor.companyId),
        statement,
      ]);
    },
    commitRemoval: async (commandId, input, objectKey, nextVersion, now) => {
      const removalKind = input.kind === 'avatar' ? 'profile_media_remove_avatar' : 'profile_media_remove_cover';
      const statement = await nativeOrgStatement(write, actor.companyId, removalKind, [nextVersion, now, actor.userId, input.version], commandId, now);
      return nativeOrganizationCommandCommit(write, actor, commandId, 'member.profile.media.remove', input, actor.userId, nextVersion, {version: nextVersion}, [
        nativeOrgGuard(input.kind === 'avatar' ? 'profile_media_version_avatar' : 'profile_media_version_cover', commandId, 'profile-version', [actor.userId, input.version, objectKey], write, actor.companyId),
        statement,
      ]);
    },
  });
}
async function exposed<T>(action: () => Promise<T>) { try { return await action(); } catch (error) { if (error instanceof BusinessRuleError) throw new ApiError(error.status, error.code, error.message); throw error; } }
export const uploadMemberProfileMedia = (actor: WorkContext, input: ProfileMediaUpload, readBody: (size: number) => Promise<ArrayBuffer>) => exposed(() => application(actor, readBody).upload(input));
export const removeMemberProfileMedia = (actor: WorkContext, input: ProfileMediaRemoval) => exposed(() => application(actor, async () => {throw new Error('UPLOAD_BODY_NOT_AVAILABLE');}).remove(input));
