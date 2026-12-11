/** Retained byte-identical Commerce source text with live production callers:
 * the returns point renderer (finance-close pending-refund count) and the
 * warehouse identity source (sales, supply and manufacturing packages). All
 * other guard and source text formerly here is owned by the mounted native
 * Commerce command-plan kinds in native_commerce_read_sql.rs. Text only:
 * every call site still prepares and executes its own statement in its
 * supplied transaction and no result is cached here. */
export const commerceReturnsPointSql = (columns: string, tail: string) => `SELECT ${columns} FROM commerce_returns WHERE ${tail}`;

/** Warehouse identity source retained for its package callers. */
export const COMMERCE_WAREHOUSE_IDENTITY_SQL = 'SELECT id,company_id,branch_id,status FROM commerce_warehouses';
