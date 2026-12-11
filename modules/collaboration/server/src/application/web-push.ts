import { BusinessRuleError, type Clock, type IdentifierSource } from '@erpx/platform-shared-server/index';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { defaultPreferences, preferenceInput, type PushConfig, Subscription, Preference } from '@erpx/collaboration-server/domain/web-push';
interface CurrentPushSessionCleanupPorts {
    session(): Promise<{ userId: string; sessionId: string } | null>;
    holdingId(slug: string): Promise<string>;
    remove(holdingId: string, userId: string, sessionId: string): Promise<{ removed: boolean }>;
}

/** Session-owned cleanup must remain available before a business workspace can be selected. */
export function createCurrentPushSessionCleanup(ports: CurrentPushSessionCleanupPorts) {
    return async (input: { holdingSlug: string; origin: string | null; expectedOrigin: string }) => {
        if (input.origin !== input.expectedOrigin)
            throw new BusinessRuleError(403, 'ORIGIN_FORBIDDEN', "Use this workspace's own origin.");
        const session = await ports.session();
        if (!session)
            throw new BusinessRuleError(401, 'UNAUTHENTICATED', 'Sign in to continue.');
        const holdingId = await ports.holdingId(input.holdingSlug);
        return ports.remove(holdingId, session.userId, session.sessionId);
    };
}

export interface WebPushRepository {
    preferences(companyId: string, userId: string): Promise<Preference | null>;
    sessionSubscriptionCount(companyId: string, userId: string, value: string): Promise<{
        n: number;
    } | null>;
    endpointOwner(companyId: string, endpointHash: string): Promise<{
        id: string;
        user_id: string;
        session_id: string;
    } | null>;
    removePreviousJobs(id: string): Promise<{
        meta: {
            changes: number;
        };
    }>;
    removePreviousSubscription(id: string): Promise<{
        meta: {
            changes: number;
        };
    }>;
    disablePreviousOwner(now: number, companyId: string, user_id: string, companyId2: string, user_id2: string): Promise<{
        meta: {
            changes: number;
        };
    }>;
    enablePreferences(companyId: string, userId: string, now: number): Promise<{
        meta: {
            changes: number;
        };
    }>;
    storeSubscription(id: string, companyId: string, userId: string, sid: string, origin: string, inboxPath: string, endpointHash: string, value: string, now: number, now2: number, now3: number, now4: number, value2: ""): Promise<{
        meta: {
            changes: number;
        };
    }>;
    savePreferences(companyId: string, userId: string, work: boolean, mention: boolean, system: boolean, calendar: boolean, notice: boolean, quietStartMinute: number | null, quietEndMinute: number | null, now: number): Promise<{
        meta: {
            changes: number;
        };
    }>;
    removeEndpoint(companyId: string, userId: string, sid: string, value: string): Promise<{
        meta: {
            changes: number;
        };
    }>;
    removeSessionDevices(companyId: string, userId: string, sid: string): Promise<{
        meta: {
            changes: number;
        };
    }>;
    disableOwnerWithoutDevices(now: number, companyId: string, userId: string, companyId2: string, userId2: string): Promise<{
        meta: {
            changes: number;
        };
    }>;
    subscriptionTable(): Promise<{
        name: string | null;
    } | null>;
    revokeSessionDevices(userId: string, sid: string): Promise<{
        results: {
            company_id: string;
        }[];
    }>;
    disableRevokedSessionOwner(now: number, companyId: string, userId: string, companyId2: string, userId2: string): Promise<{
        meta: {
            changes: number;
        };
    }>;
}
interface WebPushPorts {
    repository: WebPushRepository;
    clock: Clock;
    identifiers: IdentifierSource;
    configuration(): PushConfig | null;
    allowedOrigin(origin: string): boolean;
    validate(raw: unknown): Subscription;
    hashEndpoint(endpoint: string): string;
    seal(config: PushConfig, value: Subscription): string;
}
export function createWebPushApplication(ports: WebPushPorts) {
    const r = ports.repository;
    function sessionId(actor: WorkContext) {
        if (!actor.authority?.sessionId)
            throw new BusinessRuleError(403, 'PUSH_CONTEXT_REQUIRED', 'Choose a work role before enabling push.');
        return actor.authority.sessionId;
    }
    async function pushSettings(actor: WorkContext) {
        const config = ports.configuration();
        if (!config)
            return { available: false, publicKey: null, preferences: null, deviceCount: 0 };
        const preferences = await r.preferences(actor.companyId, actor.userId);
        const count = await r.sessionSubscriptionCount(actor.companyId, actor.userId, sessionId(actor));
        return { available: true, publicKey: config.publicKey, preferences: preferences ?? defaultPreferences,
            deviceCount: count?.n ?? 0 };
    }
    async function registerPush(actor: WorkContext, origin: string, inboxPath: string, raw: unknown) {
        const config = ports.configuration();
        if (!config)
            throw new BusinessRuleError(503, "PUSH_DISABLED", "Push is not configured. Inbox remains available.");
        if (!ports.allowedOrigin(origin))
            throw new BusinessRuleError(403, "PUSH_ORIGIN_FORBIDDEN", "Use this workspace's own origin.");
        const input = ports.validate(raw), now = ports.clock.now(), id = ports.identifiers.next();
        const endpointHash = ports.hashEndpoint(input.endpoint);
        const sid = sessionId(actor);
        // A browser's single endpoint cannot keep queued work for a previous owner.
        const previous = await r.endpointOwner(actor.companyId, endpointHash);
        if (previous && (previous.user_id !== actor.userId || previous.session_id !== sid)) {
            await r.removePreviousJobs(previous.id);
            await r.removePreviousSubscription(previous.id);
            if (previous.user_id !== actor.userId)
                await r.disablePreviousOwner(now, actor.companyId, previous.user_id, actor.companyId, previous.user_id);
        }
        await r.enablePreferences(actor.companyId, actor.userId, now);
        await r.storeSubscription(id, actor.companyId, actor.userId, sid, origin, inboxPath, endpointHash, ports.seal(config, input), now, now, now, now, "");
        return { enabled: true };
    }
    async function savePushPreferences(actor: WorkContext, raw: unknown) {
        const v = preferenceInput.parse(raw), now = ports.clock.now();
        await r.savePreferences(actor.companyId, actor.userId, v.work, v.mention, v.system, v.calendar, v.notice, v.quietStartMinute, v.quietEndMinute, now);
        return { saved: true };
    }
    async function removePushDevice(actor: WorkContext, endpoint?: string) {
        if (!ports.configuration())
            return { removed: true };
        const sid = sessionId(actor);
        if (endpoint)
            await r.removeEndpoint(actor.companyId, actor.userId, sid, ports.hashEndpoint(endpoint));
        else
            await r.removeSessionDevices(actor.companyId, actor.userId, sid);
        await r.disableOwnerWithoutDevices(ports.clock.now(), actor.companyId, actor.userId, actor.companyId, actor.userId);
        return { removed: true };
    }
    async function removePushSession(userId: string, sid: string) {
        const table = await r.subscriptionTable();
        if (!table?.name)
            return { removed: true };
        const removed = (await r.revokeSessionDevices(userId, sid)).results;
        for (const companyId of new Set(removed.map(row => row.company_id)))
            await r.disableRevokedSessionOwner(ports.clock.now(), companyId, userId, companyId, userId);
        return { removed: true };
    }
    return { pushSettings, registerPush, savePushPreferences, removePushDevice, removePushSession };
}
