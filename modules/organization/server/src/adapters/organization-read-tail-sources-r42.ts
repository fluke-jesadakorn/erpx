import 'server-only';

/** r42 additions: byte-identical read-tail SQL sources. Each helper renders
 * exactly the literal(s) it replaces; callers keep their own binds, scope,
 * locks and supplied statements. No r17-r41 helper, FOR SHARE/FOR UPDATE lock
 * or spaced JOIN constant is changed. Only owner-supplied literals (projection
 * lists, separators, ORDER BY clauses and trailing fragments) vary, never
 * caller input. */

/** Branch node lookup by company with an optional id filter. Family: the PMS
 * hospitality setup and commerce branch-node reads. Each call renders exactly
 * the replaced literal; only the projection and trailing ORDER BY vary. */
export const branchOptionalId = (columns: string, tail: string) =>
  `SELECT ${columns} FROM organization_nodes WHERE company_id=? AND kind='branch' AND status='active' AND (?::text IS NULL OR id=?)${tail}`;

