import "server-only";
import { legalPointByKeySql } from './legal-read-tail-r36-sources';
/** Byte-identical Legal read fragment families shared by owner adapters (round 38).
 * Text only: every call site still prepares, binds and executes its own read with unchanged binds.
 * Callers pass trusted constant columns/tables/aliases/keys; no request text is interpolated.
 * R67: the released-item point-guard head delegates to the verified r36 arbitrary-key
 * point-read renderer with the fixed '1' projection and the trusted alias-qualified
 * 'i.id' key; only the trusted ` AND i.<key>=?` tail stays local. No bind is introduced
 * and each rendered statement stays byte-identical to the former inline head. */
/** Released-item point guard; the caller supplies the fixed Company/version key. */
export const legalReleasedItemGuardSql = (key: 'company_id' | 'version') =>
  legalPointByKeySql('1', 'legal_items i', 'i.id' as Parameters<typeof legalPointByKeySql>[2]) +
  ` AND i.${key}=?`;
