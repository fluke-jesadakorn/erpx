import 'server-only';
import {holdingRoutingEnabled,holdingHosts} from '@erpx/platform-contracts/holding-hosts';
import { createCipheriv, createECDH, createHash, randomBytes } from 'node:crypto';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import type { SqlDatabase, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { sessionFromRequest } from '@erpx/identity-access-server/public/account-session';
import { holdingBindingBySlug, holdingResources } from '../../../../../platform/runtime/server/src/public/runtime';
import { requestPublicOrigin } from '@erpx/manage-erpx-server/public/public-origin';
import { configuredProductOrigin } from "@erpx/platform-runtime-ui/lib/product-hosts";
import { legacyConsoleRetired } from "@erpx/platform-runtime-ui/lib/console-retirement";
import { createCurrentPushSessionCleanup, createWebPushApplication, type WebPushRepository } from '@erpx/collaboration-server/application/web-push';
import { pushEndpointOwner, pushPreferences, pushSessionSubscriptionCount } from './native-lane-16/client';
import { nativeOwnerWriteSystem, nativeOwnerWriteSystemUnscoped } from '@erpx/collaboration-server/adapters/native-owner-write';
import { nativeSystemNotificationStatement } from './native-system-notification';
/** Owner-planned read: no SQL text from the caller, executed on its own unit. */
const ownerRead = (db: SqlDatabase, company: string, kind: string, values: unknown[]): Promise<SqlStatement> =>
    nativeSystemNotificationStatement(db, company,
        { userId: '', recordType: '', recordId: '', recordVersion: 0, message: '', kind, values_json: JSON.stringify(values) }, '', 0);
import { pushOriginAllowed, b64, validatePushSubscription as validateSubscription, type PushConfig, Subscription, Preference } from '@erpx/collaboration-server/domain/web-push';
async function exposed<T>(action: () => Promise<T>) {
    try {
        return await action();
    }
    catch (error) {
        if (error instanceof BusinessRuleError)
            throw new ApiError(error.status, error.code, error.message);
        throw error;
    }
}
function pushConfig(): PushConfig | null {
    const { ERPX_PUSH_VAPID_PUBLIC_KEY: publicKey, ERPX_PUSH_VAPID_PRIVATE_KEY: privateKey, ERPX_PUSH_VAPID_SUBJECT: subject, ERPX_PUSH_DATA_KEY: sealedKey } = process.env;
    if (!publicKey || !privateKey || !subject || !sealedKey)
        return null;
    const dataKey = Buffer.from(sealedKey, "base64url");
    if (!b64.test(publicKey) || Buffer.from(publicKey, "base64url").length !== 65 ||
        !b64.test(privateKey) || Buffer.from(privateKey, "base64url").length !== 32 ||
        !b64.test(sealedKey) || dataKey.length !== 32 ||
        !(subject.startsWith("mailto:") || subject.startsWith("https://")))
        return null;
    try {
        const pair = createECDH("prime256v1");
        pair.setPrivateKey(Buffer.from(privateKey, "base64url"));
        if (pair.getPublicKey(undefined, "uncompressed").toString("base64url") !== publicKey)
            return null;
    }
    catch {
        return null;
    }
    return { publicKey, privateKey, subject, dataKey };
}
export function allowedPushOrigin(origin: string) { return pushOriginAllowed(origin, [
    ...(holdingRoutingEnabled(process.env)?holdingHosts.map(host=>`https://${host.hostname}`):[]),
    ...(!legacyConsoleRetired() ? [process.env.ERPX_PUBLIC_ORIGIN] : []),
    process.env.ERPX_FRONT_PMS_ORIGIN, process.env.ERPX_FRONT_POS_ORIGIN,
    ...(["work", "pos", "pms"] as const).map(key => configuredProductOrigin(key)),
].filter((value): value is string => Boolean(value)), process.env.NODE_ENV === 'production'); }
function seal(config: PushConfig, value: Subscription) {
    const iv = randomBytes(12), cipher = createCipheriv("aes-256-gcm", config.dataKey, iv);
    const body = Buffer.concat([cipher.update(JSON.stringify(value), "utf8"), cipher.final()]);
    return Buffer.concat([iv, cipher.getAuthTag(), body]).toString("base64url");
}

const hashEndpoint = (endpoint: string) => createHash('sha256').update(endpoint).digest('hex');
export function validatePushSubscription(raw: unknown) {
    try {
        return validateSubscription(raw);
    }
    catch (error) {
        if (error instanceof BusinessRuleError)
            throw new ApiError(error.status, error.code, error.message);
        throw error;
    }
}
function application(db: SqlDatabase, contextCompanyId = 'owner-system', actor?: WorkContext) {
    // Every write is owned by the native axum service; no TS SQL literal remains.
    const write = (companyId: string, kind: string, values: unknown[], key: string, now = Date.now()) =>
        companyId === 'owner-system'
            ? nativeOwnerWriteSystemUnscoped(db, kind, values, key, now)
            : nativeOwnerWriteSystem(db, companyId, kind, values, key, now);
    const scoped = (kind: string, values: unknown[], key: string, now = Date.now()) =>
        write(contextCompanyId, kind, values, key, now);
    const repository: WebPushRepository = {
        async preferences(companyId: string, userId: string) {
            return pushPreferences(db, companyId, userId, actor) as Promise<Preference | null>;
        },
        async sessionSubscriptionCount(companyId: string, userId: string, value: unknown) {
            return pushSessionSubscriptionCount(db, companyId, userId, String(value), actor);
        },
        async endpointOwner(companyId: string, endpointHash: unknown) {
            return pushEndpointOwner(db, companyId, String(endpointHash), actor);
        },
        async removePreviousJobs(id: string) { return (await scoped('push_jobs_remove', [id], `push-jobs:${id}`)).run(); },
        async removePreviousSubscription(id: string) { return (await scoped('push_subscription_remove', [id], `push-sub:${id}`)).run(); },
        async disablePreviousOwner(now: number, companyId: string, user_id: string, companyId2: string, user_id2: string) {
            return (await write(companyId, 'push_disable_owner', [now, companyId, user_id, companyId2, user_id2], `push-disable:${companyId}:${user_id}`, now)).run();
        },
        async enablePreferences(companyId: string, userId: string, now: number) {
            return (await write(companyId, 'push_enable_preferences', [companyId, userId, now], `push-enable:${companyId}:${userId}`, now)).run();
        },
        async storeSubscription(id: unknown, companyId: string, userId: string, sid: unknown, origin: string, inboxPath: string, endpointHash: unknown, value: unknown, now: number, now2: number, now3: number, now4: number, value2: "") {
            return (await write(companyId, 'push_subscription_store', [id, companyId, userId, sid, origin, inboxPath, endpointHash, value, now, now2, now3, now4, value2], `push-subscription:${id}`, now)).run();
        },
        async savePreferences(companyId: string, userId: string, work: boolean, mention: boolean, system: boolean, calendar: boolean, notice: boolean, quietStartMinute: number | null, quietEndMinute: number | null, now: number) {
            return (await write(companyId, 'push_preferences_save', [companyId, userId, work, mention, system, calendar, notice, quietStartMinute, quietEndMinute, now], `push-preferences:${companyId}:${userId}`, now)).run();
        },
        async removeEndpoint(companyId: string, userId: string, sid: unknown, value: unknown) {
            return (await write(companyId, 'push_endpoint_remove', [companyId, userId, sid, value], `push-endpoint:${companyId}:${userId}:${String(value).slice(0,40)}`)).run();
        },
        async removeSessionDevices(companyId: string, userId: string, sid: unknown) {
            return (await write(companyId, 'push_session_remove', [companyId, userId, sid], `push-session:${companyId}:${userId}:${String(sid).slice(0,40)}`)).run();
        },
        async disableOwnerWithoutDevices(now: number, companyId: string, userId: string, companyId2: string, userId2: string) {
            return (await write(companyId, 'push_disable_owner', [now, companyId, userId, companyId2, userId2], `push-disable:${companyId}:${userId}`, now)).run();
        },
        async subscriptionTable() {
            return (await ownerRead(db, 'system', 'web_push_subscription_table', [])).first<{ name: string | null; }>();
        },
        async revokeSessionDevices(userId: string, sid: string) {
            return (await scoped('push_subscription_revoke', [userId, sid], `push-revoke:${userId}:${sid}`)).all<{ company_id: string; }>();
        },
        async disableRevokedSessionOwner(now: number, companyId: string, userId: string, companyId2: string, userId2: string) {
            return (await write(companyId, 'push_disable_owner', [now, companyId, userId, companyId2, userId2], `push-disable:${companyId}:${userId}`, now)).run();
        },
    };
    return createWebPushApplication({ repository, clock: { now: () => Date.now() }, identifiers: { next: () => crypto.randomUUID() }, configuration: pushConfig, allowedOrigin: allowedPushOrigin, validate: validateSubscription, hashEndpoint, seal });
}
export function pushSettings(db: SqlDatabase, actor: WorkContext) { return exposed(() => application(db, actor.companyId, actor).pushSettings(actor)); }
export function registerPush(db: SqlDatabase, actor: WorkContext, origin: string, inboxPath: string, raw: unknown) { return exposed(() => application(db, actor.companyId, actor).registerPush(actor, origin, inboxPath, raw)); }
export function savePushPreferences(db: SqlDatabase, actor: WorkContext, raw: unknown) { return exposed(() => application(db, actor.companyId, actor).savePushPreferences(actor, raw)); }
export function removePushDevice(db: SqlDatabase, actor: WorkContext, endpoint?: string) { return exposed(() => application(db, actor.companyId, actor).removePushDevice(actor, endpoint)); }
export function removePushSession(db: SqlDatabase, userId: string, sid: string) { return exposed(() => application(db, 'owner-system').removePushSession(userId, sid)); }
export function removeCurrentPushSession(request: Request, holdingSlug: string) {
    return exposed(() => createCurrentPushSessionCleanup({
        session: async () => {
            const session = await sessionFromRequest(request);
            return session ? { userId: session.user.id, sessionId: session.session.id } : null;
        },
        holdingId: async slug => (await holdingBindingBySlug(slug)).id,
        remove: async (holdingId, userId, sessionId) => removePushSession((await holdingResources(holdingId)).write, userId, sessionId),
    })({ holdingSlug, origin: request.headers.get('origin'), expectedOrigin: requestPublicOrigin(request) }));
}
export { quietDelayMs } from '@erpx/collaboration-server/domain/web-push';
