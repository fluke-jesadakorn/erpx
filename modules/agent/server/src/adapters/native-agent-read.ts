import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeAll, executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeOwnerWriteEndpoint, type OwnerWriteConfig } from './native-owner-write';

/**
 * Strict owner transport for the mounted native Agent `agent/read-plan` route.
 *
 * The axum owner resolves a closed read or guard kind against its frozen
 * registry and returns one exact static statement. This bridge emits no SQL,
 * accepts none from a caller, and runs the returned statement on the caller's
 * already-open unit so the read observes uncommitted effects in the caller's
 * serializable transaction. Missing configuration or any configured failure
 * fails closed with no TypeScript fallback.
 */
export const AGENT_RD_POLICY_CANDIDATES = 'ag_rd_policy_candidates';
export const AGENT_RD_ACTIVE_PRIVATE_SESSION = 'ag_rd_active_private_session';
export const AGENT_GUARD_PRIVATE_SESSION = 'ag_guard_private_session';
export const AGENT_GUARD_DEFAULT_POLICY = 'ag_guard_default_policy';
export const AGENT_GUARD_APPROVED_POLICY = 'ag_guard_approved_policy';
export const AGENT_RD_LATEST_PRIVATE_SESSION = 'ag_rd_latest_private_session';
export const AGENT_RD_AI_CONNECTION = 'ag_rd_ai_connection';
export const AGENT_RD_AI_CONNECTION_REVISION = 'ag_rd_ai_connection_revision';
export const AGENT_RD_AI_COMPANY_SETTINGS = 'ag_rd_ai_company_settings';
export const AGENT_RD_HOME_AI_NAME = 'ag_rd_home_ai_name';
export const AGENT_RD_HOME_NAME_HISTORY_EXISTS = 'ag_rd_home_name_history_exists';
export const AGENT_RD_AI_CONNECTIONS = 'ag_rd_ai_connections';
export const AGENT_RD_AI_PROVIDER_USAGE = 'ag_rd_ai_provider_usage';
export const AGENT_RD_AI_GATEWAY_POLICY = 'ag_rd_ai_gateway_policy';
export const AGENT_RD_COMMERCIAL_AI_USAGE = 'ag_rd_commercial_ai_usage';
export const AGENT_RD_COMMERCIAL_EARLIEST_AI_USAGE = 'ag_rd_commercial_earliest_ai_usage';
export const AGENT_GUARD_AI_SNAPSHOT_SETTINGS = 'ag_guard_ai_snapshot_settings';
export const AGENT_GUARD_AI_SNAPSHOT_DEPLOYMENT = 'ag_guard_ai_snapshot_deployment';
export const AGENT_GUARD_AI_SNAPSHOT_BYOK = 'ag_guard_ai_snapshot_byok';
export const AGENT_RD_WORKSPACE_CONVERSATION_TURNS = 'ag_rd_workspace_conversation_turns';
export const AGENT_RD_WORKSPACE_TURN = 'ag_rd_workspace_turn';
export const AGENT_RD_WORKSPACE_TURN_STATE = 'ag_rd_workspace_turn_state';
export const AGENT_GUARD_ASSISTANT_RATE = 'ag_guard_assistant_rate';
export const AGENT_RD_GUIDED_INTAKE_PREVIOUS = 'ag_rd_guided_intake_previous';
export const AGENT_RD_EXECUTIVE_APPROVED_VERSION_ROWS = 'ag_rd_executive_approved_version_rows';
export const AGENT_RD_EXECUTIVE_INVOCATION_ROWS = 'ag_rd_executive_invocation_rows';
export const AGENT_RD_EXECUTIVE_APPROVED_VERSION = 'ag_rd_executive_approved_version';
export const AGENT_RD_EXECUTIVE_INVOCATION = 'ag_rd_executive_invocation';
export const AGENT_RD_PROVIDER_SOURCE_WITNESS = 'ag_rd_provider_source_witness';
export const AGENT_RD_RECORDS_AI_QUOTA = 'ag_rd_records_ai_quota';
export const AGENT_RD_COLLABORATION_AGENT_QUOTA = 'ag_rd_collaboration_agent_quota';
export const AGENT_GUARD_RECORDS_AI_QUOTA = 'ag_guard_records_ai_quota';
export const AGENT_GUARD_COLLABORATION_AGENT_QUOTA = 'ag_guard_collaboration_agent_quota';
export const AGENT_GUARD_COLLABORATION_AI_QUOTA = 'ag_guard_collaboration_ai_quota';
export const AGENT_GUARD_EXECUTIVE_GENERATION_QUOTA = 'ag_guard_executive_generation_quota';
export const AGENT_GUARD_GUIDED_INTAKE_QUOTA = 'ag_guard_guided_intake_quota';
export const AGENT_GUARD_WORKSPACE_ASSISTANT_QUOTA = 'ag_guard_workspace_assistant_quota';
export const AGENT_GUARD_WORKSPACE_TRANSLATION_QUOTA = 'ag_guard_workspace_translation_quota';
export const AGENT_RD_EXEC_METRIC_APPROVED_VERSIONS = 'ag_rd_exec_metric_approved_versions';
export const AGENT_RD_EXEC_METRIC_INVOCATION_STATUS = 'ag_rd_exec_metric_invocation_status';
export const AGENT_RD_EXEC_METRIC_INVOCATION_MONTH = 'ag_rd_exec_metric_invocation_month';
export const AGENT_RD_GATEWAY_RESERVATION_FACTS = 'ag_rd_gateway_reservation_facts';

export type NativeAgentPlan = Readonly<{ sql: string; values: readonly unknown[] }>;

const unavailable = (): never => {
  throw new ApiError(503, 'AGENT_NATIVE_READ_UNAVAILABLE', 'The native Agent read service is unavailable.');
};
const invalidResponse = (): never => {
  throw new ApiError(503, 'AGENT_NATIVE_READ_RESPONSE_INVALID', 'The native Agent read returned an invalid plan.');
};
const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);

/** Plan one allow-listed owner statement. Only the kind and caller values cross
 * the wire; no caller SQL is accepted. */
export async function nativeAgentReadPlan(
  kind: string,
  values: readonly unknown[] = [],
): Promise<NativeAgentPlan> {
  let config: OwnerWriteConfig;
  try {
    config = nativeOwnerWriteEndpoint();
  } catch {
    return unavailable();
  }
  const key = 'agent-read-' + createHash('sha256')
    .update(kind).update('\u0000').update(JSON.stringify(values))
    .digest('hex').slice(0, 32);
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(config.holdingSlug)}/agent/read-plan`,
    config.privateBaseUrl,
  );
  let response: Response;
  try {
    response = await fetch(url, {
      method: 'POST',
      headers: {
        host: new URL(config.origin).host,
        origin: config.origin,
        'content-type': 'application/json',
        accept: 'application/json',
        'cache-control': 'no-cache',
        'idempotency-key': key,
      },
      body: JSON.stringify({ kind, values }),
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch {
    return unavailable();
  }
  if (response.status !== 200) {
    const payload = await response.json().catch((): unknown => null);
    void response.body?.cancel().catch(() => undefined);
    const error = record(payload) && record(payload.error) ? payload.error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(
        response.status,
        typeof error?.code === 'string' ? error.code : 'AGENT_NATIVE_READ_FAILED',
        typeof error?.message === 'string' ? error.message : 'The native Agent read was rejected.',
      );
    }
    return unavailable();
  }
  const payload = await response.json().catch((): unknown => null);
  const data = record(payload) && record(payload.data) ? payload.data : undefined;
  const statements = data?.statements;
  if (!data || data.kind !== kind || !Array.isArray(statements) || statements.length !== 1)
    return invalidResponse();
  const statement = statements[0];
  if (
    !record(statement) ||
    typeof statement.sql !== 'string' ||
    statement.sql.length === 0 ||
    statement.sql.length > 16 * 1024 ||
    !Array.isArray(statement.values) ||
    statement.values.length !== values.length
  )
    return invalidResponse();
  return { sql: statement.sql, values: statement.values };
}

/** Execute one owner-planned `all` read on the caller's open unit. */
export async function nativeAgentReadAll<T = Record<string, unknown>>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await nativeAgentReadPlan(kind, values);
  return executeNativeAll<T>(db, planned);
}

/** Execute one owner-planned `first` read on the caller's open unit. */
export async function nativeAgentReadFirst<T = Record<string, unknown>>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  column?: string,
): Promise<T | null> {
  const planned = await nativeAgentReadPlan(kind, values);
  return executeNativeFirst<T>(db, planned, column);
}

type GuardContext = Readonly<{
  holdingId?: string;
  companyId?: string;
  db?: SqlDatabase;
  key?: string;
  now?: number;
}>;

/**
 * One owner-planned caller-unit guard. Planning and the unchanged Workflow
 * assertion run at execution time on the caller's own unit, so no guard SQL is
 * composed in TypeScript and caller locks stay in place. Caller-unit flushes
 * supply `{holdingId, companyId, db, key, now}` through withContext
 * (spread-merged); forward it merged with the creation defaults so the
 * assertion executes on that unit. Without a caller context the creation
 * defaults are forwarded unchanged, as before — this descriptor's prior
 * fallback was forced forwarding (direct `run()` callers stay on the creation
 * unit), unlike the identity/operations untouched fallback.
 */
export function nativeAgentGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId: string,
): SqlStatement {
  const bound = [...values];
  let context: GuardContext | undefined;
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await nativeAgentReadPlan(kind, bound);
    const effect = assertionPlan(context?.db ?? db, context?.key ?? key, step, planned);
    return effect
      .withContext({
        ...context,
        db: context?.db ?? db,
        companyId: context?.companyId ?? companyId,
        key: context?.key ?? key,
        now: context?.now ?? Date.now(),
      })
      .run();
  };
  const descriptor = {
    __nativeWrite: true as const,
    withContext(next: GuardContext) {
      context = { ...context, ...next };
      return descriptor;
    },
    bind(...extra: unknown[]) {
      bound.push(...extra);
      return descriptor;
    },
    async run() {
      return execute();
    },
    async first<T = Record<string, unknown>>(): Promise<T | null> {
      await execute();
      return null;
    },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await execute()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> {
      return [] as T[];
    },
  };
  return descriptor as unknown as SqlStatement;
}
