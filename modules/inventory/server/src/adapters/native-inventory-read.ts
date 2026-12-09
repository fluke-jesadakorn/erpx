import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the native Inventory `command-plan` read route.
 *
 * The axum owner plans the exact statement for a registered read kind; this
 * bridge emits no SQL, accepts no SQL from a caller, and executes the returned
 * statement on the caller's already-open unit so the read observes uncommitted
 * effects in the caller's serializable transaction. Read kinds carry no
 * receipt/audit/outbox ledger. Missing configuration or any configured failure
 * fails closed with no TypeScript fallback.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

/** Read-kind ids shared with the Rust read registry in `native_command_sql.rs`. */
export const INVENTORY_RD_LEDGER_SUPPLEMENT_ROWS = 'inventory_rd_ledger_supplement_rows';
export const INVENTORY_RD_LOT_BALANCE_SUPPLEMENT_ROWS = 'inventory_rd_lot_balance_supplement_rows';
export const INVENTORY_RD_LEDGER_SUPPLEMENT_ROW = 'inventory_rd_ledger_supplement_row';
export const INVENTORY_RD_LOT_SUPPLEMENT_ROW = 'inventory_rd_lot_supplement_row';
export const INVENTORY_RD_STOCK_SUPPLEMENT_ROW = 'inventory_rd_stock_supplement_row';
export const INVENTORY_RD_STOCK_COUNT_ROW = 'inventory_rd_stock_count_row';
export const INVENTORY_RD_COUNT_SOURCE_ROW = 'inventory_rd_count_source_row';
export const INVENTORY_RD_SERVICE_INITIAL_COUNT_ROW = 'inventory_rd_service_initial_count_row';
export const INVENTORY_RD_COUNT_STATUS = 'inventory_rd_count_status';
export const INVENTORY_RD_SERVICE_COUNT_PERSISTED = 'inventory_rd_service_count_persisted';
export const INVENTORY_RD_PURCHASE_REPLAY = 'inventory_rd_purchase_replay';
export const INVENTORY_RD_COMMAND_REPLAY = 'inventory_rd_command_replay';
export const INVENTORY_RD_LOT_BALANCE_VERSION = 'inventory_rd_lot_balance_version';
export const INVENTORY_RD_TRANSFER_STATUS = 'inventory_rd_transfer_status';
export const INVENTORY_RD_STOCK_COUNT_DELTAS = 'inventory_rd_stock_count_deltas';
export const INVENTORY_RD_ACTIVE_RESERVATIONS_TOTAL = 'inventory_rd_active_reservations_total';
export const INVENTORY_RD_LEDGER_MOVEMENT_AFTER = 'inventory_rd_ledger_movement_after';
export const INVENTORY_RD_ATTACHMENT_OPERATIONAL_TRANSFER = 'inventory_rd_attachment_operational_transfer';
export const INVENTORY_RD_TRANSIT_ATTACHMENT_DESCRIPTOR = 'inventory_rd_transit_attachment_descriptor';
export const INVENTORY_RD_ATTACHMENT_DESCRIPTOR_LANDED_COST = 'inventory_rd_attachment_descriptor_landed_cost';
export const INVENTORY_RD_ATTACHMENT_DESCRIPTOR_STOCK_COUNT = 'inventory_rd_attachment_descriptor_stock_count';
export const INVENTORY_RD_ATTACHMENT_DESCRIPTOR_TRANSFER = 'inventory_rd_attachment_descriptor_transfer';
export const INVENTORY_RD_ATTACHMENT_DESCRIPTOR_TRANSIT = 'inventory_rd_attachment_descriptor_transit';
export const INVENTORY_RD_ATTACHMENT_DESCRIPTOR_LOT = 'inventory_rd_attachment_descriptor_lot';
export const INVENTORY_RD_COMMERCE_ATTACHMENT_STOCK_IMAGE = 'inventory_rd_commerce_attachment_stock_image';
export const INVENTORY_RD_COUNT_ATTACHMENT_IMAGE = 'inventory_rd_count_attachment_image';
export const INVENTORY_RD_COUNT_ATTACHMENT_QUALITY_IMAGE = 'inventory_rd_count_attachment_quality_image';
export const INVENTORY_RD_ATTACHMENT_QUALITY_IMAGE = 'inventory_rd_attachment_quality_image';
export const INVENTORY_RD_ATTACHMENT_LOT_IMAGE = 'inventory_rd_attachment_lot_image';
export const INVENTORY_RD_ATTACHMENT_MANUFACTURING_COUNT_IMAGE = 'inventory_rd_attachment_manufacturing_count_image';
export const INVENTORY_RD_MANUFACTURING_COUNT_SOURCE_IMAGE = 'inventory_rd_manufacturing_count_source_image';
export const INVENTORY_RD_POS_COUNT_SOURCE_IMAGE = 'inventory_rd_pos_count_source_image';
export const INVENTORY_RD_INITIAL_ENTRY_INITIAL_HISTORY = 'inventory_rd_initial_entry_initial_history';
export const INVENTORY_RD_INITIAL_ENTRY_INITIAL_NEW = 'inventory_rd_initial_entry_initial_new';
export const INVENTORY_RD_INITIAL_ENTRY_MANUFACTURING_HISTORY = 'inventory_rd_initial_entry_manufacturing_history';
export const INVENTORY_RD_INITIAL_ENTRY_MANUFACTURING_NEW = 'inventory_rd_initial_entry_manufacturing_new';
export const INVENTORY_RD_INITIAL_ENTRY_POS_HISTORY = 'inventory_rd_initial_entry_pos_history';
export const INVENTORY_RD_INITIAL_ENTRY_POS_NEW = 'inventory_rd_initial_entry_pos_new';
export const INVENTORY_RD_INITIAL_ENTRY_SERVICE_HISTORY = 'inventory_rd_initial_entry_service_history';
export const INVENTORY_RD_INITIAL_ENTRY_SERVICE_NEW = 'inventory_rd_initial_entry_service_new';
export const INVENTORY_RD_COUNT_SCOPE_ALLOWED = 'inventory_rd_count_scope_allowed';
export const INVENTORY_RD_LANDED_COST_SCOPE_ALLOWED = 'inventory_rd_landed_cost_scope_allowed';
export const INVENTORY_RD_TRANSFER_SCOPE_ALLOWED = 'inventory_rd_transfer_scope_allowed';
export const INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_CURRENT = 'inventory_rd_count_history_probe_enforced_current';
export const INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_CURRENT = 'inventory_rd_count_history_probe_plain_current';
export const INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_STALE = 'inventory_rd_count_history_probe_enforced_stale';
export const INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_STALE = 'inventory_rd_count_history_probe_plain_stale';
export const INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_CURRENT = 'inventory_rd_count_history_list_enforced_current';
export const INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_CURRENT = 'inventory_rd_count_history_list_plain_current';
export const INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_STALE = 'inventory_rd_count_history_list_enforced_stale';
export const INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_STALE = 'inventory_rd_count_history_list_plain_stale';
export const INVENTORY_RD_COUNT_HISTORY_LIST_CONTEXTLESS = 'inventory_rd_count_history_list_contextless';
export const INVENTORY_RD_COUNT_INITIAL_DESTINATIONS = 'inventory_rd_count_initial_destinations';
export const INVENTORY_RD_TRANSIT_SCOPED = 'inventory_rd_transit_scoped';
export const INVENTORY_RD_TRANSIT_LIST = 'inventory_rd_transit_list';
export const INVENTORY_RD_TRANSIT_LINES = 'inventory_rd_transit_lines';
export const INVENTORY_RD_LANDED_ATTACHMENT_IMAGE = 'inventory_rd_landed_attachment_image';
export const INVENTORY_RD_LANDED_SOURCE = 'inventory_rd_landed_source';
export const INVENTORY_RD_QUALITY_COUNT_SOURCE = 'inventory_rd_quality_count_source';
export const INVENTORY_RD_QUALITY_PRODUCT_ENTRY = 'inventory_rd_quality_product_entry';
export const INVENTORY_RD_STOCK_HISTORY_EXISTS = 'inventory_rd_stock_history_exists';
export const INVENTORY_RD_COUNT_RECORD_EXISTS = 'inventory_rd_count_record_exists';
export const INVENTORY_GUARD_COUNT_FILE_QUALITY_SOURCE = 'inventory_guard_count_file_quality_source';
export const INVENTORY_GUARD_LANDED_ATTACHMENT_SOURCE = 'inventory_guard_landed_attachment_source';
export const INVENTORY_GUARD_COUNT_FILE_OWNER = 'inventory_guard_count_file_owner';
export const INVENTORY_GUARD_COUNT_AUTHORITY = 'inventory_guard_count_authority';
export const INVENTORY_GUARD_TRANSFER_AUTHORITY = 'inventory_guard_transfer_authority';
export const INVENTORY_GUARD_TRANSIT_AUTHORITY = 'inventory_guard_transit_authority';
export const INVENTORY_GUARD_COUNT_FILE_INITIAL_SOURCE_DEV = 'inventory_guard_count_file_initial_source_dev';
export const INVENTORY_GUARD_COUNT_FILE_INITIAL_SOURCE_PROD = 'inventory_guard_count_file_initial_source_prod';
export const INVENTORY_GUARD_COUNT_FILE_SERVICE_SOURCE_DEV = 'inventory_guard_count_file_service_source_dev';
export const INVENTORY_GUARD_COUNT_FILE_SERVICE_SOURCE_PROD = 'inventory_guard_count_file_service_source_prod';
export const INVENTORY_GUARD_COUNT_FILE_POS_SOURCE_DEV = 'inventory_guard_count_file_pos_source_dev';
export const INVENTORY_GUARD_COUNT_FILE_POS_SOURCE_PROD = 'inventory_guard_count_file_pos_source_prod';
export const INVENTORY_GUARD_COUNT_FILE_MANUFACTURING_SOURCE_DEV = 'inventory_guard_count_file_manufacturing_source_dev';
export const INVENTORY_GUARD_COUNT_FILE_MANUFACTURING_SOURCE_PROD = 'inventory_guard_count_file_manufacturing_source_prod';
const COUNT_FILE_SOURCE_GUARDS = {
  initial: [INVENTORY_GUARD_COUNT_FILE_INITIAL_SOURCE_DEV, INVENTORY_GUARD_COUNT_FILE_INITIAL_SOURCE_PROD],
  service: [INVENTORY_GUARD_COUNT_FILE_SERVICE_SOURCE_DEV, INVENTORY_GUARD_COUNT_FILE_SERVICE_SOURCE_PROD],
  pos: [INVENTORY_GUARD_COUNT_FILE_POS_SOURCE_DEV, INVENTORY_GUARD_COUNT_FILE_POS_SOURCE_PROD],
  manufacturing: [INVENTORY_GUARD_COUNT_FILE_MANUFACTURING_SOURCE_DEV, INVENTORY_GUARD_COUNT_FILE_MANUFACTURING_SOURCE_PROD],
} as const;
/** The original TS condition embeds `scheduledFeaturePredicate`, which emits
 * TRUE outside production and rollout SQL in production. Select the matching
 * owner plan so both environments keep their exact condition. */
export function countFileSourceGuardKind(source: keyof typeof COUNT_FILE_SOURCE_GUARDS, production = process.env.NODE_ENV === 'production') {
  return COUNT_FILE_SOURCE_GUARDS[source][production ? 1 : 0];
}
export const INVENTORY_LOCK_COMPANY_PACKAGE_GRANTS = 'inventory_lock_company_package_grants';
export const INVENTORY_LOCK_COUNT_SOURCE_RECEIPTS = 'inventory_lock_count_source_receipts';
export const INVENTORY_LOCK_COUNT_SOURCE_INVENTORY = 'inventory_lock_count_source_inventory';
export const INVENTORY_LOCK_COUNT_SOURCE_INVENTORY_LEDGER = 'inventory_lock_count_source_inventory_ledger';
export const INVENTORY_LOCK_ATTACHMENT_READ_SOURCES = 'inventory_lock_attachment_read_sources';
export const INVENTORY_LOCK_MANUFACTURING_PACKAGE_OBLIGATIONS = 'inventory_lock_manufacturing_package_obligations';
export const INVENTORY_LOCK_POS_PACKAGE_OBLIGATIONS = 'inventory_lock_pos_package_obligations';
export const INVENTORY_LOCK_SALES_PACKAGE_OBLIGATIONS = 'inventory_lock_sales_package_obligations';
export const INVENTORY_LOCK_SUPPLY_PACKAGE_OBLIGATIONS = 'inventory_lock_supply_package_obligations';
export const INVENTORY_LOCK_PMS_PACKAGE_OBLIGATIONS = 'inventory_lock_pms_package_obligations';
export const INVENTORY_LOCK_HOSPITALITY_STOCK = 'inventory_lock_hospitality_stock';
export const INVENTORY_LOCK_COUNT_ATTACHMENT_COUNT = 'inventory_lock_count_attachment_count';
export const INVENTORY_LOCK_TRANSFER_ATTACHMENT_TRANSFER = 'inventory_lock_transfer_attachment_transfer';
export const INVENTORY_LOCK_TRANSFER_ATTACHMENT_TRANSIT = 'inventory_lock_transfer_attachment_transit';
export const INVENTORY_LOCK_ASSIGNMENT_ROW = 'inventory_lock_assignment_row';
export const INVENTORY_RD_IN_TRANSIT_CURRENCY_TOTALS = 'inventory_rd_in_transit_currency_totals';
export const INVENTORY_RD_FULFILLMENT_LOT_ALLOCATION = 'inventory_rd_fulfillment_lot_allocation';
export const INVENTORY_RD_POS_STARTUP_INVENTORY_STATE = 'inventory_rd_pos_startup_inventory_state';
export const INVENTORY_RD_HOSPITALITY_ADDON_POS_RESTAURANT = 'inventory_rd_hospitality_addon_pos_restaurant';
export const INVENTORY_RD_HOSPITALITY_ADDON_POS_HOTEL = 'inventory_rd_hospitality_addon_pos_hotel';
export const INVENTORY_RD_HOSPITALITY_ADDON_PMS_MINIBAR = 'inventory_rd_hospitality_addon_pms_minibar';
export const INVENTORY_RD_POS_PACKAGE_RESERVATIONS = 'inventory_rd_pos_package_reservations';
export const INVENTORY_RD_POS_PACKAGE_FACTS = 'inventory_rd_pos_package_facts';
export const INVENTORY_RD_LANDED_ATTACHMENT_FILE_SCOPE = 'inventory_rd_landed_attachment_file_scope';
export const INVENTORY_RD_WORKFLOW_DOCUMENT_STOCK_COUNT = 'inventory_rd_workflow_document_stock_count';
export const INVENTORY_RD_WORKFLOW_DOCUMENT_TRANSFER = 'inventory_rd_workflow_document_transfer';
export const INVENTORY_RD_WORKFLOW_DOCUMENT_PAGE_STOCK_COUNT = 'inventory_rd_workflow_document_page_stock_count';
export const INVENTORY_RD_WORKFLOW_DOCUMENT_PAGE_TRANSFER = 'inventory_rd_workflow_document_page_transfer';
export const INVENTORY_RD_ORDER_RESERVATIONS_BY_LINE = 'inventory_rd_order_reservations_by_line';
export const INVENTORY_RD_LOT_BALANCE_BY_LOT_WAREHOUSE = 'inventory_rd_lot_balance_by_lot_warehouse';
export const INVENTORY_RD_TRANSIT_EVENTS_WITH_RESOLUTION = 'inventory_rd_transit_events_with_resolution';
export const INVENTORY_RD_POSTED_TRANSIT_TRANSFER = 'inventory_rd_posted_transit_transfer';
export const INVENTORY_RD_TRANSFER_BY_ID = 'inventory_rd_transfer_by_id';
export const INVENTORY_RD_TRANSIT_DISPATCH_LINES = 'inventory_rd_transit_dispatch_lines';
export const INVENTORY_RD_LANDED_COST_DETAIL_LINES = 'inventory_rd_landed_cost_detail_lines';
export const INVENTORY_RD_LANDED_COST_DETAIL_LOTS = 'inventory_rd_landed_cost_detail_lots';
export const INVENTORY_RD_LANDED_COST_DETAIL_EVENTS = 'inventory_rd_landed_cost_detail_events';
export const INVENTORY_RD_TRANSIT_DETAIL_LOTS = 'inventory_rd_transit_detail_lots';
export const INVENTORY_RD_SELECTABLE_TRANSIT_LOTS = 'inventory_rd_selectable_transit_lots';
export const INVENTORY_RD_COUNT_MARKED_EXISTS = 'inventory_rd_count_marked_exists';
export const INVENTORY_RD_INITIAL_COUNT_SOURCE_PROOF = 'inventory_rd_initial_count_source_proof';
export const INVENTORY_RD_POS_COUNT_SOURCE_PROOF = 'inventory_rd_pos_count_source_proof';
export const INVENTORY_RD_MANUFACTURING_COUNT_SOURCE_PROOF = 'inventory_rd_manufacturing_count_source_proof';
export const INVENTORY_RD_SERVICE_COUNT_SOURCE_PROOF = 'inventory_rd_service_count_source_proof';
export const INVENTORY_RD_COUNT_SCOPED = 'inventory_rd_count_scoped';
export const INVENTORY_RD_COUNT_LINES = 'inventory_rd_count_lines';
export const INVENTORY_RD_COUNT_DECISIONS = 'inventory_rd_count_decisions';
export const INVENTORY_RD_COMMERCE_STOCK_RESERVATIONS = 'inventory_rd_commerce_stock_reservations';
export const INVENTORY_RD_COMMERCE_LEDGER_HEAD = 'inventory_rd_commerce_ledger_head';
export const INVENTORY_RD_COMMERCE_ORDER_LINE_STOCK = 'inventory_rd_commerce_order_line_stock';
export const INVENTORY_RD_COMMERCE_ORDER_RESERVATIONS = 'inventory_rd_commerce_order_reservations';
export const INVENTORY_RD_COMMERCE_LOT_AVAILABILITY = 'inventory_rd_commerce_lot_availability';
export const INVENTORY_RD_COMMERCE_QUALITY_HOLD_LINES = 'inventory_rd_commerce_quality_hold_lines';
export const INVENTORY_GUARD_NO_LATER_LEDGER_MOVEMENT = 'inventory_guard_no_later_ledger_movement';
export const INVENTORY_GUARD_NO_LOT_BALANCE = 'inventory_guard_no_lot_balance';
export const INVENTORY_GUARD_LOT_BALANCE_TUPLE = 'inventory_guard_lot_balance_tuple';
export const INVENTORY_RD_TRANSFER_OPTION_LOTS = 'inventory_rd_transfer_option_lots';
export const INVENTORY_RD_TRANSFER_DETAIL_LINES = 'inventory_rd_transfer_detail_lines';
export const INVENTORY_RD_TRANSFER_DETAIL_ALLOCATIONS = 'inventory_rd_transfer_detail_allocations';
export const INVENTORY_RD_TRANSFER_DETAIL_DECISIONS = 'inventory_rd_transfer_detail_decisions';
export const INVENTORY_RD_EXECUTIVE_AVAILABLE_STOCK_POINT = 'inventory_rd_executive_available_stock_point';
export const INVENTORY_RD_EXECUTIVE_INVENTORY_SHORTAGE_POINT = 'inventory_rd_executive_inventory_shortage_point';
export const INVENTORY_RD_EXECUTIVE_STOCKED_LOCATION_POINT = 'inventory_rd_executive_stocked_location_point';
export const INVENTORY_RD_EXECUTIVE_INVENTORY_MOVEMENT_POINT = 'inventory_rd_executive_inventory_movement_point';
export const INVENTORY_RD_EXECUTIVE_AVAILABLE_STOCK_SEARCH = 'inventory_rd_executive_available_stock_search';
export const INVENTORY_RD_EXECUTIVE_INVENTORY_SHORTAGE_SEARCH = 'inventory_rd_executive_inventory_shortage_search';
export const INVENTORY_RD_EXECUTIVE_STOCKED_LOCATION_SEARCH = 'inventory_rd_executive_stocked_location_search';
export const INVENTORY_RD_EXECUTIVE_INVENTORY_MOVEMENT_SEARCH = 'inventory_rd_executive_inventory_movement_search';
export const INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_RETURNED = 'inventory_rd_commerce_return_allocations_returned';
export const INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_ORDER = 'inventory_rd_commerce_return_allocations_order';
export const INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_LINE = 'inventory_rd_commerce_return_allocations_line';
export const INVENTORY_RD_PRODUCTION_AVAILABLE_MATERIAL_LOTS = 'inventory_rd_production_available_material_lots';
export const INVENTORY_RD_TRANSFER_ATTACHMENT_IMAGE = 'inventory_rd_transfer_attachment_image';
export const INVENTORY_RD_TRANSIT_ATTACHMENT_IMAGE = 'inventory_rd_transit_attachment_image';
export const INVENTORY_RD_ATTACHMENT_IMAGE_STOCK_COUNT = 'inventory_rd_attachment_image_stock_count';
export const INVENTORY_RD_ATTACHMENT_IMAGE_LANDED_COST = 'inventory_rd_attachment_image_landed_cost';
export const INVENTORY_RD_ATTACHMENT_IMAGE_LOT = 'inventory_rd_attachment_image_lot';
export const INVENTORY_RD_ATTACHMENT_IMAGE_TRANSIT = 'inventory_rd_attachment_image_transit';
export const INVENTORY_RD_ATTACHMENT_IMAGE_TRANSFER = 'inventory_rd_attachment_image_transfer';
export const INVENTORY_RD_SCHEMA_READY_INITIAL = 'inventory_rd_schema_ready_initial';
export const INVENTORY_RD_SCHEMA_READY_MANUFACTURING = 'inventory_rd_schema_ready_manufacturing';
export const INVENTORY_RD_SCHEMA_READY_POS = 'inventory_rd_schema_ready_pos';
export const INVENTORY_RD_TRANSFER_PURCHASE_SOURCE = 'inventory_rd_transfer_purchase_source';
export const INVENTORY_RD_TRANSIT_PURCHASE_SOURCE = 'inventory_rd_transit_purchase_source';
export const INVENTORY_RD_RECORD_EXISTS_TRANSFER = 'inventory_rd_record_exists_transfer';
export const INVENTORY_RD_RECORD_EXISTS_TRANSIT = 'inventory_rd_record_exists_transit';
export const INVENTORY_RD_RECORD_EXISTS_LANDED_COST = 'inventory_rd_record_exists_landed_cost';
export const INVENTORY_RD_COMMERCE_LOT_RECORDS = 'inventory_rd_commerce_lot_records';
export const INVENTORY_GUARD_COMMERCE_ORDER_LINE_AVAILABLE = 'inventory_guard_commerce_order_line_available';
export const INVENTORY_GUARD_TRANSFER_FILE_OWNER = 'inventory_guard_transfer_file_owner';
export const INVENTORY_GUARD_TRANSIT_FILE_OWNER = 'inventory_guard_transit_file_owner';
export const INVENTORY_GUARD_ATTACHMENT_OWNER_COUNTS = 'inventory_guard_attachment_owner_counts';
export const INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSFERS = 'inventory_guard_attachment_owner_transfers';
export const INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSIT = 'inventory_guard_attachment_owner_transit';
export const INVENTORY_GUARD_ATTACHMENT_OWNER_LOTS = 'inventory_guard_attachment_owner_lots';
export const INVENTORY_GUARD_ATTACHMENT_OWNER_LANDED_COSTS = 'inventory_guard_attachment_owner_landed_costs';
export const INVENTORY_RD_SUPPLY_PACKAGE_OBLIGATIONS = 'inventory_rd_supply_package_obligations';
export const INVENTORY_RD_SALES_PACKAGE_OBLIGATIONS_SALES = 'inventory_rd_sales_package_obligations_sales';
export const INVENTORY_RD_SALES_PACKAGE_OBLIGATIONS_ECOMMERCE = 'inventory_rd_sales_package_obligations_ecommerce';
export const INVENTORY_RD_PMS_PACKAGE_OBLIGATIONS = 'inventory_rd_pms_package_obligations';
export const INVENTORY_RD_MANUFACTURING_PACKAGE_OBLIGATIONS = 'inventory_rd_manufacturing_package_obligations';
export const INVENTORY_RD_EXECUTIVE_METRIC_INVENTORY = 'inventory_rd_executive_metric_inventory';
export const INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_PRODUCT = 'inventory_rd_executive_metric_available_stock_product';
export const INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_WAREHOUSE = 'inventory_rd_executive_metric_available_stock_warehouse';
export const INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_DEFAULT = 'inventory_rd_executive_metric_available_stock_default';
export const INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_PRODUCT = 'inventory_rd_executive_metric_shortages_product';
export const INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_WAREHOUSE = 'inventory_rd_executive_metric_shortages_warehouse';
export const INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_DEFAULT = 'inventory_rd_executive_metric_shortages_default';
export const INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_MOVEMENT_TYPE = 'inventory_rd_executive_metric_movements_movement_type';
export const INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_WAREHOUSE = 'inventory_rd_executive_metric_movements_warehouse';
export const INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_UNIT = 'inventory_rd_executive_metric_movements_unit';
export const INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_DEFAULT = 'inventory_rd_executive_metric_movements_default';
export const INVENTORY_RD_CALENDAR_TRANSIT_PLAIN = 'inventory_rd_calendar_transit_plain';
export const INVENTORY_RD_CALENDAR_TRANSIT_ENFORCED = 'inventory_rd_calendar_transit_enforced';
export const INVENTORY_RD_ATTACHMENT_CURRENT_PLAIN = 'inventory_rd_attachment_current_plain';
export const INVENTORY_RD_ATTACHMENT_CURRENT_AUTHORITY = 'inventory_rd_attachment_current_authority';
export const INVENTORY_RD_ATTACHMENT_CURRENT_HR = 'inventory_rd_attachment_current_hr';
export const INVENTORY_RD_ATTACHMENT_CURRENT_AUTHORITY_HR = 'inventory_rd_attachment_current_authority_hr';

const unavailable = (): never => {
  throw new ApiError(503, 'INVENTORY_NATIVE_READ_UNAVAILABLE', 'The native Inventory read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_INVENTORY_CONFIG;
  if (!raw) return unavailable();
  let value: unknown;
  try { value = JSON.parse(raw); } catch { return unavailable(); }
  if (!record(value) || typeof value.privateBaseUrl !== 'string' || !Array.isArray(value.holdings)) return unavailable();
  if (typeof value.timeoutMs !== 'number' || !Number.isSafeInteger(value.timeoutMs) || value.timeoutMs < 250 || value.timeoutMs > 30_000) return unavailable();
  let base: URL;
  try { base = new URL(value.privateBaseUrl); } catch { return unavailable(); }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(base.hostname) || !base.port ||
    reservedPorts.has(port) || (port >= 3200 && port <= 3299) || base.username || base.password ||
    value.privateBaseUrl !== base.origin
  ) return unavailable();
  const holdings = value.holdings.map((item: unknown) => {
    if (!record(item) || typeof item.origin !== 'string' || typeof item.holdingSlug !== 'string' ||
        typeof item.holdingId !== 'string' || typeof item.companyId !== 'string') return unavailable();
    let origin: URL;
    try { origin = new URL(item.origin); } catch { return unavailable(); }
    if (origin.protocol !== 'https:' || item.origin !== origin.origin || origin.username || origin.password ||
        !/^[a-z0-9_-]{1,128}$/.test(item.holdingSlug)) return unavailable();
    return { origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId, companyId: item.companyId };
  });
  if (holdings.length < 1 || holdings.length > 64) return unavailable();
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings };
}

/** Plan one owner statement route in Rust and prepare it for the caller's open
 * unit. The kind selects the SQL; only routing-scoped values cross the wire.
 * Reads, guards and locks share this single prepare site. */
async function nativeInventoryStatements(
  route: 'command-plan' | 'guard-plan' | 'lock-plan',
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  context?: Readonly<{ operation?: string; key?: string }>,
): Promise<SqlStatement[]> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = context?.key ?? 'inv-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/inventory/${route}`, config.privateBaseUrl);
  let response: Response;
  try {
    response = await fetch(url, {
      method: 'POST',
      headers: {
        host: new URL(holding.origin).host,
        origin: holding.origin,
        'content-type': 'application/json',
        accept: 'application/json',
        'cache-control': 'no-cache',
        'idempotency-key': key,
        'x-erpx-context-company': holding.companyId,
      },
      body: JSON.stringify({ kind, values, now: Date.now(), ...(context?.operation ? { operation: context.operation } : {}) }),
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch { return unavailable(); }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    const payload = await response.json().catch((): unknown => null);
    const err = record(payload) ? (payload as { error?: { code?: string; message?: string } }).error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(response.status, err?.code ?? 'INVENTORY_NATIVE_READ_FAILED', err?.message ?? 'The native Inventory read was rejected.');
    }
    return unavailable();
  }
  const payload = await response.json().catch((): unknown => null);
  const statements = record(payload) ? (payload as { data?: { statements?: unknown } }).data?.statements : undefined;
  if (!Array.isArray(statements) || statements.length !== 1) return unavailable();
  return statements.map((statement: unknown) => {
    if (!record(statement) || typeof statement.sql !== 'string' || !Array.isArray(statement.values)) return unavailable();
    return nativeStatement(db, { sql: statement.sql, values: statement.values });
  });
}

/** Plan an owner read in Rust and run it on the caller's open unit. Pure read:
 * the kind selects the SQL; only routing-scoped values cross the wire. */
export async function nativeInventoryReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const results = await db.batch<T>(await nativeInventoryStatements('command-plan', kind, values, db));
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Plan a fixed caller-unit lock in Rust and prepare it for the caller's open
 * unit. The caller batches the returned statement, preserving lock order. */
export async function nativeInventoryLock(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlStatement[]> {
  if (!/^inventory_lock_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  return nativeInventoryStatements('lock-plan', kind, values, db);
}

/** Plan and run a fixed caller-unit command assertion on the caller's unit. */
export async function nativeInventoryGuardEffect<T>(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const results = await db.batch<T>(await nativeInventoryStatements('guard-plan', kind, values, db, { operation: step, key }));
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Owner-planned transaction-local assertion descriptor. The Rust guard route
 * returns the fixed `command_assertions` INSERT for the caller's key and step;
 * this descriptor executes it on the caller's already-open unit. */
export function nativeInventoryGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
): SqlStatement & { __nativeWrite: true; withContext(next: { companyId?: string; now?: number; db?: SqlDatabase }): SqlStatement } {
  const bound = [...values];
  const context: { companyId?: string; now?: number; db?: SqlDatabase } = {};
  const run = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const database = context.db;
    if (!database || !/^inventory_guard_[a-z0-9_]{1,100}$/.test(kind) || !/^[A-Za-z0-9:_.-]{8,180}$/.test(key) || !/^[A-Za-z0-9:_.-]{1,180}$/.test(step)) return unavailable();
    return nativeInventoryGuardEffect<Record<string, unknown>>(kind, key, step, bound, database);
  };
  const statement: SqlStatement & { __nativeWrite: true; withContext(next: { companyId?: string; now?: number; db?: SqlDatabase }): SqlStatement } = {
    __nativeWrite: true,
    withContext(next) { Object.assign(context, next); return statement; },
    bind(...extra: unknown[]) { bound.push(...extra); return statement; },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await run(); return null; },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> { return await run() as SqlResult<T>; },
    async run<T = Record<string, unknown>>(): Promise<SqlResult<T>> { return await run() as SqlResult<T>; },
    async raw<T = unknown[]>(): Promise<T[]> { await run(); return [] as T[]; },
  };
  return statement;
}

/** Planned owner read returning a single row. The retired TypeScript
 * `.first()` ran the same statement on the caller's unit and took `rows[0]`;
 * the native plan is executed the same way and the first row is returned (or
 * null), so the shape and fail-closed behavior are unchanged. */
export async function nativeInventoryReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativeInventoryReadAll<T>(kind, values, db);
  return result.results[0] ?? null;
}

/** Plan one owner read and return its exact SQL text and values without
 * executing it, for callers (executive metric source drilldowns) that must
 * hand the planned statement to a downstream reader. The plan is fetched
 * from the same owner route as `nativeInventoryReadAll`; capturing the
 * prepared text through a recording prepare keeps this append-only: the
 * caller's execution still goes through `executeNativeAll` on its own unit. */
export async function nativeInventoryReadPlan(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<Readonly<{ sql: string; values: readonly unknown[] }>> {
  void db;
  let capturedSql: string | undefined;
  let capturedValues: readonly unknown[] | undefined;
  const capture = {
    prepare(sql: string) {
      capturedSql = sql;
      const statement = {
        bind(...bound: unknown[]) { capturedValues = bound; return statement; },
      };
      return statement;
    },
  };
  await nativeInventoryStatements('command-plan', kind, values, capture as unknown as SqlDatabase);
  if (capturedSql === undefined) return unavailable();
  return { sql: capturedSql, values: capturedValues ?? [...values] };
}

/** Attachment version-step write kinds shared with the Rust write registry
 * in `native_command_sql.rs`. */
export const INVENTORY_WRITE_ATTACHMENT_VERSION_COUNTS = 'inventory_write_attachment_version_counts';
export const INVENTORY_WRITE_ATTACHMENT_VERSION_TRANSFERS = 'inventory_write_attachment_version_transfers';
export const INVENTORY_WRITE_ATTACHMENT_VERSION_TRANSIT = 'inventory_write_attachment_version_transit';
export const INVENTORY_WRITE_ATTACHMENT_VERSION_LOTS = 'inventory_write_attachment_version_lots';
export const INVENTORY_WRITE_ATTACHMENT_VERSION_LANDED_COSTS = 'inventory_write_attachment_version_landed_costs';

/** One owner-planned caller-unit write descriptor. Planning happens at
 * execution time (through the route's write branch) so a retained synchronous
 * attachment contract can still hand the descriptor to its native effect
 * runner on the caller's open unit; no SQL is composed here and row counts
 * stay unchecked exactly as the retired literal's batch semantics. */
export function nativeInventoryWriteStatement(
  db: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  if (!/^inventory_write_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  let context: { db?: SqlDatabase; key?: string; companyId?: string; now?: number } | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const [statement] = await nativeInventoryStatements('command-plan', kind, bound, context?.db ?? db);
    return statement!.run<Record<string, unknown>>();
  };
  const descriptor = {
    __nativeWrite: true as const,
    kind,
    withContext(next: { db?: SqlDatabase; key?: string; companyId?: string; now?: number }) { context = { ...context, ...next }; return descriptor; },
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
