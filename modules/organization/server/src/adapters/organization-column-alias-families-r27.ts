import 'server-only';
/** r27 additions: column/kind-parameterized owner read SQL. These families are
 * new in r27; every r17-r26 helper is left untouched. Every call renders
 * byte-identical SQL to the literal it replaces; only owner-supplied columns,
 * relations and literal kind values vary (never caller input). Text only:
 * callers keep their own binds and supplied statements. */

/** Node lookup by id+company and literal kind, projecting owner columns.
 * Family: POS branch id and operations department-head branch_id reads. */
export const nodeKindByIdCompany = (columns: string, kind: string) =>
  `SELECT ${columns} FROM organization_nodes WHERE id=? AND company_id=? AND kind='${kind}'`;

