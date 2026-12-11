import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeRecordsAssert } from './native-records-guard';
import { directHttp } from '../public/native-record-context';

/**
 * Strict owner transport for the mounted native Records `command-plan` read.
 *
 * The axum owner resolves an allow-listed kind to the exact statement; this
 * bridge emits no SQL, accepts no SQL from a caller, and executes the returned
 * statement on the caller's already-open unit so the read observes the same
 * snapshot. Missing configuration or any configured failure fails closed with
 * no TypeScript SQL fallback.
 */
export const RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE = 'records_rd_legal_request_source_image';
export const RECORDS_RD_EMPLOYEE_REQUEST_ROW = 'records_rd_employee_request_row';
export const RECORDS_RD_EMPLOYEE_REQUEST_EVENTS = 'records_rd_employee_request_events';
export const RECORDS_RD_EMPLOYEE_REQUEST_CHILDREN = 'records_rd_employee_request_children';
export const RECORDS_RD_WORKFLOW_DOCUMENT_REQUEST = 'records_rd_workflow_document_request';
export const RECORDS_RD_WORKFLOW_DOCUMENT_RECORD = 'records_rd_workflow_document_record';
export const RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_REQUEST = 'records_rd_workflow_document_page_request';
export const RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_RECORD = 'records_rd_workflow_document_page_record';
export const RECORDS_RD_FLOW_ROUTING_WORKFLOW_REQUESTS = 'records_rd_flow_routing_workflow_requests';
export const RECORDS_RD_FLOW_ROUTING_DEFINITIONS_REQUEST = 'records_rd_flow_routing_definitions_request';
export const RECORDS_RD_SOURCE_POLICY_ASSIGNMENT_GRANT = 'records_rd_source_policy_assignment_grant';
export const RECORDS_RD_WORKSPACE_RECORD_COMPANY = 'records_rd_workspace_record_company';
export const RECORDS_RD_WORKSPACE_RECORD_BRANCH = 'records_rd_workspace_record_branch';
export const RECORDS_RD_WORKSPACE_RECORD_DEPARTMENT = 'records_rd_workspace_record_department';
export const RECORDS_RD_WORKSPACE_LIST_COMPANY = 'records_rd_workspace_list_company';
export const RECORDS_RD_WORKSPACE_LIST_BRANCH = 'records_rd_workspace_list_branch';
export const RECORDS_RD_WORKSPACE_LIST_DEPARTMENT = 'records_rd_workspace_list_department';
export const RECORDS_RD_WORKSPACE_SEARCH_CLOCK_COMPANY = 'records_rd_workspace_search_clock_company';
export const RECORDS_RD_WORKSPACE_SEARCH_CLOCK_BRANCH = 'records_rd_workspace_search_clock_branch';
export const RECORDS_RD_WORKSPACE_SEARCH_CLOCK_DEPARTMENT = 'records_rd_workspace_search_clock_department';
export const RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_COMPANY = 'records_rd_workspace_search_noclock_company';
export const RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_BRANCH = 'records_rd_workspace_search_noclock_branch';
export const RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_DEPARTMENT = 'records_rd_workspace_search_noclock_department';
export const RECORDS_RD_COMMERCE_ENTRYPOINT_LINKED_REQUEST = 'records_rd_commerce_entrypoint_linked_request';
export const RECORDS_RD_TALENT_WORKSPACE_RECORD_SOURCE = 'records_rd_talent_workspace_record_source';
export const RECORDS_RD_TALENT_WORKSPACE_RECORD_READ = 'records_rd_talent_workspace_record_read';
export const RECORDS_RD_TALENT_WORKSPACE_RECORD_READ_UNPERMITTED =
  'records_rd_talent_workspace_record_read_unpermitted';
export const RECORDS_GUARD_EMPLOYEE_REQUEST_VERSION = 'records_guard_employee_request_version';
export const RECORDS_GUARD_EMPLOYEE_REQUEST_OWNER_VERSION = 'records_guard_employee_request_owner_version';
export const RECORDS_GUARD_SOURCE_POLICY_PMS_RECORD = 'records_guard_source_policy_pms_record';
export const RECORDS_FRAG_TALENT_SOURCE_RECORDS = 'records_frag_talent_source_records';
export const RECORDS_FRAG_TALENT_SOURCE_RECORDS_UNPERMITTED =
  'records_frag_talent_source_records_unpermitted';
export const RECORDS_FRAG_TALENT_SOURCE_STAFF = 'records_frag_talent_source_staff';
export const RECORDS_FRAG_TALENT_SOURCE_STAFF_UNPERMITTED =
  'records_frag_talent_source_staff_unpermitted';
export const RECORDS_FRAG_TALENT_SOURCE_INBOX = 'records_frag_talent_source_inbox';
export const RECORDS_FRAG_TALENT_SOURCE_INBOX_UNPERMITTED =
  'records_frag_talent_source_inbox_unpermitted';
export const RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS =
  'records_frag_manufacturing_source_records';
export const RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS_UNENFORCED =
  'records_frag_manufacturing_source_records_unenforced';
export const RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF =
  'records_frag_manufacturing_source_staff';
export const RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF_UNENFORCED =
  'records_frag_manufacturing_source_staff_unenforced';
export const RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX =
  'records_frag_manufacturing_source_inbox';
export const RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX_UNENFORCED =
  'records_frag_manufacturing_source_inbox_unenforced';
export const RECORDS_FRAG_FIELD_SERVICE_SOURCE_RECORDS =
  'records_frag_field_service_source_records';
export const RECORDS_RD_FIELD_WORKSPACE_RECORD_PROBE =
  'records_rd_field_workspace_record_probe';

export type NativeRecordsReadTransport = (
  method: 'POST',
  url: URL,
  headers: Headers,
  body: string | undefined,
  signal: AbortSignal,
) => Promise<Response>;

type Holding = Readonly<{
  origin: string;
  holdingSlug: string;
  holdingId: string;
  companyId: string;
}>;

export type NativeRecordsReadPlan = Readonly<{ sql: string; values: unknown[] }>;

const reserved = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);
const identifier = (value: unknown): value is string =>
  typeof value === 'string' && value.length > 0 && value.length <= 200;
const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);

const unavailable = (): never => {
  throw new ApiError(
    503,
    'NATIVE_RECORDS_READ_UNAVAILABLE',
    'The native Records reader is unavailable.',
  );
};

/** Mirror of the Rust fragment planner guards: a runtime purchase fragment
 * must be non-empty, at most 512 KiB, and carry no statement terminator or
 * comment markers. The owner revalidates before splicing. */
/** Closed fragment-producing Talent kinds and their exact Rust heads. */
const talentFragmentHeads: Record<string, string> = {
  [RECORDS_FRAG_TALENT_SOURCE_RECORDS]: "(NOT(module_id='talent' AND EXISTS(SELECT ",
  [RECORDS_FRAG_TALENT_SOURCE_RECORDS_UNPERMITTED]: "(NOT(module_id='talent' AND EXISTS(SELECT ",
  [RECORDS_FRAG_TALENT_SOURCE_STAFF]:
    "(staff_notifications.record_type<>'talent_application' OR EXISTS(WITH ",
  [RECORDS_FRAG_TALENT_SOURCE_STAFF_UNPERMITTED]:
    "(staff_notifications.record_type<>'talent_application' OR EXISTS(WITH ",
  [RECORDS_FRAG_TALENT_SOURCE_INBOX]: "(e.source_type<>'talent_application' OR EXISTS(WITH ",
  [RECORDS_FRAG_TALENT_SOURCE_INBOX_UNPERMITTED]:
    "(e.source_type<>'talent_application' OR EXISTS(WITH ",
};

/** Closed fragment-producing Manufacturing kinds and their exact Rust heads.
 * Unenforced kinds render the literal `TRUE` with no binds. */
const manufacturingFragmentHeads: Record<string, string> = {
  [RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS]:
    '(NOT (EXISTS(SELECT 1 FROM (SELECT id FROM manufacturing_specifications UNION ALL ',
  [RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS_UNENFORCED]: 'TRUE',
  [RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF]:
    "(NOT (staff_notifications.record_type IN ('manufacturing_spec','manufacturing_order','production_run','planning_scenario','planning_recommendation') OR EXISTS(WITH ",
  [RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF_UNENFORCED]: 'TRUE',
  [RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX]:
    "(NOT (e.source_type IN ('manufacturing_spec','manufacturing_order','production_run','planning_scenario','planning_recommendation') OR EXISTS(WITH ",
  [RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX_UNENFORCED]: 'TRUE',
};

/** Closed Talent point-read kinds (the `records.ts` require path) and their
 * exact Rust heads/binds: source `[id]` (1); scoped read `[id, ...sourceArgs]`
 * (10), permitted and unpermitted sharing the head. */
const talentPointHeads: Record<string, { head: string; binds: number }> = {
  [RECORDS_RD_TALENT_WORKSPACE_RECORD_SOURCE]: {
    head: 'SELECT capability,company_id FROM (',
    binds: 1,
  },
  [RECORDS_RD_TALENT_WORKSPACE_RECORD_READ]: {
    head: "SELECT 1 FROM workspace_records WHERE module_id='talent' AND id=? AND EXISTS(WITH ",
    binds: 10,
  },
  [RECORDS_RD_TALENT_WORKSPACE_RECORD_READ_UNPERMITTED]: {
    head: "SELECT 1 FROM workspace_records WHERE module_id='talent' AND id=? AND EXISTS(WITH ",
    binds: 10,
  },
};

/** Closed fragment-producing Field Service kind and its exact Rust head.
 * The partition fragment binds nothing. */
const fieldServiceFragmentHeads: Record<string, string> = {
  [RECORDS_FRAG_FIELD_SERVICE_SOURCE_RECORDS]:
    "(workspace_records.module_id<>'field_service' AND NOT EXISTS(SELECT ",
};

/** Closed Field Service point-probe kind (the `records.ts` require path)
 * and its exact Rust head/binds: `[id]` (1). */
const fieldServicePointHeads: Record<string, { head: string; binds: number }> = {
  [RECORDS_RD_FIELD_WORKSPACE_RECORD_PROBE]: {
    head: 'SELECT 1 FROM (',
    binds: 1,
  },
};

const validFragment = (fragment: string): boolean =>
  fragment.length > 0 &&
  new TextEncoder().encode(fragment).byteLength <= 512 * 1024 &&
  !fragment.includes(';') &&
  !fragment.includes('--') &&
  !fragment.includes('/*') &&
  !fragment.includes('*/');

function configuration(raw: string): { base: URL; holdings: Holding[]; timeout: number } {
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return unavailable();
  }
  if (!record(value) || !Array.isArray(value.holdings)) return unavailable();
  if (
    typeof value.privateBaseUrl !== 'string' ||
    typeof value.timeoutMs !== 'number' ||
    !Number.isSafeInteger(value.timeoutMs) ||
    value.timeoutMs < 250 ||
    value.timeoutMs > 30_000 ||
    value.holdings.length < 1 ||
    value.holdings.length > 64
  )
    return unavailable();
  let base: URL;
  try {
    base = new URL(value.privateBaseUrl);
  } catch {
    return unavailable();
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
    value.privateBaseUrl !== base.origin
  )
    return unavailable();
  const companies = new Set<string>();
  const holdings: Holding[] = [];
  for (const item of value.holdings) {
    if (!record(item) || !identifier(item.companyId)) return unavailable();
    let origin: URL;
    try {
      origin = new URL(String(item.origin));
    } catch {
      return unavailable();
    }
    if (
      origin.protocol !== 'https:' ||
      origin.port ||
      origin.username ||
      origin.password ||
      item.origin !== origin.origin ||
      !identifier(item.holdingId) ||
      typeof item.holdingSlug !== 'string' ||
      !/^[a-z0-9_-]{1,128}$/.test(item.holdingSlug) ||
      companies.has(item.companyId)
    )
      return unavailable();
    companies.add(item.companyId);
    holdings.push({
      origin: origin.origin,
      holdingSlug: item.holdingSlug,
      holdingId: item.holdingId,
      companyId: item.companyId,
    });
  }
  return { base, holdings, timeout: value.timeoutMs };
}

async function boundedJson(response: Response): Promise<unknown> {
  if (response.redirected) return unavailable();
  const contentType = response.headers.get('content-type')?.split(';')[0]?.trim();
  if (response.status !== 200 || contentType !== 'application/json') {
    void response.body?.cancel().catch(() => undefined);
    return unavailable();
  }
  const bytes = new Uint8Array(await response.arrayBuffer());
  // Fragment-kind plans echo the assembled statement, whose purchase
  // fragments can exceed the former 64 KiB bound; the plan route caps at 1 MiB.
  if (bytes.byteLength > 1024 * 1024) return unavailable();
  try {
    return JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
  } catch {
    return unavailable();
  }
}

/** Plan one read from an explicit configuration. Exported for the owner tests;
 * production callers use [`nativeRecordsReadStatement`]. */
export async function nativeRecordsReadPlan(
  raw: string,
  kind: string,
  values: readonly unknown[],
  companyId: string,
  transport: NativeRecordsReadTransport = directHttp,
  runtimePredicate?: string,
  moduleCount?: number,
): Promise<NativeRecordsReadPlan> {
  if (runtimePredicate !== undefined && !validFragment(runtimePredicate)) return unavailable();
  if (
    moduleCount !== undefined &&
    (!Number.isSafeInteger(moduleCount) || moduleCount < 1 || moduleCount > 128)
  )
    return unavailable();
  const config = configuration(raw);
  const holding = config.holdings.find(item => item.companyId === companyId);
  if (!holding) return unavailable();
  const host = new URL(holding.origin).host;
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/records/command-plan`,
    config.base,
  );
  const headers = new Headers({
    host,
    origin: holding.origin,
    accept: 'application/json',
    'content-type': 'application/json',
    'cache-control': 'no-cache',
  });
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), config.timeout);
  let response: Response;
  try {
    response = await transport(
      'POST',
      url,
      headers,
      JSON.stringify(
        runtimePredicate === undefined
          ? { kind, values }
          : moduleCount === undefined
            ? { kind, values, runtimePredicate }
            : { kind, values, runtimePredicate, moduleCount },
      ),
      controller.signal,
    );
  } catch {
    return unavailable();
  } finally {
    clearTimeout(timer);
  }
  const payload = await boundedJson(response);
  const data = record(payload) && record(payload.data) ? payload.data : undefined;
  const statements = data && Array.isArray(data.statements) ? data.statements : undefined;
  if (!statements || statements.length !== 1) return unavailable();
  const statement = statements[0];
  if (!record(statement) || typeof statement.sql !== 'string' || !Array.isArray(statement.values))
    return unavailable();
  const sql = statement.sql;
  const selectHead = 'SELECT ';
  const clockHead = `WITH finance_search_clock AS MATERIALIZED(${selectHead}`;
  const talentHead = talentFragmentHeads[kind];
  const talentOk =
    talentHead !== undefined &&
    values.length === 9 &&
    sql.startsWith(talentHead) &&
    (sql.match(/\?/g)?.length ?? 0) === values.length &&
    !sql.includes('--') &&
    !sql.includes('/*');
  const manufacturingHead = manufacturingFragmentHeads[kind];
  const manufacturingOk =
    manufacturingHead !== undefined &&
    (manufacturingHead === 'TRUE'
      ? values.length === 0 && sql === 'TRUE'
      : values.length === 8 && sql.startsWith(manufacturingHead)) &&
    (sql.match(/\?/g)?.length ?? 0) === values.length &&
    !sql.includes('--') &&
    !sql.includes('/*');
  const talentPoint = talentPointHeads[kind];
  const talentPointOk =
    talentPoint !== undefined &&
    values.length === talentPoint.binds &&
    sql.startsWith(talentPoint.head) &&
    (sql.match(/\?/g)?.length ?? 0) === values.length &&
    !sql.includes('--') &&
    !sql.includes('/*');
  const fieldHead = fieldServiceFragmentHeads[kind];
  const fieldOk =
    fieldHead !== undefined &&
    values.length === 0 &&
    sql.startsWith(fieldHead) &&
    (sql.match(/\?/g)?.length ?? 0) === 0 &&
    !sql.includes('--') &&
    !sql.includes('/*');
  const fieldPoint = fieldServicePointHeads[kind];
  const fieldPointOk =
    fieldPoint !== undefined &&
    values.length === fieldPoint.binds &&
    sql.startsWith(fieldPoint.head) &&
    (sql.match(/\?/g)?.length ?? 0) === values.length &&
    !sql.includes('--') &&
    !sql.includes('/*');
  if (
    !(
      sql.startsWith(selectHead) ||
      sql.startsWith(`EXISTS(${selectHead}`) ||
      sql.startsWith(clockHead) ||
      talentOk ||
      manufacturingOk ||
      talentPointOk ||
      fieldOk ||
      fieldPointOk
    ) ||
    (talentPoint !== undefined && !talentPointOk) ||
    (fieldHead !== undefined && !fieldOk) ||
    (fieldPoint !== undefined && !fieldPointOk) ||
    sql.includes(';') ||
    /(?:INSERT|UPDATE|DELETE|LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE)\b/i.test(sql) ||
    statement.values.length !== values.length ||
    JSON.stringify(statement.values) !== JSON.stringify(values)
  )
    return unavailable();
  return { sql, values: statement.values };
}

export function nativeRecordsReadStatement(
  kind: string,
  values: readonly unknown[],
  companyId: string,
): Promise<NativeRecordsReadPlan> {
  const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  if (raw === undefined) return Promise.reject(unavailable());
  return nativeRecordsReadPlan(raw, kind, values, companyId);
}

/** Prepare one planned read on the caller's already-open owner unit. */
async function nativeRecordsPrepared(
  kind: string,
  values: readonly unknown[],
  companyId: string,
  database: SqlDatabase,
): Promise<SqlStatement> {
  const plan = await nativeRecordsReadStatement(kind, values, companyId);
  return nativeStatement(database, plan);
}

/** Execute one planned read on the caller's already-open owner unit. */
export async function nativeRecordsReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  companyId: string,
  database: SqlDatabase,
  column?: string,
): Promise<T | null> {
  return (await nativeRecordsPrepared(kind, values, companyId, database)).first<T>(column);
}

/** Execute one planned multi-row read on the caller's already-open unit. */
export async function nativeRecordsReadAll<T>(
  kind: string,
  values: readonly unknown[],
  companyId: string,
  database: SqlDatabase,
): Promise<SqlResult<T>> {
  return (await nativeRecordsPrepared(kind, values, companyId, database)).all<T>();
}

/** Plan a fragment read: the Rust owner splices the validated runtime
 * purchase fragment into its fixed template at the registered marker.
 * Guards mirror the Rust planner (non-empty, ≤512 KiB, no `;` or comment
 * markers) and the owner revalidates before splicing; binds stay in caller
 * order (template binds, then fragment binds). */
export async function nativeRecordsFragmentReadAll<T>(
  kind: string,
  values: readonly unknown[],
  fragment: string,
  companyId: string,
  database: SqlDatabase,
  moduleCount?: number,
): Promise<SqlResult<T>> {
  if (!validFragment(fragment)) return unavailable();
  if (
    moduleCount !== undefined &&
    (!Number.isSafeInteger(moduleCount) || moduleCount < 1 || moduleCount > 128)
  )
    return unavailable();
  const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  if (raw === undefined) return unavailable();
  const plan = await nativeRecordsReadPlan(
    raw,
    kind,
    values,
    companyId,
    directHttp,
    fragment,
    moduleCount,
  );
  return nativeStatement(database, plan).all<T>();
}

/** Plan a fragment-producing Talent source scope from its nine actor binds
 * `[company, branch, department, assignment, user, role, assignment, user,
 * role]`. The Rust owner revalidates and renders the fragment; this bridge
 * accepts no SQL, checks the planned head/bind count in `nativeRecordsReadPlan`
 * and returns the fragment for the caller to splice exactly where the retired
 * TypeScript fragment was spliced. Mode gating stays with the caller. */
export async function nativeRecordsTalentSourceFragment(
  kind: string,
  values: readonly unknown[],
  companyId: string,
): Promise<{ where: string; args: (string | number | null)[] }> {
  const required = (value: unknown): value is string =>
    typeof value === 'string' && value.length > 0;
  if (
    !(kind in talentFragmentHeads) ||
    values.length !== 9 ||
    !required(values[0]) ||
    !(values[1] === null || typeof values[1] === 'string') ||
    !(values[2] === null || typeof values[2] === 'string') ||
    !required(values[3]) ||
    !required(values[4]) ||
    !required(values[5]) ||
    values[6] !== values[3] ||
    values[7] !== values[4] ||
    values[8] !== values[5]
  )
    return unavailable();
  const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  if (raw === undefined) return unavailable();
  const plan = await nativeRecordsReadPlan(raw, kind, values, companyId);
  return { where: plan.sql, args: values as (string | number | null)[] };
}

/** Plan a fragment-producing Manufacturing source scope from its eight
 * enforced actor binds `[department, branch, branch, assignment, user, role,
 * assignment, modulesJson]`, or no binds for an unenforced kind (the Rust
 * `TRUE` answer). The Rust owner revalidates and renders the fragment; this
 * bridge accepts no SQL, checks the planned head/bind count in
 * `nativeRecordsReadPlan` and returns the fragment for the caller to splice
 * exactly where the retired TypeScript fragment was spliced. Mode gating
 * stays with the caller. */
export async function nativeRecordsManufacturingSourceFragment(
  kind: string,
  values: readonly unknown[],
  companyId: string,
): Promise<{ where: string; args: (string | number | null)[] }> {
  const required = (value: unknown): value is string =>
    typeof value === 'string' && value.length > 0;
  const unenforced = manufacturingFragmentHeads[kind] === 'TRUE';
  if (
    !(kind in manufacturingFragmentHeads) ||
    (unenforced
      ? values.length !== 0
      : values.length !== 8 ||
        !(values[0] === null || typeof values[0] === 'string') ||
        !(values[1] === null || typeof values[1] === 'string') ||
        values[2] !== values[1] ||
        !required(values[3]) ||
        !required(values[4]) ||
        !required(values[5]) ||
        values[6] !== values[3] ||
        !required(values[7]))
  )
    return unavailable();
  const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  if (raw === undefined) return unavailable();
  const plan = await nativeRecordsReadPlan(raw, kind, values, companyId);
  return { where: plan.sql, args: values as (string | number | null)[] };
}

/** Plan the fragment-producing Field Service source scope from its zero
 * binds. The Rust owner revalidates and renders the partition fragment;
 * this bridge accepts no SQL, checks the planned head/bind count in
 * `nativeRecordsReadPlan` and returns the fragment for the caller to
 * splice exactly where the retired TypeScript fragment was spliced. */
export async function nativeRecordsFieldServiceSourceFragment(
  kind: string,
  values: readonly unknown[],
  companyId: string,
): Promise<{ where: string; args: (string | number | null)[] }> {
  if (!(kind in fieldServiceFragmentHeads) || values.length !== 0) return unavailable();
  const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  if (raw === undefined) return unavailable();
  const plan = await nativeRecordsReadPlan(raw, kind, values, companyId);
  return { where: plan.sql, args: [] };
}

/**
 * Plan one owner guard condition and hand it to the unchanged Workflow
 * assertion path on the caller's open unit. The condition is selected by the
 * Rust allow-list; this bridge accepts no SQL from a caller.
 */
export function nativeRecordsGuard(
  database: SqlDatabase,
  companyId: string,
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
): SqlStatement {
  const bound = [...values];
  const context: { companyId?: string; now?: number; db?: SqlDatabase } = {};
  const run = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const plan = await nativeRecordsReadStatement(kind, bound, context.companyId ?? companyId);
    const effect = nativeRecordsAssert(
      context.db ?? database,
      key,
      step,
      plan.sql,
      plan.values as (string | number | null)[],
    );
    return effect
      .withContext({
        db: context.db ?? database,
        companyId: context.companyId ?? companyId,
        key,
        now: context.now ?? Date.now(),
      })
      .run();
  };
  const descriptor = {
    __nativeWrite: true as const,
    withContext(next: { companyId?: string; now?: number; db?: SqlDatabase }) {
      Object.assign(context, next);
      return descriptor;
    },
    bind(...extra: unknown[]) {
      bound.push(...extra);
      return descriptor;
    },
    async run<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await run()) as SqlResult<T>;
    },
    async first<T = Record<string, unknown>>(): Promise<T | null> {
      await run();
      return null;
    },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await run()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> {
      return [] as T[];
    },
  };
  return descriptor as unknown as SqlStatement;
}
