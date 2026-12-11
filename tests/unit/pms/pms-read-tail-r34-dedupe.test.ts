import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';
import { PMS_NEEDS_RECEIPT_RECOVERY_SQL, pmsRefundPaymentJoinHeadSql } from '../../../modules/pms/server/src/adapters/pms-read-tail-r34-sql';

const dir = new URL('../../../modules/pms/server/src/', import.meta.url);
const src = (name: string) => readFile(new URL(name, dir), 'utf8');
const SHARED = 'adapters/pms-read-tail-r34-sql.ts';

const F = PMS_NEEDS_RECEIPT_RECOVERY_SQL;
const HEADS = {
  requestId: 'SELECT r.id FROM pms_booking_refund_requests r JOIN pms_booking_payments p ON p.id=r.payment_id',
  brief: 'SELECT r.id,r.amount_minor,r.state,r.reason FROM pms_booking_refund_requests r JOIN pms_booking_payments p ON p.id=r.payment_id',
  count: 'SELECT count(*) n FROM pms_booking_refund_requests r\n    JOIN pms_booking_payments p ON p.id=r.payment_id',
  detail: 'SELECT r.id,p.property_id,r.amount_minor,p.status,r.state refund_state,r.created_at,r.last_error,r.reason FROM pms_booking_refund_requests r JOIN pms_booking_payments p ON p.id=r.payment_id',
  detailReceipt: `SELECT r.id,p.property_id,r.amount_minor,p.status,r.state refund_state,r.created_at,r.last_error, ${F} FROM pms_booking_refund_requests r JOIN pms_booking_payments p ON p.id=r.payment_id`,
  property: 'SELECT r.id,p.property_id FROM pms_booking_refund_requests r JOIN pms_booking_payments p ON p.id=r.payment_id',
  fullReceipt: `SELECT r.id,p.id payment_id,p.property_id,r.amount_minor,p.status,r.state refund_state,r.last_error,r.reason,r.created_at, ${F} FROM pms_booking_refund_requests r JOIN pms_booking_payments p ON p.id=r.payment_id`,
} as const;

const SITES: { file: string; variant: keyof typeof HEADS; tail: string; full: string }[] = [
  { file: 'adapters/pos-stripe-facts.ts', variant: 'requestId', tail: ' WHERE r.provider_id=? AND p.company_id=? AND p.account_id=? AND p.livemode=?', full: `${HEADS.requestId} WHERE r.provider_id=? AND p.company_id=? AND p.account_id=? AND p.livemode=?` },
  { file: 'adapters/hospitality-day-controls.ts', variant: 'count', tail: " WHERE p.property_id=? AND p.company_id=?\n    AND (r.state='failed' OR (r.state IN ('approved','processing','requires_action') AND r.last_error IS NOT NULL))\n    AND to_char(to_timestamp(r.created_at/1000.0) AT TIME ZONE ?,'YYYY-MM-DD')<=?", full: `${HEADS.count} WHERE p.property_id=? AND p.company_id=?\n    AND (r.state='failed' OR (r.state IN ('approved','processing','requires_action') AND r.last_error IS NOT NULL))\n    AND to_char(to_timestamp(r.created_at/1000.0) AT TIME ZONE ?,'YYYY-MM-DD')<=?` },
  { file: 'adapters/pms/record-details.ts', variant: 'detail', tail: ' WHERE r.id=? AND p.company_id=?', full: `${HEADS.detail} WHERE r.id=? AND p.company_id=?` },
];

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}

describe('pms read-tail r34 refund/payment join-head dedupe', () => {
  it('declares the Rank 1 fragment once and the Rank 2 helper once', async () => {
    const shared = await src(SHARED);
    expect(shared.split('PMS_NEEDS_RECEIPT_RECOVERY_SQL').length - 1).toBe(3); // declaration + 2 receipt variants
    expect(shared.split('pmsRefundPaymentJoinHeadSql').length - 1).toBe(1);
  });

  it('generates byte-identical SQL for all seven closed head variants', () => {
    for (const [variant, want] of Object.entries(HEADS)) {
      expect(pmsRefundPaymentJoinHeadSql(variant as keyof typeof HEADS)).toBe(want);
    }
  });

  it('keeps the recovery fragment byte-identical at the retired receipt site', () => {
    const receipt = HEADS.detailReceipt;
    expect(receipt.split(F).length).toBe(2);
    expect(receipt).toContain(`, ${F} FROM pms_booking_refund_requests r`);
    expect(F.split('SELECT 1').length - 1).toBe(1);
  });

  it('recomposes the original full SQL at every site with caller-owned WHERE/ORDER/LIMIT', () => {
    for (const site of SITES) {
      expect(pmsRefundPaymentJoinHeadSql(site.variant) + site.tail).toBe(site.full);
    }
  });

  it('retires every refund join-head call site to native kinds except the requestId head', async () => {
    const pos = await src('adapters/pos-stripe-facts.ts');
    expect(pos).toContain("pmsRefundPaymentJoinHeadSql('requestId')");
    expect(pos).not.toContain(HEADS.requestId);
    const controls = await src('adapters/hospitality-day-controls.ts');
    expect(controls).not.toContain("pmsRefundPaymentJoinHeadSql('count')");
    expect(controls).toContain('PMS_RD_FAILED_BOOKING_REFUNDS');
    expect(controls).toContain('PMS_RD_FAILED_COUNTER_REFUNDS');
    expect(controls).not.toContain(HEADS.count);
    const details = await src('adapters/pms/record-details.ts');
    expect(details).not.toContain("pmsRefundPaymentJoinHeadSql('detail')");
    expect(details).toContain('PMS_RD_REFUND_DETAIL_BOOKING');
    expect(details).toContain('PMS_RD_REFUND_DETAIL_COUNTER');
    expect(details).not.toContain(HEADS.detail);
    const pms = await src('adapters/pms.ts');
    expect(pms).not.toContain("pmsRefundPaymentJoinHeadSql('detailReceipt')");
    expect(pms).toContain('PMS_RD_REFUND_DETAIL_RECEIPTS');
    expect(pms).not.toContain(HEADS.detailReceipt);
    const refunds = await src('adapters/pms-booking-refunds.ts');
    expect(refunds).not.toContain("pmsRefundPaymentJoinHeadSql('property')");
    expect(refunds).not.toContain("pmsRefundPaymentJoinHeadSql('fullReceipt')");
    expect(refunds).not.toContain('PMS_RD_REFUND_PROPERTY');
    expect(refunds).toContain('PMS_RD_REFUND_RECEIPTS');
    const booking = await src('adapters/pms-booking.ts');
    expect(booking).not.toContain("pmsRefundPaymentJoinHeadSql('brief')");
    expect(booking).toContain('PMS_RD_REFUND_BRIEF');
  });

  it('leaves locks in the Rust registry, r18-r33 fragments and the native read registry untouched', async () => {
    const shared = await src(SHARED);
    expect(shared).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|FOR\s+KEY\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    const stripe = await src('adapters/pms-stripe.ts');
    expect(stripe).toContain('nativePmsLockFirst<Payment>(PMS_LOCK_STRIPE_PAYMENT_BY_ID');
    expect(stripe).not.toContain('FOR UPDATE');
    const refunds = await src('adapters/pms-booking-refunds.ts');
    expect(refunds).toContain('nativePmsLockFirst<BookingPaymentRow>(PMS_LOCK_BOOKING_PAYMENT_PROPERTY');
    expect(refunds).not.toContain('FOR UPDATE');
    const registry = await src('adapters/native_read_sql.rs');
    expect(registry).toContain('SELECT * FROM pms_stripe_payments WHERE id=? FOR UPDATE');
    expect(registry).toContain('SELECT * FROM pms_booking_payments WHERE id=? AND property_id=? FOR UPDATE');
    expect(await src('adapters/native-pms-read.ts')).toContain('PMS_RD_CHARGE_CORRECTION_PENDING_COUNT');
    for (const n of [18, 19, 20, 21, 22, 24, 25, 26, 27, 29, 31, 33]) {
      expect((await src(`adapters/pms-read-tail-r${n}-sql.ts`)).length).toBeGreaterThan(0);
    }
  });

  it('lowers the pms owner SELECT KPI strictly below the r33 after=344 baseline', async () => {
    let spaced = 0, bare = 0;
    for (const file of await tsFiles(dir)) {
      const text = await readFile(file, 'utf8');
      spaced += text.split('SELECT ').length - 1;
      bare += text.split('SELECT').length - 1;
    }
    expect(spaced).toBe(116);
    expect(bare).toBe(117);
    expect(spaced).toBeLessThan(344);
  });
});
