/** Byte-identical preserved-object EXISTS predicate shared by the Files
 * preservation sources. Text only: the Legal owner still embeds this correlated
 * fragment in its own single hold statement with its own bind. The three other
 * r26 families are native owner reads and their TS renderers are retired. */
export const preservedObjectExistsSql = (table: string, alias: string, source: string) =>
  `EXISTS(SELECT 1 FROM ${table} ${alias} WHERE ${alias}.attachment_id=${source} AND ${alias}.object_key=?)`;
