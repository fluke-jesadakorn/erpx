import "server-only";
import {posFinanceRecordPaymentHeadSql} from "./read-tail-r45-finance-record-payment-head-sql";
import {nativePosLock} from "./native-pos-lock";
/** Closed retained identities, declared by POS. Source labels in Finance input
 * are not evidence that a journal/invoice belongs to a POS transaction. */
export const posFinanceRecordSources = {
  invoice: "SELECT company_id,invoice_id id FROM pos_sales WHERE invoice_id IS NOT NULL",
  journal: "SELECT company_id,journal_id id FROM pos_postings WHERE journal_id IS NOT NULL UNION SELECT company_id,journal_id FROM pos_settlements WHERE journal_id IS NOT NULL",
  payment: `${posFinanceRecordPaymentHeadSql()} FROM pos_payments WHERE finance_payment_id IS NOT NULL`,
} as const;

/** Query-free source leases for retained Finance document identities. */
export function posFinanceRecordSourceReadLocks(database:import("@erpx/platform-runtime-server/public/runtime/types").SqlDatabase){return nativePosLock("pos_lock_finance_record_sources",database);}

