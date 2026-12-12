/** Canonical owner-local fixed SQL for the Inventory ledger projection. The
 * native inventory read registry states the same fixed ledger selection; every
 * caller-unit join shares this one literal, so no duplicate TS SQL remains. */
export const inventoryLedgerProjectionSql = "SELECT \"id\",\"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"created_at\",\"movement_date\",\"source_type\",\"source_id\",\"source_number\" FROM inventory_ledger";
/** Stock Count status is now owned by the native read registry as
 * `inventory_rd_count_status`; callers use the SQL-free `countStatus` bridge. */
/** Both command-receipt replay probes are owned by the native read registry:
 * `inventory_rd_purchase_replay` and `inventory_rd_command_replay`. Callers use
 * the SQL-free `purchaseReplayExists` / `commandReplayExists` bridges. */
