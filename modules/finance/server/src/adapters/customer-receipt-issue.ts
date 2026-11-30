import { receiptIdByPaymentSql } from './finance-read-tail-r56-sql';
import { documentNumberSql } from './finance-read-tail-r39-sql';
type Row=Record<string,string|number|null>;
import "server-only";
import { createHash } from "node:crypto";

import { renderCustomerReceipt, type ReceiptSnapshot } from "@erpx/finance-server/domain/sales";

import type { WorkContext } from "@erpx/identity-access-server/public/authorization";

import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";

import { financeSalesCompanyName } from "@erpx/organization-server/public/finance-sales-company";
import { customerReceipt } from '@erpx/collaboration-server/public/native/native-customer-receipt';

export async function ensureCustomerReceipt(tx: SqlDatabase, actor: WorkContext, paymentId: string) {
  const existing = await tx.prepare(receiptIdByPaymentSql(' AND company_id=?')).bind(paymentId, actor.companyId).first<{ id: string }>(); if (existing) return existing;
  const payment = await tx.prepare("SELECT p.*,party.name customer_name,party.code customer_code FROM finance_payments p JOIN finance_journals j ON j.id=p.journal_id JOIN finance_parties party ON party.id=p.party_id WHERE p.id=? AND p.company_id=? AND p.kind='receipt' AND p.status='settled' AND j.status='posted' FOR UPDATE OF p").bind(paymentId, actor.companyId).first<Row>();
  if (!payment) return null;
  // A second transaction may have issued the receipt while this one waited for the payment lock.
  const afterLock = await tx.prepare(receiptIdByPaymentSql('')).bind(paymentId).first<{ id: string }>(); if (afterLock) return afterLock;
  const allocations = (await tx.prepare("SELECT i.id invoice_id,i.invoice_number,a.amount_minor FROM finance_allocations a JOIN finance_invoices i ON i.id=a.invoice_id WHERE a.payment_id=? AND a.company_id=? ORDER BY a.created_at,a.id").bind(paymentId, actor.companyId).all<Row>()).results;
  const number = await tx.prepare(documentNumberSql('RC')).bind(actor.companyId, payment.payment_date).first<string>("number");
  const snapshot: ReceiptSnapshot = { schema: "finance.customer-receipt.v1", documentNumber: number!, companyName: await financeSalesCompanyName(tx, actor.companyId), customerName: String(payment.customer_name), customerCode: String(payment.customer_code), date: String(payment.payment_date), currency: String(payment.currency), amountMinor: String(payment.amount_minor), paymentId, paymentVersion: Number(payment.version), bankReference: String(payment.payment_number), journalId: String(payment.journal_id), allocations: allocations.map(row => ({ invoiceId: String(row.invoice_id), invoiceNumber: String(row.invoice_number), amountMinor: String(row.amount_minor) })) };
  const html = renderCustomerReceipt(snapshot), id = `customer-receipt-${paymentId}`, hash = createHash("sha256").update(html).digest("hex");
  await customerReceipt(tx).issue({ id, companyId: actor.companyId, paymentId, number: number ?? "", paymentDate: String(payment.payment_date), currency: String(payment.currency), amountMinor: String(payment.amount_minor), snapshot: JSON.stringify(snapshot), html, hash, userId: actor.userId, now: Date.now() });
  return { id };
}
