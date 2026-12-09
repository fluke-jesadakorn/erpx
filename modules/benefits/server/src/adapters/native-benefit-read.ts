import 'server-only';
import { Agent, request as httpRequest } from 'node:http';
import lockContract from './benefits-lock-plans.json' with { type: 'json' };
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import { executeNativeAll, executeNativeFirst, executeNativeRun, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/** Native owner read plans for Benefits attachments and desks. The mounted
 * `benefits/command-plan` route resolves the allow-listed kind; this bridge
 * emits no SQL, accepts no SQL from a caller and executes the returned
 * statement on the caller's already-open unit. Fixed caller-unit locks use the
 * same closed contract as the Rust `native_benefit_lock_sql` registry. */
export const NATIVE_BENEFITS_OWNER_READ_CONFIG = 'ERPX_NATIVE_BENEFITS_OWNER_READ_CONFIG';
export const RD_ATTACHMENT_BENEFIT_DEPENDENTS = 'benefits_rd_attachment_benefit_dependents';
export const RD_ATTACHMENT_BENEFIT_ELECTIONS = 'benefits_rd_attachment_benefit_elections';
export const RD_ATTACHMENT_PLAN_SOURCE = 'benefits_rd_attachment_plan_source';
export const RD_ATTACHMENT_DEPENDENT_SOURCE = 'benefits_rd_attachment_dependent_source';
export const RD_ATTACHMENT_ELECTION_SOURCE = 'benefits_rd_attachment_election_source';
export const RD_ATTACHMENT_PLAN_IMAGE = 'benefits_rd_attachment_plan_image';
export const RD_ATTACHMENT_DEPENDENT_IMAGE = 'benefits_rd_attachment_dependent_image';
export const RD_ATTACHMENT_ELECTION_IMAGE = 'benefits_rd_attachment_election_image';
export const RD_NATIVE_SOURCE_PROBE = 'benefits_rd_native_source_probe';
export const RD_PACKAGE_OBLIGATION_FACTS = 'benefits_rd_package_obligation_facts';
export const GUARD_PAYROLL_INPUT_COUNT = 'benefits_guard_payroll_input_count';
export const GUARD_PAYROLL_INPUT_ROW = 'benefits_guard_payroll_input_row';
export const GUARD_ATTACHMENT_PLAN_VERSION = 'benefits_guard_attachment_plan_version';
export const GUARD_ATTACHMENT_DEPENDENT_VERSION = 'benefits_guard_attachment_dependent_version';
export const GUARD_ATTACHMENT_ELECTION_VERSION = 'benefits_guard_attachment_election_version';
export const RD_ATTACHMENT_POLICY_PLAN_READ_SELF = 'benefits_rd_attachment_policy_plan_read_self';
export const RD_ATTACHMENT_POLICY_PLAN_READ_MANAGER = 'benefits_rd_attachment_policy_plan_read_manager';
export const RD_ATTACHMENT_POLICY_PLAN_MANAGE_SELF = 'benefits_rd_attachment_policy_plan_manage_self';
export const RD_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER = 'benefits_rd_attachment_policy_plan_manage_manager';
export const RD_ATTACHMENT_POLICY_DEPENDENT_READ_SELF = 'benefits_rd_attachment_policy_dependent_read_self';
export const RD_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER = 'benefits_rd_attachment_policy_dependent_read_manager';
export const RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF = 'benefits_rd_attachment_policy_dependent_manage_self';
export const RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER = 'benefits_rd_attachment_policy_dependent_manage_manager';
export const RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF = 'benefits_rd_attachment_policy_election_read_document_self';
export const RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER = 'benefits_rd_attachment_policy_election_read_document_manager';
export const RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF = 'benefits_rd_attachment_policy_election_read_other_self';
export const RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER = 'benefits_rd_attachment_policy_election_read_other_manager';
export const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF = 'benefits_rd_attachment_policy_election_manage_document_self';
export const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER = 'benefits_rd_attachment_policy_election_manage_document_manager';
export const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF = 'benefits_rd_attachment_policy_election_manage_other_self';
export const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER = 'benefits_rd_attachment_policy_election_manage_other_manager';

/** One owner-planned policy re-check per target, permission and self state.
 * `self` lacks the manager permission; `manager` carries role/company binds. */
export const BENEFIT_ATTACHMENT_POLICY_KINDS = {
  plan_read: { self: RD_ATTACHMENT_POLICY_PLAN_READ_SELF, manager: RD_ATTACHMENT_POLICY_PLAN_READ_MANAGER },
  plan_manage: { self: RD_ATTACHMENT_POLICY_PLAN_MANAGE_SELF, manager: RD_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER },
  dependent_read: { self: RD_ATTACHMENT_POLICY_DEPENDENT_READ_SELF, manager: RD_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER },
  dependent_manage: { self: RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF, manager: RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER },
  election_read_document: { self: RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF, manager: RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER },
  election_read_other: { self: RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF, manager: RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER },
  election_manage_document: { self: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF, manager: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER },
  election_manage_other: { self: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF, manager: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER },
} as const;
export type BenefitAttachmentPolicyVariant = keyof typeof BENEFIT_ATTACHMENT_POLICY_KINDS;

/** Closed caller-unit lock kinds shared with the owner registry in
 * `native_benefit_lock_sql.rs`. The exact `LOCK TABLE` text lives only in the
 * native contract; this bridge accepts no caller SQL and keeps every lock on
 * the caller's already-open unit so transaction scope and lock order are
 * unchanged. */
export const LK_PACKAGE_OBLIGATIONS_SHARE = 'benefits_lk_package_obligations_share';
export const LK_PEOPLE_PACKAGE_OBLIGATIONS_SHARE = 'benefits_lk_people_package_obligations_share';
export const LK_SOURCE_READ_SHARE_ROW_EXCLUSIVE = 'benefits_lk_source_read_share_row_exclusive';
const LOCKS: Readonly<Record<string, string>> = lockContract;

/** Prepare one allow-listed fixed lock for the caller's batch or open unit. */
export function nativeBenefitLock(
  database: SqlDatabase,
  kind: string,
  values: readonly unknown[] = [],
): SqlStatement {
  if (!Object.hasOwn(LOCKS, kind)) throw new Error('BENEFIT_LOCK_PLAN_INVALID');
  const sql = LOCKS[kind]!;
  if ((sql.match(/\?/g) ?? []).length !== values.length) throw new Error('BENEFIT_LOCK_PLAN_INVALID');
  return nativeStatement(database, { sql, values });
}

const RESERVED_PORTS = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

export type BenefitOwnerReadConfig = Readonly<{
  base: string;
  host: string;
  holdingSlug: string;
  origin: string;
  timeoutMs: number;
}>;

type Transport = (
  url: URL,
  headers: Record<string, string>,
  body: string,
  timeoutMs: number,
) => Promise<{ status: number; value: unknown }>;

const unavailable = (code: string, message: string): never => {
  throw new ApiError(503, code, message);
};
const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown, max: number): value is string =>
  typeof value === 'string' && new TextEncoder().encode(value).length <= max;

export function benefitOwnerReadConfiguration(raw: string | undefined): BenefitOwnerReadConfig {
  if (!raw)
    return unavailable('BENEFIT_OWNER_READ_UNAVAILABLE', 'The native Benefits read service is not configured.');
  let value: Record<string, unknown>;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!record(parsed)) throw new Error('not an object');
    value = parsed;
  } catch {
    return unavailable('BENEFIT_OWNER_READ_CONFIG_INVALID', 'The native Benefits read transport is misconfigured.');
  }
  if (
    !text(value.privateBaseUrl, 512) ||
    !text(value.host, 512) ||
    !text(value.holdingSlug, 128) ||
    !/^[a-z0-9_-]{1,128}$/.test(value.holdingSlug) ||
    !text(value.origin, 512) ||
    typeof value.timeoutMs !== 'number' ||
    !Number.isSafeInteger(value.timeoutMs) ||
    value.timeoutMs < 250 ||
    value.timeoutMs > 30_000
  )
    return unavailable('BENEFIT_OWNER_READ_CONFIG_INVALID', 'The native Benefits read transport is misconfigured.');
  let base: URL;
  let origin: URL;
  try {
    base = new URL(value.privateBaseUrl);
    origin = new URL(value.origin);
  } catch {
    return unavailable('BENEFIT_OWNER_READ_CONFIG_INVALID', 'The native Benefits read transport is misconfigured.');
  }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' ||
    !['127.0.0.1', '[::1]'].includes(base.hostname) ||
    !base.port ||
    RESERVED_PORTS.has(port) ||
    (port >= 3200 && port <= 3299) ||
    base.username ||
    base.password ||
    base.origin !== value.privateBaseUrl ||
    origin.protocol !== 'https:' ||
    origin.origin !== value.origin ||
    origin.host !== value.host ||
    origin.username ||
    origin.password
  )
    return unavailable('BENEFIT_OWNER_READ_CONFIG_INVALID', 'The native Benefits read transport is misconfigured.');
  return {
    base: base.origin,
    host: origin.host,
    holdingSlug: value.holdingSlug,
    origin: origin.origin,
    timeoutMs: value.timeoutMs,
  };
}

function httpPost(
  url: URL,
  headers: Record<string, string>,
  body: string,
  timeoutMs: number,
): Promise<{ status: number; value: unknown }> {
  return new Promise((resolve, reject) => {
    const agent = new Agent({ keepAlive: false, maxSockets: 1, maxTotalSockets: 1, proxyEnv: {} as import('node:http').ProxyEnv });
    const outgoing = httpRequest(
      url,
      {
        method: 'POST',
        agent,
        headers: { ...headers, 'content-length': String(Buffer.byteLength(body)) },
        signal: AbortSignal.timeout(timeoutMs),
        maxHeaderSize: 8192,
      },
      incoming => {
        const chunks: Buffer[] = [];
        incoming.on('data', chunk => chunks.push(Buffer.from(chunk)));
        incoming.on('end', () => {
          agent.destroy();
          const payload = Buffer.concat(chunks).toString('utf8');
          let value: unknown = null;
          try { value = payload ? JSON.parse(payload) : null; } catch { value = null; }
          resolve({ status: incoming.statusCode ?? 502, value });
        });
        incoming.on('error', error => { agent.destroy(); reject(error); });
      },
    );
    outgoing.on('error', error => { agent.destroy(); reject(error); });
    outgoing.end(body);
  });
}

type Planned = Readonly<{ sql: string; values: unknown[] }>;

/** Only the typed kind and positional values cross the wire. The reply must
 * carry exactly one owner statement whose bind count matches the payload. */
export function readBenefitReadReply(value: unknown, expected: number): Planned {
  if (!record(value) || !record(value.data) || !Array.isArray(value.data.statements) || value.data.statements.length !== 1)
    return unavailable('BENEFIT_OWNER_READ_RESPONSE_INVALID', 'The native Benefits read reply was invalid.');
  const entry = value.data.statements[0];
  if (
    !record(entry) ||
    typeof entry.sql !== 'string' ||
    entry.sql.length > 64_000 ||
    !Array.isArray(entry.values) ||
    entry.values.length !== expected ||
    !entry.values.every(item => item === null || typeof item === 'string' || Number.isSafeInteger(item))
  )
    return unavailable('BENEFIT_OWNER_READ_RESPONSE_INVALID', 'The native Benefits read reply was invalid.');
  return { sql: entry.sql, values: entry.values };
}

export function createBenefitOwnerReadClient(cfg: BenefitOwnerReadConfig, transport: Transport) {
  return async function plan(kind: string, values: readonly unknown[]): Promise<Planned> {
    if (!/^[a-z0-9_]{1,120}$/.test(kind) || values.length > 64)
      return unavailable('BENEFIT_OWNER_READ_INVALID', 'Use one bounded Benefits owner read.');
    let response: { status: number; value: unknown };
    try {
      response = await transport(
        new URL(`/api/v1/holdings/${encodeURIComponent(cfg.holdingSlug)}/benefits/command-plan`, cfg.base),
        {
          host: cfg.host,
          origin: cfg.origin,
          accept: 'application/json',
          'content-type': 'application/json',
          'cache-control': 'no-cache',
        },
        JSON.stringify({ kind, values }),
        cfg.timeoutMs,
      );
    } catch {
      return unavailable('BENEFIT_OWNER_READ_UNAVAILABLE', 'The native Benefits read service is unavailable.');
    }
    if (response.status !== 200)
      return unavailable('BENEFIT_OWNER_READ_UNAVAILABLE', 'The native Benefits read service is unavailable.');
    return readBenefitReadReply(response.value, values.length);
  };
}

/** Planned owner read returning a single row (retired `.first()` parity). */
export async function nativeBenefitReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const cfg = benefitOwnerReadConfiguration(process.env[NATIVE_BENEFITS_OWNER_READ_CONFIG]);
  const statement = await createBenefitOwnerReadClient(cfg, httpPost)(kind, values);
  return executeNativeFirst<T>(db, statement);
}

/** Planned owner read returning every row (retired `.all()` parity). */
export async function nativeBenefitReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const cfg = benefitOwnerReadConfiguration(process.env[NATIVE_BENEFITS_OWNER_READ_CONFIG]);
  const statement = await createBenefitOwnerReadClient(cfg, httpPost)(kind, values);
  return executeNativeAll<T>(db, statement);
}

type GuardContext = Readonly<{ db?: SqlDatabase; companyId?: string; now?: number }>;

/** One owner-planned caller-unit guard. Planning and the unchanged Workflow
 * assertion run at batch time on the caller's own unit, so no guard SQL is
 * composed in TypeScript and caller locks stay in place. */
export function nativeBenefitGuard(
  db: SqlDatabase,
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
): SqlStatement {
  let context: GuardContext | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const cfg = benefitOwnerReadConfiguration(process.env[NATIVE_BENEFITS_OWNER_READ_CONFIG]);
    const planned = await createBenefitOwnerReadClient(cfg, httpPost)(kind, bound);
    return assertionPlan(context?.db ?? db, key, step, planned)
      .withContext({ db: context?.db ?? db, companyId: context?.companyId, now: context?.now })
      .run();
  };
  const descriptor = {
    __nativeWrite: true as const,
    __nativeGuard: true as const,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await execute(); return null; },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> { return (await execute()) as unknown as SqlResult<T>; },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}

/** Native successor of the published-benefit-plans executive metric read.
 * The open kind binds `[company_id]`; each enforced kind binds
 * `[company_id, ...scope_args]` in the retired builder order. */
export const RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN = 'benefits_rd_exec_metric_published_plans_open';
export const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_KINDS = {
  perm_noauth_nohr: 'benefits_rd_exec_metric_published_plans_enforced_perm_noauth_nohr',
  perm_noauth_hr: 'benefits_rd_exec_metric_published_plans_enforced_perm_noauth_hr',
  perm_auth_nohr: 'benefits_rd_exec_metric_published_plans_enforced_perm_auth_nohr',
  perm_auth_hr: 'benefits_rd_exec_metric_published_plans_enforced_perm_auth_hr',
  noperm_noauth_nohr: 'benefits_rd_exec_metric_published_plans_enforced_noperm_noauth_nohr',
  noperm_noauth_hr: 'benefits_rd_exec_metric_published_plans_enforced_noperm_noauth_hr',
  noperm_auth_nohr: 'benefits_rd_exec_metric_published_plans_enforced_noperm_auth_nohr',
  noperm_auth_hr: 'benefits_rd_exec_metric_published_plans_enforced_noperm_auth_hr',
} as const;

/** Plan one allow-listed owner read without executing it, so the caller can
 * run the returned statement on its own unit and reuse its exact text and
 * binds for the executive source drilldown. Same wire contract as the
 * `nativeBenefitRead*` helpers above. */
export async function nativeBenefitReadPlan(
  kind: string,
  values: readonly unknown[],
): Promise<Planned> {
  const cfg = benefitOwnerReadConfiguration(process.env[NATIVE_BENEFITS_OWNER_READ_CONFIG]);
  return createBenefitOwnerReadClient(cfg, httpPost)(kind, values);
}

/** Native successor of the active-benefit-elections executive metric main
 * read. The open kind binds `[company_id]`; each enforced kind binds
 * `[company_id, ...scope_args]` in the retired builder order. */
export const RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN = 'benefits_rd_exec_metric_active_elections_open';
export const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_KINDS = {
  perm_noauth_nohr: 'benefits_rd_exec_metric_active_elections_enforced_perm_noauth_nohr',
  perm_noauth_hr: 'benefits_rd_exec_metric_active_elections_enforced_perm_noauth_hr',
  perm_auth_nohr: 'benefits_rd_exec_metric_active_elections_enforced_perm_auth_nohr',
  perm_auth_hr: 'benefits_rd_exec_metric_active_elections_enforced_perm_auth_hr',
  noperm_noauth_nohr: 'benefits_rd_exec_metric_active_elections_enforced_noperm_noauth_nohr',
  noperm_noauth_hr: 'benefits_rd_exec_metric_active_elections_enforced_noperm_noauth_hr',
  noperm_auth_nohr: 'benefits_rd_exec_metric_active_elections_enforced_noperm_auth_nohr',
  noperm_auth_hr: 'benefits_rd_exec_metric_active_elections_enforced_noperm_auth_hr',
} as const;

/** Native successors of the active-benefit-elections enforced source
 * drilldown. Binds are `[company_id, ...scope_args, ...private_args]` in
 * the retired composition order. The auth+hr shapes (65/67 binds) are not
 * registered here: both this client and the command-plan service cap
 * binds at 64, so those shapes keep the retained composition. */
export const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_KINDS = {
  perm_noauth_nohr_norev: 'benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_nohr_norev',
  perm_noauth_nohr_rev: 'benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_nohr_rev',
  perm_noauth_hr_norev: 'benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_hr_norev',
  perm_noauth_hr_rev: 'benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_hr_rev',
  perm_auth_nohr_norev: 'benefits_rd_exec_metric_active_elections_source_enforced_perm_auth_nohr_norev',
  perm_auth_nohr_rev: 'benefits_rd_exec_metric_active_elections_source_enforced_perm_auth_nohr_rev',
  noperm_noauth_nohr_norev: 'benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_nohr_norev',
  noperm_noauth_nohr_rev: 'benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_nohr_rev',
  noperm_noauth_hr_norev: 'benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_hr_norev',
  noperm_noauth_hr_rev: 'benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_hr_rev',
  noperm_auth_nohr_norev: 'benefits_rd_exec_metric_active_elections_source_enforced_noperm_auth_nohr_norev',
  noperm_auth_nohr_rev: 'benefits_rd_exec_metric_active_elections_source_enforced_noperm_auth_nohr_rev',
} as const;

/** Native successors of the actual-Benefits workspace-record read.
 * Binds are `[...visible_args, id, company_id]` in the retired order. */
export const RD_WORKSPACE_RECORD_KINDS = {
  perm_rev_noauth_nohr: 'benefits_rd_workspace_record_read_perm_rev_noauth_nohr',
  perm_rev_noauth_hr: 'benefits_rd_workspace_record_read_perm_rev_noauth_hr',
  perm_rev_auth_nohr: 'benefits_rd_workspace_record_read_perm_rev_auth_nohr',
  perm_rev_auth_hr: 'benefits_rd_workspace_record_read_perm_rev_auth_hr',
  perm_norev_noauth_nohr: 'benefits_rd_workspace_record_read_perm_norev_noauth_nohr',
  perm_norev_noauth_hr: 'benefits_rd_workspace_record_read_perm_norev_noauth_hr',
  perm_norev_auth_nohr: 'benefits_rd_workspace_record_read_perm_norev_auth_nohr',
  perm_norev_auth_hr: 'benefits_rd_workspace_record_read_perm_norev_auth_hr',
  noperm_rev_noauth_nohr: 'benefits_rd_workspace_record_read_noperm_rev_noauth_nohr',
  noperm_rev_noauth_hr: 'benefits_rd_workspace_record_read_noperm_rev_noauth_hr',
  noperm_rev_auth_nohr: 'benefits_rd_workspace_record_read_noperm_rev_auth_nohr',
  noperm_rev_auth_hr: 'benefits_rd_workspace_record_read_noperm_rev_auth_hr',
  noperm_norev_noauth_nohr: 'benefits_rd_workspace_record_read_noperm_norev_noauth_nohr',
  noperm_norev_noauth_hr: 'benefits_rd_workspace_record_read_noperm_norev_noauth_hr',
  noperm_norev_auth_nohr: 'benefits_rd_workspace_record_read_noperm_norev_auth_nohr',
  noperm_norev_auth_hr: 'benefits_rd_workspace_record_read_noperm_norev_auth_hr',
} as const;
export type BenefitWorkspaceRecordKindKey = keyof typeof RD_WORKSPACE_RECORD_KINDS;
/** Native successors of the plan-manage attachment file-source command
 * guard. Binds are `[target_id, company_id, witness, ...manager_args,
 * company_id, branch_id, department_id, ...current_assignment_args]`. */
export const GUARD_FILE_SOURCE_PLAN_MANAGE_KINDS = {
  manager_noauth_nohr: 'benefits_guard_file_source_plan_manage_manager_noauth_nohr',
  manager_noauth_hr: 'benefits_guard_file_source_plan_manage_manager_noauth_hr',
  manager_auth_nohr: 'benefits_guard_file_source_plan_manage_manager_auth_nohr',
  manager_auth_hr: 'benefits_guard_file_source_plan_manage_manager_auth_hr',
  self_noauth_nohr: 'benefits_guard_file_source_plan_manage_self_noauth_nohr',
  self_noauth_hr: 'benefits_guard_file_source_plan_manage_self_noauth_hr',
  self_auth_nohr: 'benefits_guard_file_source_plan_manage_self_auth_nohr',
  self_auth_hr: 'benefits_guard_file_source_plan_manage_self_auth_hr',
} as const;

/** Native successors of the dependent-manage attachment file-source
 * command guard. Binds are `[target_id, company_id, witness,
 * ...manager_args_or_user_id, ...placement_args, company_id,
 * branch_id, department_id, ...current_assignment_args]`. */
export const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_KINDS = {
  manager_noauth_nohr: 'benefits_guard_file_source_dependent_manage_manager_noauth_nohr',
  manager_noauth_hr: 'benefits_guard_file_source_dependent_manage_manager_noauth_hr',
  manager_auth_nohr: 'benefits_guard_file_source_dependent_manage_manager_auth_nohr',
  manager_auth_hr: 'benefits_guard_file_source_dependent_manage_manager_auth_hr',
  self_noauth_nohr: 'benefits_guard_file_source_dependent_manage_self_noauth_nohr',
  self_noauth_hr: 'benefits_guard_file_source_dependent_manage_self_noauth_hr',
  self_auth_nohr: 'benefits_guard_file_source_dependent_manage_self_auth_nohr',
  self_auth_hr: 'benefits_guard_file_source_dependent_manage_self_auth_hr',
} as const;

/** Native successors of the election-manage-document attachment
 * file-source command guard. Same bind order as the dependent-manage
 * guard kinds above. */
export const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_KINDS = {
  manager_noauth_nohr: 'benefits_guard_file_source_election_manage_document_manager_noauth_nohr',
  manager_noauth_hr: 'benefits_guard_file_source_election_manage_document_manager_noauth_hr',
  manager_auth_nohr: 'benefits_guard_file_source_election_manage_document_manager_auth_nohr',
  manager_auth_hr: 'benefits_guard_file_source_election_manage_document_manager_auth_hr',
  self_noauth_nohr: 'benefits_guard_file_source_election_manage_document_self_noauth_nohr',
  self_noauth_hr: 'benefits_guard_file_source_election_manage_document_self_noauth_hr',
  self_auth_nohr: 'benefits_guard_file_source_election_manage_document_self_auth_nohr',
  self_auth_hr: 'benefits_guard_file_source_election_manage_document_self_auth_hr',
} as const;

/** Native successors of the election-manage-other attachment
 * file-source command guard (self branch restored to the
 * `(iam_same_person(?,…) AND FALSE)` form byte-identical to the
 * registered RD policy kinds). Same bind order as the
 * dependent-manage guard kinds above. */
export const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_KINDS = {
  manager_noauth_nohr: 'benefits_guard_file_source_election_manage_other_manager_noauth_nohr',
  manager_noauth_hr: 'benefits_guard_file_source_election_manage_other_manager_noauth_hr',
  manager_auth_nohr: 'benefits_guard_file_source_election_manage_other_manager_auth_nohr',
  manager_auth_hr: 'benefits_guard_file_source_election_manage_other_manager_auth_hr',
  self_noauth_nohr: 'benefits_guard_file_source_election_manage_other_self_noauth_nohr',
  self_noauth_hr: 'benefits_guard_file_source_election_manage_other_self_noauth_hr',
  self_auth_nohr: 'benefits_guard_file_source_election_manage_other_self_auth_nohr',
  self_auth_hr: 'benefits_guard_file_source_election_manage_other_self_auth_hr',
} as const;

/** Attachment version-step write kinds shared with the separate Rust
 * writes registry in `native_owner_read_sql.rs` (outside the read
 * `STATEMENTS`). Binds are `[now, target_id, expected_version]`. */
export const WRITE_ATTACHMENT_VERSION_STEP_PLAN = 'benefits_write_attachment_version_step_plan';
export const WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT = 'benefits_write_attachment_version_step_dependent';
export const WRITE_ATTACHMENT_VERSION_STEP_ELECTION = 'benefits_write_attachment_version_step_election';

/** One owner-planned caller-unit write descriptor, mirroring
 * `nativeBenefitGuard`: planning happens at execution time through the
 * same command-plan route, and the returned SQL executes on the caller's
 * open unit (context db when the batch resolver supplies it), so the
 * write stays inside the caller's transaction exactly as the retired
 * prepared literal did. No SQL is composed here. */
export function nativeBenefitWriteStatement(
  db: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  if (!/^benefits_write_[a-z0-9_]{1,100}$/.test(kind)) return unavailable('BENEFIT_OWNER_READ_INVALID', 'Use one bounded Benefits owner write.');
  let context: GuardContext | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const cfg = benefitOwnerReadConfiguration(process.env[NATIVE_BENEFITS_OWNER_READ_CONFIG]);
    const planned = await createBenefitOwnerReadClient(cfg, httpPost)(kind, bound);
    return executeNativeRun<Record<string, unknown>>(context?.db ?? db, planned);
  };
  const descriptor = {
    __nativeWrite: true as const,
    kind,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> {
      return ((await execute()).results[0] as T | undefined) ?? null;
    },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await execute()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}
