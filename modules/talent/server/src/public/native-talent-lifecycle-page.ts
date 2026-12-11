import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import { talentPurchaseControls } from '@erpx/talent-server/public/purchases';
import { z } from 'zod';

type NativeTalentConfiguration = Readonly<{
  privateBaseUrl: string;
  timeoutMs: number;
}>;

const reserved = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

const privacyReply = z.object({
  data: z.object({
    id: z.string().min(1),
    status: z.enum(['active', 'withdrawn', 'erased']),
    version: z.number().int().positive(),
    privacyHold: z.boolean(),
  }),
  context: z.object({
    holdingId: z.string(), companyId: z.string(), userId: z.string(),
    assignmentId: z.string(), assignmentVersion: z.number(), revision: z.number(),
  }),
});

function configuration(): NativeTalentConfiguration {
  const raw = process.env.ERPX_NATIVE_TALENT_CONFIG;
  if (raw === undefined)
    throw new ApiError(503, 'NATIVE_TALENT_UNAVAILABLE', 'The native Talent service is unavailable.');
  let value: NativeTalentConfiguration;
  try {
    value = JSON.parse(raw) as NativeTalentConfiguration;
  } catch {
    throw new ApiError(503, 'NATIVE_TALENT_CONFIGURATION_INVALID', 'Talent transport is misconfigured.');
  }
  let base: URL;
  try {
    base = new URL(value.privateBaseUrl);
  } catch {
    throw new ApiError(503, 'NATIVE_TALENT_CONFIGURATION_INVALID', 'Talent transport is misconfigured.');
  }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' ||
    !['127.0.0.1', '[::1]'].includes(base.hostname) ||
    !base.port ||
    reserved.has(port) ||
    (port >= 3200 && port <= 3299) ||
    base.username ||
    base.password ||
    value.privateBaseUrl !== base.origin ||
    !Number.isInteger(value.timeoutMs) ||
    value.timeoutMs < 250 ||
    value.timeoutMs > 30_000
  )
    throw new ApiError(503, 'NATIVE_TALENT_CONFIGURATION_INVALID', 'Talent transport is misconfigured.');
  return value;
}

export function nativeTalentLifecycleAvailable(): boolean {
  return process.env.ERPX_NATIVE_TALENT_CONFIG !== undefined;
}

export async function nativeCandidatePrivacyCommand(
  request: Request,
  actor: WorkContext,
  id: string,
  input: Readonly<{ action: 'hold' | 'release' | 'withdraw' | 'erase'; expectedVersion: number; reason: string }>,
  key: string,
) {
  const config = configuration();
  const authority = actor.authority;
  if (!authority)
    throw new ApiError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before retrying.');
  const host = request.headers.get('host');
  if (!host)
    throw new ApiError(503, 'NATIVE_TALENT_UNAVAILABLE', 'The native Talent service is unavailable.');
  const headers: Record<string, string> = {
    host,
    accept: 'application/json',
    'content-type': 'application/json',
    'idempotency-key': key,
    'x-erpx-context-company': actor.companyId,
    'x-erpx-context-assignment': actor.assignmentId,
    'x-erpx-context-revision': String(authority.revision),
    'x-erpx-context-assignment-version': String(authority.assignmentVersion),
  };
  const cookie = request.headers.get('cookie');
  const origin = request.headers.get('origin');
  if (cookie) headers.cookie = cookie;
  if (origin) headers.origin = origin;
  if (actor.scope.kind !== 'holding' && actor.scope.branchSlug)
    headers['x-erpx-workspace-branch'] = actor.scope.branchSlug;
  if (actor.scope.kind === 'department') headers['x-erpx-workspace-department'] = actor.scope.departmentSlug;
  let response: Response;
  try {
    response = await nativeRequest(
      new URL(`/api/v1/holdings/${encodeURIComponent(actor.holdingSlug)}/talent/candidates/${encodeURIComponent(id)}/privacy`, config.privateBaseUrl),
      { method: 'POST', headers, body: JSON.stringify(input) },
      config.timeoutMs,
    );
  } catch {
    throw new ApiError(503, 'NATIVE_TALENT_UNAVAILABLE', 'The native Talent service is unavailable.');
  }
  const body = await response.json().catch(() => null);
  if (response.status === 409 && body?.error?.code === 'TALENT_CANDIDATE_IDEMPOTENCY_CONFLICT')
    throw new ApiError(409, 'IDEMPOTENCY_CONFLICT', 'This command key belongs to a different request.');
  if (!response.ok)
    throw new ApiError(
      response.status,
      body?.error?.code ?? 'NATIVE_TALENT_FAILED',
      body?.error?.message ?? 'The Talent request failed.',
    );
  const result = privacyReply.safeParse(body);
  if (!result.success || result.data.data.id !== id ||
      result.data.context.holdingId !== actor.holdingId || result.data.context.companyId !== actor.companyId ||
      result.data.context.userId !== actor.userId || result.data.context.assignmentId !== actor.assignmentId ||
      result.data.context.assignmentVersion !== authority.assignmentVersion || result.data.context.revision !== authority.revision)
    throw new ApiError(503, 'NATIVE_TALENT_FAILED', 'The Talent request failed.');
  return result.data.data;
}

function nativeRoute(input: Record<string, unknown>): { path: string; id: string | null } | null {
  const entity = input.entity;
  const id = typeof input.id === 'string' && input.id.length > 0 ? input.id : null;
  if (entity === 'candidate') return { path: '/talent/candidates', id };
  if (entity === 'candidate-privacy') return { path: '', id };
  if (entity === 'application') return { path: '/talent/applications', id };
  if (entity === 'proposal') return { path: '/talent/proposals', id };
  if (entity === 'offer') return { path: '/talent/offers', id };
  return null;
}

const settleActions = new Set([
  'withdraw',
  'decline',
  'reject',
  'reject-proposal',
  'close',
  'cancel',
  'reassign',
  'accept-offer',
]);
const capabilityByEntity: Record<string, string | undefined> = {
  candidate: 'recruit.candidates',
  application: 'recruit.applications',
  proposal: 'recruit.applications',
  offer: 'recruit.offers',
};

async function purchasePreflight(
  actor: WorkContext,
  input: Record<string, unknown>,
): Promise<void> {
  const entity = typeof input.entity === 'string' ? input.entity : undefined;
  const capability = entity ? capabilityByEntity[entity] : undefined;
  if (!capability) return;
  const purchases = await talentPurchaseControls(actor);
  if (!purchases) return;
  const action = typeof input.action === 'string' ? input.action : undefined;
  const allowed =
    action && settleActions.has(action)
      ? purchases[capability]?.settleExisting
      : purchases[capability]?.newWork;
  if (!allowed)
    throw new ApiError(
      403,
      'TALENT_PURCHASE_REQUIRED',
      'Your current Company package does not include this Recruitment command.',
    );
}

export async function nativeTalentLifecycleCommand(
  request: Request,
  actor: WorkContext,
  holdingSlug: string,
  input: Record<string, unknown>,
  key: string,
): Promise<unknown | undefined> {
  const route = nativeRoute(input);
  if (!route) return undefined;
  if (holdingSlug !== actor.holdingSlug)
    throw new ApiError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before retrying.');
  const config = configuration();
  const authority = actor.authority;
  if (!authority)
    throw new ApiError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before retrying.');
  const host = request.headers.get('host');
  if (!host)
    throw new ApiError(503, 'NATIVE_TALENT_UNAVAILABLE', 'The native Talent service is unavailable.');
  await purchasePreflight(actor, input);
  const entity = input.entity;
  let path: string;
  if (entity === 'candidate-privacy') {
    const id = route.id;
    if (!id) return undefined;
    path = `/talent/candidates/${encodeURIComponent(id)}/privacy`;
  } else {
    path = route.id
      ? `${route.path}/${encodeURIComponent(route.id)}`
      : route.path;
  }
  const { entity: _entity, id: _id, ...body } = input;
  void _entity;
  void _id;
  // The native router selects a target by exact Host/Holding, which fetch
  // cannot override; context headers derive from the selected actor (never
  // forwarded request headers), mirroring the privacy command above.
  const headers: Record<string, string> = {
    host,
    accept: 'application/json',
    'content-type': 'application/json',
    'idempotency-key': key,
    'x-erpx-context-company': actor.companyId,
    'x-erpx-context-assignment': actor.assignmentId,
    'x-erpx-context-revision': String(authority.revision),
    'x-erpx-context-assignment-version': String(authority.assignmentVersion),
  };
  const cookie = request.headers.get('cookie');
  const origin = request.headers.get('origin');
  if (cookie) headers.cookie = cookie;
  if (origin) headers.origin = origin;
  if (actor.scope.kind !== 'holding' && actor.scope.branchSlug)
    headers['x-erpx-workspace-branch'] = actor.scope.branchSlug;
  if (actor.scope.kind === 'department') headers['x-erpx-workspace-department'] = actor.scope.departmentSlug;
  let response: Response;
  try {
    response = await nativeRequest(
      new URL(`/api/v1/holdings/${encodeURIComponent(holdingSlug)}${path}`, config.privateBaseUrl),
      { method: 'POST', headers, body: JSON.stringify(body) },
      config.timeoutMs,
    );
  } catch {
    throw new ApiError(503, 'NATIVE_TALENT_UNAVAILABLE', 'The native Talent service is unavailable.');
  }
  const payload = (await response.json().catch(() => null)) as
    | {
        data?: unknown;
        context?: {
          holdingId?: string; companyId?: string; userId?: string;
          assignmentId?: string; assignmentVersion?: number; revision?: number;
        };
        error?: { code?: string; message?: string };
      }
    | null;
  if (!response.ok)
    throw new ApiError(
      response.status,
      payload?.error?.code ?? 'NATIVE_TALENT_FAILED',
      payload?.error?.message ?? 'The Talent request failed.',
    );
  const data = payload?.data, replyContext = payload?.context;
  if (
    !data || typeof data !== 'object' || Array.isArray(data) ||
    typeof (data as { id?: unknown }).id !== 'string' || !(data as { id: string }).id ||
    replyContext?.holdingId !== actor.holdingId || replyContext.companyId !== actor.companyId ||
    replyContext.userId !== actor.userId || replyContext.assignmentId !== actor.assignmentId ||
    replyContext.assignmentVersion !== authority.assignmentVersion || replyContext.revision !== authority.revision
  )
    throw new ApiError(503, 'NATIVE_TALENT_FAILED', 'The Talent request failed.');
  return data;
}
