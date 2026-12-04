import 'server-only';
import type { CommandActor } from '@erpx/workflow-server/domain/commands';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';

type Settings = Readonly<{
  privateBaseUrl: string;
  timeoutMs: number;
  holdingId: string;
  holdingSlug: string;
  origin: string;
  companyId?: string;
}>;

/** Workflow-compatible receipt envelope carried by one native command. */
export type NativeWorkflowReceipt = Readonly<{
  operation: string;
  recordId: string;
  requestHash: string;
  result: unknown;
  authority: Record<string, unknown>;
  version?: number;
}>;

export type NativeWorkflowStatement = Readonly<{
  kind: string;
  values: readonly unknown[];
}>;

type Reply = Readonly<{
  data?: { ok?: unknown; result?: unknown; rows?: unknown };
  error?: { code?: string; message?: string };
}>;

const RESERVED_PORTS = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);
const identifier = (value: string): boolean => /^[a-z0-9_]{3,90}$/.test(value);

function unavailable(): ApiError {
  return new ApiError(503, 'NATIVE_WORKFLOW_COMMAND_UNAVAILABLE', 'The native Workflow service is unavailable.');
}

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_WORKFLOW_COMMAND_CONFIG;
  if (!raw) throw unavailable();
  try {
    return JSON.parse(raw) as Settings;
  } catch {
    throw new ApiError(503, 'NATIVE_WORKFLOW_COMMAND_CONFIG_INVALID', 'Workflow transport is misconfigured.');
  }
}

function receiptFields(receipt: NativeWorkflowReceipt): Record<string, unknown> {
  if (
    !/^[A-Za-z0-9_.-]{1,180}$/.test(receipt.operation) ||
    typeof receipt.recordId !== 'string' || receipt.recordId.length < 1 || receipt.recordId.length > 200 ||
    /\x00/.test(receipt.recordId) ||
    !/^[0-9a-f]{64}$/.test(receipt.requestHash) ||
    !receipt.authority || Array.isArray(receipt.authority) ||
    new TextEncoder().encode(JSON.stringify(receipt.result)).length > 64 * 1024 ||
    new TextEncoder().encode(JSON.stringify(receipt.authority)).length > 16 * 1024 ||
    (receipt.version !== undefined && !Number.isSafeInteger(receipt.version))
  ) throw unavailable();
  return {
    operation: receipt.operation,
    recordId: receipt.recordId,
    requestHash: receipt.requestHash,
    result: receipt.result,
    authority: receipt.authority,
    version: receipt.version ?? 1,
  };
}

/** Execute one fixed Workflow command family in Rust on one serializable unit.
 * The kind selects owner SQL; no SQL text or TypeScript fallback crosses the
 * wire. Business write, receipt, audit and outbox commit together. */
export async function nativeWorkflowCommand<Result>(
  actor: CommandActor,
  kind: string,
  values: readonly unknown[],
  key: string,
  now = Date.now(),
  receipt?: NativeWorkflowReceipt,
  statements: readonly NativeWorkflowStatement[] = [],
): Promise<Result> {
  const config = configuration();
  if (
    !/^[a-z0-9_-]{1,128}$/.test(config.holdingSlug) ||
    !identifier(config.holdingId) ||
    (config.companyId !== undefined && config.companyId !== actor.companyId) ||
    !identifier(kind) ||
    values.length < 1 || values.length > 64 ||
    !/^[a-zA-Z0-9:_.-]{8,180}$/.test(key) ||
    statements.length > 64
  ) throw unavailable();
  for (const item of statements) {
    if (!identifier(item.kind) || item.values.length < 1 || item.values.length > 64) throw unavailable();
  }
  const base = new URL(config.privateBaseUrl);
  if (
    base.protocol !== 'http:' ||
    !['127.0.0.1', '[::1]'].includes(base.hostname) ||
    !base.port || RESERVED_PORTS.has(Number(base.port)) ||
    config.privateBaseUrl !== base.origin
  ) throw unavailable();
  const headers = new Headers({
    host: new URL(config.origin).host,
    origin: config.origin,
    'content-type': 'application/json',
    'idempotency-key': key,
    'x-erpx-context-company': actor.companyId,
    'x-erpx-context-assignment': actor.assignmentId,
    'x-erpx-context-user': actor.userId,
    'x-erpx-context-revision': String(actor.authority?.revision ?? 0),
    'x-erpx-context-assignment-version': String(actor.authority?.assignmentVersion ?? 0),
  });
  if (actor.branchId) headers.set('x-erpx-workspace-branch', actor.branchId);
  if (actor.departmentId) headers.set('x-erpx-workspace-department', actor.departmentId);
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(config.holdingSlug)}/workflow/native-command`,
    config.privateBaseUrl,
  );
  const body = JSON.stringify({
    kind,
    values,
    now,
    ...(receipt ? { receipt: receiptFields(receipt) } : {}),
    ...(statements.length ? { statements: statements.map(item => ({ kind: item.kind, values: item.values })) } : {}),
  });
  let response: Response;
  try {
    response = await nativeRequest(url, {
      method: 'POST', headers: Object.fromEntries(headers.entries()), body,
    }, config.timeoutMs);
  } catch (error) {
    console.error('WF_CMD_FETCH', (error as Error).message);
    throw unavailable();
  }
  if (response.status !== 200 || response.headers.get('content-type')?.split(';')[0]?.trim() !== 'application/json') {
    console.error('WF_CMD_STATUS', response.status, kind, (await response.clone().text().catch(() => '')).slice(0,300));
    if (response.status >= 400 && response.status < 500) {
      const payload = await response.json().catch((): unknown => null);
      const error = payload && typeof payload === 'object' ? (payload as Reply).error : undefined;
      throw new ApiError(response.status, error?.code ?? 'NATIVE_WORKFLOW_FAILED', error?.message ?? 'The native Workflow command was rejected.');
    }
    throw unavailable();
  }
  const payload = await response.json().catch((): unknown => null) as Reply | null;
  if (!payload?.data || payload.data.ok !== true) throw new ApiError(503, 'NATIVE_WORKFLOW_RESPONSE_INVALID', 'The native Workflow acknowledgement was invalid.');
  return payload.data.result as Result;
}

/** Whether the native Workflow command transport is configured. */
export function nativeWorkflowCommandAvailable(): boolean {
  return process.env.ERPX_NATIVE_WORKFLOW_COMMAND_CONFIG !== undefined;
}
