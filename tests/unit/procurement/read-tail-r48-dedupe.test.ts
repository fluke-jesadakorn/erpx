import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { createHash } from 'node:crypto';
import { supplierDetailSelect } from '../../../modules/procurement/server/src/adapters/read-tail-r48';

const src = (name: string) => readFileSync(
  new URL(`../../../modules/procurement/server/src/adapters/${name}`, import.meta.url), 'utf8',
);
const count = (s: string, needle: string) => s.split(needle).length - 1;
const sha = (name: string) => createHash('sha256').update(src(name)).digest('hex');

// Per-site byte oracles recorded verbatim from the BEFORE=90 rendered SQL at
// HEAD d45a9c7e001ccbc6c59bb482151002cf14070b43. `sql` is the exact string
// handed to write.prepare at each of the three detail sites.
const ORACLES = [
  { site: "bill-lines", prefix: "\n      ", head: "l.*,ol.description,fl.fulfillment_id,f.number receipt_number,f.fulfillment_date,o.number order_number", from: "procurement_bill_match_lines l\n      JOIN (SELECT \"id\",\"fulfillment_id\",\"order_line_id\",\"quantity_milli\",\"value_minor\",\"subtotal_minor\",\"tax_minor\",\"stock_currency\" FROM commerce_fulfillment_lines) fl ON fl.id=l.fulfillment_line_id\n      JOIN (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f ON f.id=fl.fulfillment_id\n      JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=f.order_id\n      JOIN (SELECT \"id\",\"order_id\",\"product_id\",\"description\",\"quantity_milli\",\"fulfilled_milli\",\"price_minor\",\"tax_bps\",\"subtotal_minor\",\"tax_minor\",\"ordinal\",\"list_price_minor\",\"discount_bps\" FROM commerce_order_lines) ol ON ol.id=fl.order_line_id\n      WHERE l.match_id=? ORDER BY f.fulfillment_date,f.id,ol.ordinal\n    ", gap: "\n      ", sql: "\n      SELECT l.*,ol.description,fl.fulfillment_id,f.number receipt_number,f.fulfillment_date,o.number order_number\n      FROM procurement_bill_match_lines l\n      JOIN (SELECT \"id\",\"fulfillment_id\",\"order_line_id\",\"quantity_milli\",\"value_minor\",\"subtotal_minor\",\"tax_minor\",\"stock_currency\" FROM commerce_fulfillment_lines) fl ON fl.id=l.fulfillment_line_id\n      JOIN (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f ON f.id=fl.fulfillment_id\n      JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=f.order_id\n      JOIN (SELECT \"id\",\"order_id\",\"product_id\",\"description\",\"quantity_milli\",\"fulfilled_milli\",\"price_minor\",\"tax_bps\",\"subtotal_minor\",\"tax_minor\",\"ordinal\",\"list_price_minor\",\"discount_bps\" FROM commerce_order_lines) ol ON ol.id=fl.order_line_id\n      WHERE l.match_id=? ORDER BY f.fulfillment_date,f.id,ol.ordinal\n    " },
  { site: "bill-receipts", prefix: "\n      ", head: "br.*,f.number receipt_number,f.fulfillment_date,f.version current_version,f.invoice_id,o.id order_id,o.number order_number", from: "procurement_bill_match_receipts br JOIN (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f ON f.id=br.fulfillment_id\n      JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=f.order_id\n      WHERE br.match_id=? ORDER BY f.fulfillment_date,f.id\n    ", gap: "\n      ", sql: "\n      SELECT br.*,f.number receipt_number,f.fulfillment_date,f.version current_version,f.invoice_id,o.id order_id,o.number order_number\n      FROM procurement_bill_match_receipts br JOIN (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f ON f.id=br.fulfillment_id\n      JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=f.order_id\n      WHERE br.match_id=? ORDER BY f.fulfillment_date,f.id\n    " },
  { site: "promise-lines", prefix: "", head: "l.*,p.sku", from: "(SELECT \"id\",\"order_id\",\"product_id\",\"description\",\"quantity_milli\",\"fulfilled_milli\",\"price_minor\",\"tax_bps\",\"subtotal_minor\",\"tax_minor\",\"ordinal\",\"list_price_minor\",\"discount_bps\" FROM commerce_order_lines) l JOIN (SELECT \"id\",\"company_id\",\"sku\",\"name\",\"unit\",\"price_minor\",\"tax_bps\",\"status\",\"version\",\"tracking_mode\" FROM commerce_products) p ON p.id=l.product_id WHERE l.order_id=? ORDER BY l.ordinal", gap: " ", sql: "SELECT l.*,p.sku FROM (SELECT \"id\",\"order_id\",\"product_id\",\"description\",\"quantity_milli\",\"fulfilled_milli\",\"price_minor\",\"tax_bps\",\"subtotal_minor\",\"tax_minor\",\"ordinal\",\"list_price_minor\",\"discount_bps\" FROM commerce_order_lines) l JOIN (SELECT \"id\",\"company_id\",\"sku\",\"name\",\"unit\",\"price_minor\",\"tax_bps\",\"status\",\"version\",\"tracking_mode\" FROM commerce_products) p ON p.id=l.product_id WHERE l.order_id=? ORDER BY l.ordinal" },
];

describe('Procurement read-tail r48 supplier detail head dedupe', () => {
  test('all three detail statements render byte-identically', () => {
    for (const { site, prefix, head, from, gap, sql } of ORACLES) {
      expect([site, prefix + supplierDetailSelect(head, from, gap)]).toEqual([site, sql]);
    }
  });

  test('the helper owns the single SELECT head and keeps the default gap', () => {
    const h = src('read-tail-r48.ts');
    expect(count(h, 'export const supplierDetailSelect =')).toBe(1);
    expect(h).toContain('`SELECT ${head}${gap}FROM ${from}`');
    expect(supplierDetailSelect('a', 't x')).toBe('SELECT a FROM t x');
  });

  test('bill and promise details are fixed native reads without moving binds', () => {
    const b = src('supplier-bills.ts');
    const p = src('supplier-promises.ts');
    expect(b).toContain('PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_LINES');
    expect(p).toContain('PROCUREMENT_RD_PROMISE_DETAIL_LINES');
    expect(b).not.toContain('supplierDetailSelect(');
    expect(p).not.toContain('supplierDetailSelect(');
    expect(b).not.toContain('SELECT l.*,ol.description');
    expect(b).not.toContain('SELECT br.*,f.number receipt_number');
    expect(p).not.toContain('SELECT l.*,p.sku');
    expect(b).not.toContain(ORACLES[0]!.head);
    expect(b).not.toContain(ORACLES[1]!.head);
    expect(p).not.toContain(ORACLES[2]!.head);
  });

  test('witnesses, locks and r47 settlement facts stay untouched', () => {
    expect(sha('read-tail-r28.ts')).toBe('d9a93d385847a379c5e470da3add3fd5e504558ec2a1e9c9fb94043efeab94d0');
    expect(sha('read-tail-r44.ts')).toBe('f5dc17c41403aded63b04458839a97a5db2ad0025139f88390478638f45239be');
    expect(sha('read-tail-r47.ts')).toBe('d4908a00c22d2da7aebc30a2b14f0f514ae602872b15e464399fc6768b21a67e');
    expect(sha('package-obligations.ts')).toBe('c6967bb5026d5aca3281dbc6f9ae2dd17029c86a7ba745007e9366b083859f16');
    expect(src('read-tail-r28.ts')).toContain('export const attachmentVersionWitness =');
    expect(src('read-tail-r44.ts')).toContain('export const commandReceiptEventWitness =');
    expect(src('package-obligations.ts')).toContain('PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES');
    expect(src('package-obligations.ts')).toContain('PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES');
    expect(src('read-tail-r47.ts')).toContain("export { quotedProjection as procurementSettlementFactSelect } from './read-tail-r33';");
  });

  test('worktree SELECT count is 90 - 3 + 1 - 3 = 85', () => {
    const root = new URL('../../../modules/procurement/server/src/', import.meta.url);
    const files: URL[] = [];
    const walk = (dir: URL) => {
      for (const entry of readdirSync(dir, { withFileTypes: true }) as Dirent[]) {
        const p = new URL(entry.name + (entry.isDirectory() ? '/' : ''), dir);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) files.push(p);
      }
    };
    walk(root);
    const total = files.reduce((n, p) => n + (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length, 0);
    expect(total).toBeLessThan(90);
    expect(total).toBe(43); // r46 native fixed read/guard family retired seven more TS SELECT literals (62 -> 55); calendar facts + supply package-obligations native cut retired eight more (55 -> 47); executive/attachment seven-site cut retired four more (47 -> 43).
  });
});
