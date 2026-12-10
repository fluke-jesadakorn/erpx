import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import { executeNativeBatch, executeNativeRun, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import lockContract from './lock-plan-sources.json' with { type: 'json' };
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the mounted PMS `command-plan` read route.
 *
 * The axum owner plans the exact statement for a registered read kind; this
 * bridge emits no SQL, accepts no SQL from a caller, and executes the returned
 * statement on the caller's already-open unit so the read observes uncommitted
 * effects in the caller's serializable transaction. Read kinds carry no
 * receipt/audit/outbox ledger. Missing configuration or any configured failure
 * fails closed with no TypeScript fallback.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

/** Read-kind ids shared with the Rust read registry in `native_read_sql.rs`. */
export const PMS_RD_INVENTORY_COMMAND = 'pms_rd_inventory_command';
export const PMS_RD_BOOKING_CHANGE = 'pms_rd_booking_change';
export const PMS_RD_BOOKING_CHANGE_PENDING = 'pms_rd_booking_change_pending';
export const PMS_RD_BOOKING_PAYMENT = 'pms_rd_booking_payment';
export const PMS_RD_POSTING_CHARGE = 'pms_rd_posting_charge';
export const PMS_RD_POSTING_BY_RECORD = 'pms_rd_posting_by_record';
export const PMS_RD_CHARGE_CORRECTION_PENDING = 'pms_rd_charge_correction_pending';
export const PMS_RD_CHARGE_CORRECTION_PENDING_COUNT = 'pms_rd_charge_correction_pending_count';
export const PMS_RD_GUEST_COMMAND_RECORD = 'pms_rd_guest_command_record';
export const PMS_RD_DOCUMENT_SNAPSHOT = 'pms_rd_document_snapshot';
export const PMS_RD_PROPERTY_CONFIG = 'pms_rd_property_config';
export const PMS_RD_PENDING_HOTEL_TRANSFERS = 'pms_rd_pending_hotel_transfers';
export const PMS_RD_UNPOSTED_BOOKING_RECEIPTS = 'pms_rd_unposted_booking_receipts';
export const PMS_RD_UNPOSTED_COUNTER_RECEIPTS = 'pms_rd_unposted_counter_receipts';
export const PMS_RD_HOSPITALITY_SETUP_PROPERTIES = 'pms_rd_hospitality_setup_properties';
export const PMS_RD_ATTACHMENT_PROPERTY_IMAGE = 'pms_rd_attachment_property_image';
export const PMS_RD_ATTACHMENT_RECORD_IMAGE = 'pms_rd_attachment_record_image';
export const PMS_RD_POS_GUEST_HOTELS = 'pms_rd_pos_guest_hotels';
export const PMS_RD_POS_GUEST_CHOICES = 'pms_rd_pos_guest_choices';
/** Native successors of the owner-local `posStripePmsFacts` byte-identical
 * point reads: counter/booking payment existence checks. Fixed SQL with four
 * positional binds, no ledger/receipt/outbox and no lock/refund path; the
 * caller runs them on its already-open read unit. Dedicated refund-state and
 * FOR UPDATE reads stay in the caller's TypeScript unit. */
export const PMS_RD_POS_STRIPE_PAYMENT = 'pms_rd_pos_stripe_payment';
export const PMS_RD_POS_BOOKING_PAYMENT = 'pms_rd_pos_booking_payment';
/** Native successors of the owner-local `pms-stripe.ts` byte-identical plain
 * payment point reads. Fixed SQL with one/two positional binds, no
 * ledger/receipt/outbox and no lock/refund path; the caller runs them on its
 * already-open read unit. FOR UPDATE and refund-state reads stay in TS. */
export const PMS_RD_STRIPE_PAYMENT_BY_ID = 'pms_rd_stripe_payment_by_id';
export const PMS_RD_STRIPE_PAYMENT_BY_ID_COMPANY = 'pms_rd_stripe_payment_by_id_company';
export const PMS_RD_STRIPE_PAYMENT_PROPERTY = 'pms_rd_stripe_payment_property';
/** Native successors of the owner-local scoped-records command readers. The
 * retired template literals are expanded byte-identically in the Rust registry;
 * six/five/three/three positional binds and no lock, refund or ledger path. */
export const PMS_RD_STAY_COMMAND = 'pms_rd_stay_command';
export const PMS_RD_CASHIER_COMMAND = 'pms_rd_cashier_command';
export const PMS_RD_POS_COMMAND = 'pms_rd_pos_command';
export const PMS_RD_NIGHT_COMMAND = 'pms_rd_night_command';
/** Native successors of the owner-local `hotelSources` recursive-CTE read (eleven
 * positional binds) and the housekeeping command snapshot read (four positional
 * binds). Both are non-lock reads: the caller runs them on its already-open unit
 * with the same payload, so a caller holding the property `FOR UPDATE` observes
 * its own uncommitted state. The property lock read itself stays in the caller. */
export const PMS_RD_HOTEL_SOURCES = 'pms_rd_hotel_sources';
export const PMS_RD_HOUSEKEEPING_COMMAND = 'pms_rd_housekeeping_command';
/** Native successor of the owner-local `sectionRelatedRecords` section-list read. The
 * retired 17-token TypeScript template is expanded byte-identically in the Rust
 * registry with 29 positional binds; no ledger/receipt/outbox and no lock or refund
 * path. The caller runs it on its already-open unit. */
export const PMS_RD_SECTION_RELATED_RECORDS = 'pms_rd_section_related_records';
/** Native successor of the owner-local `pms/guest-document.ts` point read. Fixed
 * SQL with three positional binds, no ledger/receipt/outbox and no lock/refund
 * path; the guest booking document transaction runs it on its already-open unit. */
export const PMS_RD_GUEST_BOOKING_DOCUMENT = 'pms_rd_guest_booking_document';
/** Native successor of the owner-local `hotelMetrics` property-scope read. The
 * exact retained statement is planned in Rust with five positional binds; the
 * caller runs it on its already-open unit with the same Company/branch scope.
 * No TypeScript fallback and no money/KPI claim is made by this kind. */
export const PMS_RD_HOTEL_METRICS = 'pms_rd_hotel_metrics';
/** Native successors of the owner-local `pms-booking.ts` receipt point reads.
 * Fixed SQL with one/two positional binds, no ledger/receipt/outbox and no
 * lock/refund path; the caller runs them on its already-open booking unit. */
export const PMS_RD_BOOKING_RECEIPT_BY_KEY = 'pms_rd_booking_receipt_by_key';
export const PMS_RD_BOOKING_RECEIPT_BY_ATTEMPT = 'pms_rd_booking_receipt_by_attempt';
/** Native successors of the owner-local booking companion reads used when a
 * management token opens a reservation: guest-document list and pending
 * change-payment point read. Fixed SQL with three/one positional binds, no
 * ledger/receipt/outbox and no lock/refund path; caller runs them on its unit. */
export const PMS_RD_BOOKING_DOCUMENTS = 'pms_rd_booking_documents';
export const PMS_RD_CHANGE_PAYMENT_PENDING = 'pms_rd_change_payment_pending';
/** Native successors of the paired refund-allocation companion reads. Fixed
 * SQL with one positional bind each, no ledger/receipt/outbox and no
 * lock/refund decision; the caller runs them on its already-open unit. */
export const PMS_RD_BOOKING_ALLOCATIONS = 'pms_rd_booking_allocations';
export const PMS_RD_REFUND_REQUEST_ALLOCATIONS = 'pms_rd_refund_request_allocations';
/** Native successors of the owner-local `pms.ts` transfer/document companion
 * reads. Fixed SQL with two positional binds each, no ledger/receipt/outbox
 * and no lock/refund path; the caller runs them on its already-open unit. */
export const PMS_RD_TRANSFER_REQUESTS = 'pms_rd_transfer_requests';
export const PMS_RD_GUEST_DOCUMENTS = 'pms_rd_guest_documents';
/** Native successors of the owner-local `pms.ts` fixed allocation-existence
 * and pending-job list reads. Fixed SQL with two/four positional binds, no
 * ledger/receipt/outbox and no lock/refund path; caller runs them on its unit. */
export const PMS_RD_BOOKING_ALLOCATION_EXISTS = 'pms_rd_booking_allocation_exists';
export const PMS_RD_PENDING_JOBS = 'pms_rd_pending_jobs';
/** Native successors of the owner-local `pms-booking.ts` property-scope and
 * records-list reads, including their closed branch/search variants. Fixed
 * SQL with 2/3 and 1/3 positional binds, no ledger/receipt/outbox and no
 * lock/refund path; the caller runs them on its already-open booking unit. */
export const PMS_RD_BOOKING_PROPERTY_SCOPE = 'pms_rd_booking_property_scope';
export const PMS_RD_BOOKING_PROPERTY_SCOPE_BRANCH = 'pms_rd_booking_property_scope_branch';
export const PMS_RD_BOOKING_RECORDS = 'pms_rd_booking_records';
export const PMS_RD_BOOKING_RECORDS_SEARCH = 'pms_rd_booking_records_search';
/** Native successors of the owner-local `pms.ts` guest-account sum and
 * charge-correction reads (with the closed front-mode variant). Fixed SQL with
 * one/three and two positional binds, no ledger/receipt/outbox and no
 * lock/refund path; the caller runs them on its already-open unit. */
export const PMS_RD_GUEST_ACCOUNT_SUMS = 'pms_rd_guest_account_sums';
export const PMS_RD_CHARGE_CORRECTIONS = 'pms_rd_charge_corrections';
export const PMS_RD_CHARGE_CORRECTIONS_FRONT = 'pms_rd_charge_corrections_front';
/** Native successors of the retired r46 two-column point reads. Fixed SQL with
 * two/one/one positional binds, no ledger/receipt/outbox and no lock/refund
 * path; the caller runs them on its already-open unit. */
export const PMS_RD_BOOKING_TOKEN = 'pms_rd_booking_token';
export const PMS_RD_STRIPE_PAYMENT_KEY = 'pms_rd_stripe_payment_key';
export const PMS_RD_PROPERTY_SCOPE = 'pms_rd_property_scope';
/** Native successor of the owner-local hospitality day-control failed-counter
 * refund count. Fixed SQL with four positional binds, no ledger/receipt/outbox
 * and no lock path; caller runs it on its already-open unit. */
export const PMS_RD_FAILED_COUNTER_REFUNDS = 'pms_rd_failed_counter_refunds';
/** Native successors of the reservation-property probe and the rollout
 * setup-readiness probe. Fixed SQL with one positional bind each, no
 * ledger/receipt/outbox and no lock path; the caller runs them on its unit. */
export const PMS_RD_RESERVATION_PROPERTY = 'pms_rd_reservation_property';
export const PMS_RD_ROLLOUT_SETUP_READY = 'pms_rd_rollout_setup_ready';
/** Native successors of the paired attachment owner-fact reads used by the
 * Finance attachment boundary. Fixed SQL with two positional binds each, no
 * ledger/receipt/outbox and no lock path; caller runs them on its unit. */
export const PMS_RD_ATTACHMENT_OWNER_FACT = 'pms_rd_attachment_owner_fact';
export const PMS_RD_ATTACHMENT_PROPERTY_OWNER = 'pms_rd_attachment_property_owner';
/** Native successor of the owner-local `readPmsDashboard` records read. Fixed
 * SQL with four positional binds, no ledger/receipt/outbox and no lock path;
 * the caller runs it on its already-open unit. */
export const PMS_RD_DASHBOARD_RECORDS = 'pms_rd_dashboard_records';
/** Native successors of the owner-local record detail and choices reads.
 * Fixed SQL with three/seven positional binds, no ledger/receipt/outbox and
 * no lock path; the caller runs them on its already-open unit. */
export const PMS_RD_RECORD_DETAIL = 'pms_rd_record_detail';
export const PMS_RD_PMS_CHOICES = 'pms_rd_pms_choices';
export const PMS_RD_PMS_CHOICES_BLOCK = 'pms_rd_pms_choices_block';
/** Native successor of the owner-local `operationRelatedRecords` read. Fixed
 * SQL with five positional binds, no ledger/receipt/outbox and no lock path;
 * the caller runs it on its already-open unit. */
export const PMS_RD_OPERATION_RELATED_RECORDS = 'pms_rd_operation_related_records';
/** Native successors of the owner-local operations/section paged list reads.
 * Fixed SQL with sixteen/fifteen positional binds, no ledger/receipt/outbox
 * and no lock path; the caller runs them on its already-open unit. */
export const PMS_RD_OPERATIONS_PAGE = 'pms_rd_operations_page';
export const PMS_RD_SECTION_PAGE = 'pms_rd_section_page';
/** Native successors of the owner-local `pms.ts` import-balance and booking
 * payment probe reads. Fixed SQL with two/one positional binds, no
 * ledger/receipt/outbox and no lock/refund path; caller runs them on its unit. */
export const PMS_RD_IMPORT_BALANCES = 'pms_rd_import_balances';
export const PMS_RD_BOOKING_PAYMENT_PROBE_PROPERTY_PENDING = 'pms_rd_booking_payment_probe_property_pending';
export const PMS_RD_BOOKING_PAYMENT_PROBE_RESERVATION_PENDING = 'pms_rd_booking_payment_probe_reservation_pending';
export const PMS_RD_BOOKING_PAYMENT_PROBE_RESERVATION_CONFIRMED = 'pms_rd_booking_payment_probe_reservation_confirmed';
/** Native successor of the owner-local `readPmsReservationCommand` records
 * union. Fixed SQL with eight positional binds, no ledger/receipt/outbox and no
 * lock/refund path; caller runs it on its already-open unit. */
export const PMS_RD_RESERVATION_COMMAND_RECORDS = 'pms_rd_reservation_command_records';
/** Native successors of the owner-local booking-refund point/join reads. Fixed
 * SQL with one/two/three positional binds, no ledger/receipt/outbox and no
 * lock/refund decision; the caller runs them on its already-open unit. The four
 * FOR UPDATE reads stay inline in the caller's TypeScript unit. */
export const PMS_RD_REFUND_BY_ID = 'pms_rd_refund_by_id';
export const PMS_RD_REFUND_PROPERTY = 'pms_rd_refund_property';
export const PMS_RD_REFUND_RECEIPTS = 'pms_rd_refund_receipts';
export const PMS_RD_REFUND_PAYMENT = 'pms_rd_refund_payment';
export const PMS_RD_REFUND_PENDING = 'pms_rd_refund_pending';
export const PMS_RD_BOOKING_PAYMENT_BY_ID = 'pms_rd_booking_payment_by_id';
/** Native successors of the owner-local counter-payment pending/refund reads.
 * Fixed SQL with two/one positional binds, no ledger/receipt/outbox and no
 * lock/refund decision; the caller runs them on its already-open unit. */
export const PMS_RD_STRIPE_PENDING = 'pms_rd_stripe_pending';
export const PMS_RD_STRIPE_REFUNDS = 'pms_rd_stripe_refunds';
/** Native successor of the owner-local booking guest-email join read. Fixed
 * SQL with two positional binds, no ledger/receipt/outbox and no lock/refund
 * path; caller runs it on its already-open booking unit. */
export const PMS_RD_BOOKING_GUEST_EMAIL = 'pms_rd_booking_guest_email';
/** Native successor of the owner-local booking refund-brief join read. Fixed
 * SQL with one positional bind, no ledger/receipt/outbox and no lock/refund
 * decision; caller runs it on its already-open unit. */
export const PMS_RD_REFUND_BRIEF = 'pms_rd_refund_brief';
/** Native successor of the owner-local hospitality-rollout list read. Fixed SQL
 * with one positional bind, no ledger/receipt/outbox and no lock path; caller
 * runs it on its already-open unit. */
export const PMS_RD_ROLLOUT_LIST = 'pms_rd_rollout_list';
/** Native successors of the owner-local property-list reads, with the closed
 * branch predicate selected by the caller. Fixed SQL with one/two positional
 * binds, no ledger/receipt/outbox and no lock path; the caller runs them on its
 * already-open unit. */
export const PMS_RD_PROPERTY_LIST = 'pms_rd_property_list';
export const PMS_RD_PROPERTY_LIST_BRANCH = 'pms_rd_property_list_branch';
/** Native successor of the owner-local guest-account document list read. Fixed
 * SQL with three positional binds, no ledger/receipt/outbox and no lock path;
 * the caller runs it on its already-open unit. */
export const PMS_RD_DOCUMENTS = 'pms_rd_documents';
/** Native successor of the owner-local receipt-allocation credit read. Fixed
 * SQL with two positional binds, no ledger/receipt/outbox and no lock path;
 * the caller runs it on its already-open unit. */
export const PMS_RD_RECEIPT_ALLOCATION_CREDITS = 'pms_rd_receipt_allocation_credits';
/** Native successor of the owner-local pending booking-email list read. Fixed
 * SQL with one positional bind, no ledger/receipt/outbox and no lock path. */
export const PMS_RD_BOOKING_EMAILS = 'pms_rd_booking_emails';
/** Native successors of the owner-local property-scoped counter refund/payment
 * lists. Fixed SQL with one positional bind each, no ledger/receipt/outbox and
 * no lock path; the caller runs them on its already-open unit. */
export const PMS_RD_STRIPE_REFUNDS_PROPERTY = 'pms_rd_stripe_refunds_property';
export const PMS_RD_STRIPE_PAYMENTS_PROPERTY = 'pms_rd_stripe_payments_property';
/** Native successor of the owner-local property-scoped refund/receipt detail
 * join. Fixed SQL with two positional binds, no ledger/receipt/outbox and no
 * lock path; the caller runs it on its already-open unit. */
export const PMS_RD_REFUND_DETAIL_RECEIPTS = 'pms_rd_refund_detail_receipts';
/** Native successors of the owner-local booking payment drain lists. Fixed SQL
 * with two/zero positional binds, no ledger/receipt/outbox and no lock path;
 * the caller runs them on its already-open unit. */
export const PMS_RD_BOOKING_PAYMENT_PENDING = 'pms_rd_booking_payment_pending';
export const PMS_RD_BOOKING_PAYMENT_REFUNDS = 'pms_rd_booking_payment_refunds';
/** Native successor of the owner-local booking recovery match. Fixed SQL with
 * two positional binds, no ledger/receipt/outbox and no lock path. */
export const PMS_RD_BOOKING_RECORD_MATCH = 'pms_rd_booking_record_match';
/** Native successors of the owner-local closed allocation-refund projection.
 * Fixed SQL with one positional bind each, no ledger/receipt/outbox and no
 * lock/refund decision; the trailing ORDER BY is the only closed variant. */
export const PMS_RD_BOOKING_ALLOCATION_REFUND = 'pms_rd_booking_allocation_refund';
export const PMS_RD_BOOKING_ALLOCATION_REFUND_ORDERED = 'pms_rd_booking_allocation_refund_ordered';
/** Native successor of the owner-local counter refund queue. Fixed SQL with no
 * positional binds, no ledger/receipt/outbox and no lock path. */
export const PMS_RD_STRIPE_REFUND_QUEUE = 'pms_rd_stripe_refund_queue';
/** Native successors of the owner-local property point reads. Fixed SQL with
 * two/one positional binds, no ledger/receipt/outbox and no lock path. */
export const PMS_RD_PROPERTY_POINT = 'pms_rd_property_point';
export const PMS_RD_BOOKING_PROPERTY_POINT = 'pms_rd_booking_property_point';
/** Native successor of the owner-local transaction write-context guard. Fixed
 * zero-bind SELECT, no ledger/receipt/outbox and no lock path. */
export const PMS_RD_WRITE_CONTEXT = 'pms_rd_write_context';
/** Native successors of the remaining owner-local record/finance reads. Fixed
 * SQL with one/five/eight positional binds, no ledger/receipt/outbox and no
 * lock path; the caller runs them on its already-open unit. */
export const PMS_RD_ALL_RECORDS = 'pms_rd_all_records';
export const PMS_RD_CONFIGURATION_RECORDS = 'pms_rd_configuration_records';
export const PMS_RD_CALENDAR_RECORDS = 'pms_rd_calendar_records';
export const PMS_RD_FINANCE_LIABILITIES = 'pms_rd_finance_liabilities';
export const PMS_RD_FINANCE_TRANSFERS = 'pms_rd_finance_transfers';
export const PMS_RD_HOTEL_MONEY = 'pms_rd_hotel_money';
export const PMS_RD_FAILED_BOOKING_REFUNDS = 'pms_rd_failed_booking_refunds';
export const PMS_RD_CRM_ATTACHMENT_IMAGE = 'pms_rd_crm_attachment_image';
export const PMS_RD_PACKAGE_OBLIGATION_FACTS = 'pms_rd_package_obligation_facts';
export const PMS_RD_HANDOVER_SOURCE = 'pms_rd_handover_source';
export const PMS_RD_METRIC_HISTORY_ACCESS = 'pms_rd_metric_history_access';
/** Native successors of the remaining fixed booking/property/source reads.
 * Public booking hotel lists, refund detail, source point, purchase replay,
 * social purchase scope, addon package facts and executive night revenue are
 * fixed SQL with closed branch/package variants; no ledger, receipt or lock
 * path. The caller runs them on its already-open unit with the same binds. */
export const PMS_RD_PUBLIC_BOOKING_HOTELS = 'pms_rd_public_booking_hotels';
export const PMS_RD_PUBLIC_BOOKING_HOTELS_ENFORCED = 'pms_rd_public_booking_hotels_enforced';
export const PMS_RD_REFUND_DETAIL_BOOKING = 'pms_rd_refund_detail_booking';
export const PMS_RD_REFUND_DETAIL_COUNTER = 'pms_rd_refund_detail_counter';
export const PMS_RD_PMS_SOURCE = 'pms_rd_pms_source';
export const PMS_RD_PMS_SOURCE_ASSIGNMENT = 'pms_rd_pms_source_assignment';
export const PMS_RD_PROPERTY_PURCHASE_REPLAY_RESERVATION = 'pms_rd_property_purchase_replay_reservation';
export const PMS_RD_PROPERTY_PURCHASE_REPLAY_CHANGE = 'pms_rd_property_purchase_replay_change';
export const PMS_RD_COMMAND_RECEIPT = 'pms_rd_command_receipt';
export const PMS_RD_SOCIAL_PURCHASE_SOURCES = 'pms_rd_social_purchase_sources';
export const PMS_RD_SOCIAL_FINANCE_READ = 'pms_rd_social_finance_read';
export const PMS_RD_ADDON_PACKAGE_FACTS_POS = 'pms_rd_addon_package_facts_pos';
export const PMS_RD_ADDON_PACKAGE_FACTS_LINEN = 'pms_rd_addon_package_facts_linen';
export const PMS_RD_EXECUTIVE_NIGHT_ROOM_REVENUE = 'pms_rd_executive_night_room_revenue';
/** Dynamic owner reads whose closed SQL branches are planned from typed flags,
 * a runtime module list or the compiled release artifact. */
export const PMS_RD_ROLLOUT_ENABLED = 'pms_rd_rollout_enabled';
export const PMS_RD_ROLLOUT_ENABLED_MODULES = 'pms_rd_rollout_enabled_modules';
export const PMS_RD_ROLLOUT_ACTIVE = 'pms_rd_rollout_active';
export const PMS_RD_HOME_TASKS = 'pms_rd_home_tasks';
export const PMS_RD_HOME_TASK_COUNTS = 'pms_rd_home_task_counts';
export const PMS_RD_SOCIAL_SOURCE_RELEASE_NEW = 'pms_rd_social_source_release_new';
export const PMS_RD_SOCIAL_SOURCE_RELEASE_SETTLE = 'pms_rd_social_source_release_settle';
export const PMS_RD_SOCIAL_SOURCE_RELEASE_HISTORY = 'pms_rd_social_source_release_history';
export const PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_NEW = 'pms_rd_social_source_release_prod_new';
export const PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_SETTLE = 'pms_rd_social_source_release_prod_settle';
export const PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_HISTORY = 'pms_rd_social_source_release_prod_history';
export const PMS_RD_EXEC_METRIC_HOTEL_ROOMS = 'pms_rd_exec_metric_hotel_rooms';
export const PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY = 'pms_rd_exec_metric_hotel_occupancy';
export const PMS_RD_EXEC_METRIC_HOTEL_ADR = 'pms_rd_exec_metric_hotel_adr';
export const PMS_RD_EXEC_METRIC_HOTEL_REVPAR = 'pms_rd_exec_metric_hotel_revpar';
export const PMS_RD_EXEC_METRIC_HOTEL_GUEST_ACCOUNT_BALANCE = 'pms_rd_exec_metric_hotel_guest_account_balance';
export const PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS = 'pms_rd_exec_metric_hotel_night_audit_blockers';
export const PMS_RD_COMMAND_INVENTORY_LEDGER = 'pms_rd_command_inventory_ledger';
export const PMS_RD_COMMAND_FX_RATE = 'pms_rd_command_fx_rate';
export const PMS_RD_COMMAND_MARKETING_CAMPAIGN = 'pms_rd_command_marketing_campaign';
export const PMS_RD_COMMAND_MONEY_SNAPSHOT = 'pms_rd_command_money_snapshot';
/** Native successors of the owner-local `hotelOccupancyRows` executive evidence reads. Fixed SQL expanding the retired template byte-identically (occupancy head, currency/query/cursor/record closed variants); binds in retired order; no ledger/receipt/outbox and no lock path; the caller runs them on its already-open unit. Search variants are `.all()` and read variants are `.first()` in the caller, as before. */
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH = 'pms_rd_exec_evidence_hotel_occupancy_search';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH_QUERY = 'pms_rd_exec_evidence_hotel_occupancy_search_query';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH_CURSOR = 'pms_rd_exec_evidence_hotel_occupancy_search_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH_QUERY_CURSOR = 'pms_rd_exec_evidence_hotel_occupancy_search_query_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH_CURRENCY = 'pms_rd_exec_evidence_hotel_occupancy_search_currency';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH_CURRENCY_QUERY = 'pms_rd_exec_evidence_hotel_occupancy_search_currency_query';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH_CURRENCY_CURSOR = 'pms_rd_exec_evidence_hotel_occupancy_search_currency_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_SEARCH_CURRENCY_QUERY_CURSOR = 'pms_rd_exec_evidence_hotel_occupancy_search_currency_query_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_READ = 'pms_rd_exec_evidence_hotel_occupancy_read';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_OCCUPANCY_READ_CURRENCY = 'pms_rd_exec_evidence_hotel_occupancy_read_currency';
/** Native successors of the owner-local `hotelGuestAccountBalanceRows` executive evidence reads. Fixed SQL expanding the retired template byte-identically (finance journal/line projections inlined, query/cursor/record closed variants); binds in retired order; no ledger/receipt/outbox and no lock path; the caller runs them on its already-open unit. Search variants are `.all()` and the read variant is `.first()` in the caller, as before. */
export const PMS_RD_EXEC_EVIDENCE_HOTEL_GUEST_ACCOUNT_BALANCE_SEARCH = 'pms_rd_exec_evidence_hotel_guest_account_balance_search';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_GUEST_ACCOUNT_BALANCE_SEARCH_QUERY = 'pms_rd_exec_evidence_hotel_guest_account_balance_search_query';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_GUEST_ACCOUNT_BALANCE_SEARCH_CURSOR = 'pms_rd_exec_evidence_hotel_guest_account_balance_search_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_GUEST_ACCOUNT_BALANCE_SEARCH_QUERY_CURSOR = 'pms_rd_exec_evidence_hotel_guest_account_balance_search_query_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_GUEST_ACCOUNT_BALANCE_READ = 'pms_rd_exec_evidence_hotel_guest_account_balance_read';
/** Native successors of the owner-local `hotelNightAuditBlockerRows` executive evidence reads. Fixed SQL expanding the retired template byte-identically (query/cursor/record closed variants); binds in retired order; no ledger/receipt/outbox and no lock path; the caller runs them on its already-open unit. Search variants are `.all()` and the read variant is `.first()` in the caller, as before. */
export const PMS_RD_EXEC_EVIDENCE_HOTEL_NIGHT_AUDIT_BLOCKERS_SEARCH = 'pms_rd_exec_evidence_hotel_night_audit_blockers_search';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_NIGHT_AUDIT_BLOCKERS_SEARCH_QUERY = 'pms_rd_exec_evidence_hotel_night_audit_blockers_search_query';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_NIGHT_AUDIT_BLOCKERS_SEARCH_CURSOR = 'pms_rd_exec_evidence_hotel_night_audit_blockers_search_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_NIGHT_AUDIT_BLOCKERS_SEARCH_QUERY_CURSOR = 'pms_rd_exec_evidence_hotel_night_audit_blockers_search_query_cursor';
export const PMS_RD_EXEC_EVIDENCE_HOTEL_NIGHT_AUDIT_BLOCKERS_READ = 'pms_rd_exec_evidence_hotel_night_audit_blockers_read';

/** Native caller-unit guards for owner-local assertion conditions. The guard
 * condition is selected by the Rust allow-list and handed to the unchanged
 * Workflow assertion path on the caller's open unit. */
export const PMS_GUARD_ROLLOUT_VERSION = 'pms_guard_rollout_version';
export const PMS_GUARD_ATTACHMENT_RECORD_VERSION = 'pms_guard_attachment_record_version';
export const PMS_GUARD_ATTACHMENT_PROPERTY_VERSION = 'pms_guard_attachment_property_version';
export const PMS_GUARD_COLLABORATION_SOURCE = 'pms_guard_collaboration_source';
/** Fixed production feature-rollout guard condition (release module, no
 * engineering context, unbuilt artifact). Attestation- and built-artifact
 * shapes keep the retained TypeScript rendering in `feature-availability.ts`. */
export const PMS_GUARD_FEATURE_ROLLOUT = 'pms_guard_feature_rollout';
/** Dynamic production feature-guard conditions planned in
 * `native_read_dynamic.rs`: the built-artifact rollout condition (release
 * literal substituted from the same compiled artifact, engineering FALSE)
 * and the engineering-attestation conditions (release and isolated shapes),
 * whose renderer-computed predicate fragment is re-validated and
 * reconstructed identity-exact in Rust before use. Values carry
 * `[key, step, ...conditionBinds, fragment?]`; the planner returns the
 * plain assertion INSERT for the caller's open unit. */
export const PMS_GUARD_FEATURE_ROLLOUT_BUILT = 'pms_guard_feature_rollout_built';
export const PMS_GUARD_FEATURE_ROLLOUT_ENG = 'pms_guard_feature_rollout_eng';
export const PMS_GUARD_FEATURE_ISOLATED_ENG = 'pms_guard_feature_isolated_eng';

/** Sync bundled scheduled-feature fragment contract shared with the Rust
 * registry (`PMS_SCHEDULED_FEATURE_*` in `native_read_sql.rs`). The
 * synchronous `scheduledFeaturePredicate` consumers embed the rendered
 * fragment directly into their own SQL text, so no async plan call is
 * possible there; instead the PMS-owned fragment heads live here as data
 * with `{placeholder}` slots and callers validate their company expression,
 * module id and alias against the allow-list in `feature-availability.ts`
 * before filling. The Platform Administration-owned fragments (accepted
 * release predicate, engineering attestation predicate) are supplied as
 * typed fill values, never rebuilt here. */
export const PMS_SCHEDULED_FEATURE_CONTRACT = Object.freeze({
  exists: 'EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id={company} AND f.module_id=\'{module}\' AND {active})',
  engineeringWrap: '(SELECT ({accepted} OR {engineering}) FROM (SELECT {company}::text company_id) engineering_subject)',
  activeRollout: '(CASE WHEN {alias}.module_id=\'legal\' THEN {alias}.rollout_state IN (\'pilot\',\'available\') AND {legal} ELSE ({alias}.rollout_state=\'pilot\' OR ({alias}.rollout_state=\'available\' AND {prod})) END)',
});

/** Fill a bundled scheduled-feature fragment in a single pass so a fill
 * value containing placeholder-like text is never re-substituted. Every
 * slot in the template must be supplied; a leftover slot is a contract
 * breach and fails closed with the native-read unavailable error. */
export function fillScheduledFeatureFragment(template: string, fills: Readonly<Record<string, string>>): string {
  return template.replace(/\{([a-z]+)\}/g, (_slot, name: string) => {
    const value = fills[name];
    if (value === undefined) throw new ApiError(503, 'PMS_NATIVE_READ_UNAVAILABLE', 'The native PMS read service is unavailable.');
    return value;
  });
}

/** Fixed caller-unit lock kinds shared by the PMS lock-plan route and the
 * synchronous contract bridge used by cross-owner `batch([...])` consumers.
 * They carry no ledger and execute on the caller's already-open unit. */
export const PMS_LOCK_STRIPE_PAYMENT_BY_ID = 'pms_lock_stripe_payment_by_id';
export const PMS_LOCK_STRIPE_PAYMENT_BY_COMPANY = 'pms_lock_stripe_payment_by_company';
export const PMS_LOCK_BOOKING_PAYMENT_BY_ID = 'pms_lock_booking_payment_by_id';
export const PMS_LOCK_BOOKING_PAYMENT_PROPERTY = 'pms_lock_booking_payment_property';
export const PMS_LOCK_BOOKING_PAYMENT_STATUS = 'pms_lock_booking_payment_status';
export const PMS_LOCK_BOOKING_REFUND_REQUEST = 'pms_lock_booking_refund_request';
export const PMS_LOCK_BOOKING_CHANGE = 'pms_lock_booking_change';
export const PMS_LOCK_CHARGE_CORRECTION = 'pms_lock_charge_correction';
export const PMS_LOCK_TRANSFER_REQUEST = 'pms_lock_transfer_request';
export const PMS_LOCK_PROPERTY_ID = 'pms_lock_property_id';
export const PMS_LOCK_PROPERTY_POINT = 'pms_lock_property_point';
export const PMS_LOCK_PROPERTY_COMMAND = 'pms_lock_property_command';
export const PMS_LOCK_IMPORT_BATCH = 'pms_lock_import_batch';
export const PMS_LOCK_PROPERTY_KEY_SHARE = 'pms_lock_property_key_share';
export const PMS_LOCK_PROPERTY_DAY = 'pms_lock_property_day';
export const PMS_LOCK_PROVIDER_ASSIGNMENT = 'pms_lock_provider_assignment';
export const PMS_LOCK_SCHEDULED_FEATURE_SOURCES = 'pms_lock_scheduled_feature_sources';
export const PMS_LOCK_PACKAGE_OBLIGATION_SOURCES = 'pms_lock_package_obligation_sources';
export const PMS_LOCK_FEATURE_ROLLOUT = 'pms_lock_feature_rollout';
export const PMS_LOCK_ATTACHMENT_READ_SOURCES = 'pms_lock_attachment_read_sources';
export const PMS_LOCK_CRM_HOTEL_SOURCES = 'pms_lock_crm_hotel_sources';
export const PMS_LOCK_SOCIAL_SOURCES = 'pms_lock_social_sources';
export const PMS_LOCK_SOCIAL_ATTACHMENT_SOURCES = 'pms_lock_social_attachment_sources';
export const PMS_LOCK_FINANCE_RECORD_SOURCES = 'pms_lock_finance_record_sources';
export const PMS_LOCK_CRM_ATTACHMENT_SOURCES = 'pms_lock_crm_attachment_sources';

const unavailable = (): never => {
  throw new ApiError(503, 'PMS_NATIVE_READ_UNAVAILABLE', 'The native PMS read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const identifier = (v: unknown): v is string =>
  typeof v === 'string' && v.length > 0 && v.length <= 200 &&
  // eslint-disable-next-line no-control-regex
  !/[\u0000-\u001f/?#\\]/.test(v);
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_PMS_CONFIG;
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
        typeof item.holdingId !== 'string' || !identifier(item.holdingId) ||
        !/^[a-z0-9_-]+$/.test(item.holdingSlug)) return unavailable();
    let origin: URL;
    try { origin = new URL(item.origin); } catch { return unavailable(); }
    if (origin.protocol !== 'https:' || item.origin !== origin.origin || origin.username || origin.password) return unavailable();
    return { origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId };
  });
  if (holdings.length < 1 || holdings.length > 64) return unavailable();
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings };
}

type Planned = Readonly<{ sql: string; values: unknown[] }>;
/** Caller-unit context for the PMS guard descriptors. Execution runs directly
 * on `context.db` (required — there is no creation db and no inner Workflow
 * descriptor); `key` overrides the plan idempotency key. `companyId`, `now`
 * and `holdingId` are accepted for flush-contract uniformity but unused: the
 * plan route is Holding-scoped by configuration. */
type GuardContext = { holdingId?: string; db?: SqlDatabase; companyId?: string; key?: string; now?: number };
export type PmsGuard = SqlStatement & {
  readonly __nativeWrite: true;
  withContext(next: GuardContext): PmsGuard;
};

/** Plan an owner read or guard in Rust. Only the allow-listed kind and
 * routing-scoped values cross the wire; no SQL is accepted from a caller. */
async function plan(
  kind: string,
  values: readonly unknown[],
  operation?: string,
  suppliedKey?: string,
  route: 'command-plan' | 'lock-plan' = 'command-plan',
): Promise<Planned> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = suppliedKey ?? 'pms-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/pms/${route}`, config.privateBaseUrl);
  let response: Response;
  try {
    response = await nativeRequest(
      url,
      {
        method: 'POST',
        headers: {
          host: new URL(holding.origin).host,
          origin: holding.origin,
          'content-type': 'application/json',
          accept: 'application/json',
          'cache-control': 'no-cache',
          'idempotency-key': key,
        },
        body: JSON.stringify({ kind, values, ...(operation ? { operation } : {}) }),
      },
      config.timeoutMs,
    );
  } catch { return unavailable(); }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    const payload = await response.json().catch((): unknown => null);
    const err = record(payload) ? (payload as { error?: { code?: string; message?: string } }).error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(response.status, err?.code ?? 'PMS_NATIVE_READ_FAILED', err?.message ?? 'The native PMS read was rejected.');
    }
    return unavailable();
  }
  const payload = await response.json().catch((): unknown => null);
  const statements = record(payload) ? (payload as { data?: { statements?: unknown } }).data?.statements : undefined;
  if (!Array.isArray(statements) || statements.length !== 1) return unavailable();
  const statement = statements[0];
  if (!record(statement) || typeof statement.sql !== 'string' || !Array.isArray(statement.values)) return unavailable();
  return { sql: statement.sql, values: statement.values };
}

/** Plan an owner read in Rust and run it on the caller's open unit. Pure read:
 * the kind selects the SQL; only routing-scoped values cross the wire. */
export async function nativePmsReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await plan(kind, values);
  const results = await executeNativeBatch<T>(db, [planned]);
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Run a single-row owner read and return its first row (or null). */
export async function nativePmsReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativePmsReadAll<T>(kind, values, db);
  return result.results[0] ?? null;
}

/** Plan a fixed owner lock in Rust and prepare it for the caller's open unit.
 * The caller batches or runs the returned statements in order; the lock still
 * covers the caller's transaction. */
export async function nativePmsLock(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlStatement[]> {
  if (!/^pms_lock_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  return [nativeStatement(db, await plan(kind, values, undefined, undefined, 'lock-plan'))];
}

/** Plan and run a fixed owner lock with `.first()` semantics on the caller unit. */
export async function nativePmsLockFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const [statement] = await nativePmsLock(kind, values, db);
  return statement!.first<T>();
}

/** Plan and run a fixed owner lock with `.run()` semantics on the caller unit. */
export async function nativePmsLockRun<T = Record<string, unknown>>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const [statement] = await nativePmsLock(kind, values, db);
  return statement!.run<T>();
}

/** Prepare one allow-listed lock from the owner JSON contract synchronously.
 * Cross-owner callers batch these statements with their own; Rust binds the same
 * bytes through `PMS_LOCK_PLAN_SOURCES_JSON`, and no caller SQL is accepted. */
export function nativePmsLockStatement(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): SqlStatement {
  const sql = (lockContract as Readonly<Record<string, string>>)[kind];
  if (!sql || (sql.match(/\?/g) ?? []).length !== values.length) return unavailable();
  return nativeStatement(db, { sql, values });
}

/** Plan one owner guard condition and run its assertion insert on the caller's
 * open unit. The condition is selected by the Rust allow-list; this bridge
 * accepts no SQL from a caller and has no TypeScript fallback. */
export function nativePmsGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
): PmsGuard {
  const context: GuardContext = {};
  let bound = [...values];
  const run = async (): Promise<SqlResult> => {
    if (!context.db) return unavailable();
    return executeNativeRun(context.db, await plan(kind, bound, step, context.key ?? key));
  };
  const descriptor: PmsGuard = {
    __nativeWrite: true,
    withContext(next: GuardContext) { Object.assign(context, next); return descriptor; },
    bind(...extra: unknown[]) { bound = [...bound, ...extra]; return descriptor; },
    async run<T = Record<string, unknown>>() { return await run() as SqlResult<T>; },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await run(); return null; },
    async all<T = Record<string, unknown>>() { const result = await run(); return { ...result, results: [] as T[] }; },
    async raw<T = unknown[]>() { await run(); return [] as T[]; },
  };
  return descriptor;
}

const FEATURE_GUARD_KINDS = new Set([PMS_GUARD_FEATURE_ROLLOUT_BUILT, PMS_GUARD_FEATURE_ROLLOUT_ENG, PMS_GUARD_FEATURE_ISOLATED_ENG]);

/** Plan one dynamic feature guard in Rust and run its assertion insert on
 * the caller's open unit. The command id and step travel as the first two
 * planned values (the dynamic planner returns the plain INSERT); an
 * engineering fragment, when present, is the trailing value and is
 * re-validated/reconstructed by the Rust planner. This bridge accepts no
 * SQL from a caller and has no TypeScript fallback. */
export function nativePmsFeatureGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
): PmsGuard {
  if (!FEATURE_GUARD_KINDS.has(kind)) return unavailable();
  const context: GuardContext = {};
  let bound = [...values];
  const run = async (): Promise<SqlResult> => {
    if (!context.db) return unavailable();
    const effectiveKey = context.key ?? key;
    return executeNativeRun(context.db, await plan(kind, [effectiveKey, step, ...bound], step, effectiveKey));
  };
  const descriptor: PmsGuard = {
    __nativeWrite: true,
    withContext(next: GuardContext) { Object.assign(context, next); return descriptor; },
    bind(...extra: unknown[]) { bound = [...bound, ...extra]; return descriptor; },
    async run<T = Record<string, unknown>>() { return await run() as SqlResult<T>; },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await run(); return null; },
    async all<T = Record<string, unknown>>() { const result = await run(); return { ...result, results: [] as T[] }; },
    async raw<T = unknown[]>() { await run(); return [] as T[]; },
  };
  return descriptor;
}
