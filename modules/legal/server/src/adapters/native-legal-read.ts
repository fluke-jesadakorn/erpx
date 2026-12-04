import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativePlan } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult } from '@erpx/platform-runtime-server/public/runtime/types';
import contract from './legal-read-plan-sources.json' with { type: 'json' };

/**
 * Strict owner transport for the fixed Legal native read contract.
 *
 * The allow-listed kind selects one complete read-only statement from the
 * owner's JSON contract; this bridge emits no SQL, accepts no SQL from a
 * caller, and executes the returned statement on the caller's already-open
 * unit. Reads keep observing uncommitted effects under the caller's
 * transaction and locks; there is no TypeScript fallback.
 */
export const LEGAL_RD_PORTAL_DOCUMENT_SUMMARY = 'legal_rd_portal_document_summary';
export const LEGAL_RD_PORTAL_COMMENTS = 'legal_rd_portal_comments';
export const LEGAL_RD_PORTAL_ENVELOPES = 'legal_rd_portal_envelopes';
export const LEGAL_RD_PORTAL_BILLING = 'legal_rd_portal_billing';
export const LEGAL_RD_PORTAL_DOCUMENT = 'legal_rd_portal_document';
export const LEGAL_RD_PORTAL_RECEIPT = 'legal_rd_portal_receipt';
export const LEGAL_RD_PORTAL_ENABLED = 'legal_rd_portal_enabled';
export const LEGAL_RD_PORTAL_ACTIONABLE_ENVELOPE = 'legal_rd_portal_actionable_envelope';
export const LEGAL_RD_PORTAL_UPLOAD_RECEIPT = 'legal_rd_portal_upload_receipt';
export const LEGAL_RD_PORTAL_ITEM = 'legal_rd_portal_item';
export const LEGAL_RD_PORTAL_RETENTION_FROZEN = 'legal_rd_portal_retention_frozen';
export const LEGAL_RD_SERVICE_DOCUMENTS = 'legal_rd_service_documents';
export const LEGAL_RD_SERVICE_EVENTS = 'legal_rd_service_events';
export const LEGAL_RD_SERVICE_MEMBERS = 'legal_rd_service_members';
export const LEGAL_RD_SERVICE_COMMENTS = 'legal_rd_service_comments';
export const LEGAL_RD_SERVICE_ENVELOPES = 'legal_rd_service_envelopes';
export const LEGAL_RD_SERVICE_SIGNERS = 'legal_rd_service_signers';
export const LEGAL_RD_SERVICE_SHARES = 'legal_rd_service_shares';

const MAX_SQL = 20_000;
const MAX_VALUE = 200;
const WRITE = /INSERT\s+INTO|DELETE\s+FROM|UPDATE\s+\w+\s+SET|LOCK\s+TABLE|FOR\s+(?:UPDATE|SHARE)|pg_advisory/i;
const KINDS: Readonly<Record<string, string>> = contract;

function invalid(): never {
  throw new ApiError(
    500,
    'NATIVE_LEGAL_READ_PLAN_INVALID',
    'The native Legal read plan was invalid.',
  );
}

function statement(kind: string): string {
  if (!Object.hasOwn(KINDS, kind)) invalid();
  const sql = KINDS[kind];
  if (typeof sql !== 'string' || sql.length > MAX_SQL || WRITE.test(sql)) invalid();
  return sql;
}

function planned(kind: string, values: readonly (string | number | null)[]): string {
  const sql = statement(kind);
  if (values.length !== (sql.match(/\?/g) ?? []).length) invalid();
  for (const value of values) {
    if (value === null) continue;
    if (typeof value === 'string') {
      if (!value.length || value.length > MAX_VALUE) invalid();
    } else if (!Number.isSafeInteger(value) || value < 0) invalid();
  }
  return sql;
}

/** Execute one allow-listed fixed Legal read on the caller's open unit. */
export async function nativeLegalReadAll<T>(
  kind: string,
  values: readonly (string | number | null)[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const [result] = await executeNativePlan<T>(db, [{ sql: planned(kind, values), values }]);
  return result ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Execute one fixed Legal read and return its single row, or null. */
export async function nativeLegalReadFirst<T>(
  kind: string,
  values: readonly (string | number | null)[],
  db: SqlDatabase,
): Promise<T | null> {
  return (await nativeLegalReadAll<T>(kind, values, db)).results[0] ?? null;
}
