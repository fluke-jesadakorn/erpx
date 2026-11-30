import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { createHash } from 'node:crypto';
import { procurementAttachmentReadOuterFrame } from '../../../modules/procurement/server/src/adapters/read-tail-r45';

const adapters = (name: string) => new URL(`../../../modules/procurement/server/src/adapters/${name}`, import.meta.url);
const src = (name: string) => readFileSync(adapters(name), 'utf8');
const count = (s: string, needle: string) => s.split(needle).length - 1;
const sha = (s: string) => createHash('sha256').update(s).digest('hex');

// Retired r55/RFQ attachment bytes, recorded from the BEFORE=75 source at HEAD
// 603aa6c7ac18a9e3016ec14bc8e28e8b4f5c9003. The exact statement now lives in
// the Rust owner registry (`RD_ATTACHMENT_RFQ_SOURCE_IMAGE`) and the caller
// plans it with `[id, companyId]` on its already-open unit.
const RFQ_STATEMENT_SEGMENTS = [
  "SELECT (jsonb_build_object('record',to_jsonb(r),",
  " 'lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_lines line WHERE line.rfq_id=r.id),",
  " 'offers',(SELECT jsonb_agg(to_jsonb(offer) ORDER BY offer.id) FROM procurement_rfq_offers offer WHERE offer.rfq_id=r.id),",
  " 'offerLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_offer_lines line JOIN procurement_rfq_offers offer ON offer.id=line.offer_id WHERE offer.rfq_id=r.id),",
  " 'events',(SELECT jsonb_agg(to_jsonb(event) ORDER BY event.id) FROM procurement_rfq_events event WHERE event.rfq_id=r.id),",
  " 'handoffs',(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.request_id,binding.order_id) FROM procurement_request_orders binding WHERE binding.rfq_id=r.id))))::text image,r.warehouse_id,ARRAY(SELECT product_id FROM procurement_rfq_lines WHERE rfq_id=r.id AND product_id IS NOT NULL) product_ids,ARRAY(SELECT supplier_id FROM procurement_rfq_offers WHERE rfq_id=r.id) supplier_ids,r.order_id,NULL::text invoice_id,ARRAY[]::text[] receipt_ids FROM procurement_rfqs r WHERE r.id=? AND r.company_id=?",
];

// The bill branch stays with the byte-identical r45 frame until its own native
// cut; this proves the shared renderer still owns exactly the same bytes.
const BILL_FRAME = 'SELECT BILL_IMAGE::text image,NULL::text warehouse_id,ARRAY[]::text[] product_ids,ARRAY[r.supplier_id] supplier_ids,r.order_id,r.invoice_id,ARRAY(SELECT fulfillment_id FROM procurement_bill_match_receipts WHERE match_id=r.id UNION SELECT r.fulfillment_id) receipt_ids FROM procurement_bill_matches r WHERE r.id=? AND r.company_id=?';

describe('Procurement read-tail r55 ARRAY heads now owned by the native RFQ attachment read', () => {
  test('the retired TS renderer is gone and the exact statement is recorded in Rust', () => {
    expect(readdirSync(new URL('../../../modules/procurement/server/src/adapters/', import.meta.url)).includes('read-tail-r55.ts')).toBe(false);
    const rust = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/native_read_sql.rs', import.meta.url),
      'utf8',
    );
    expect(rust).toContain('pub const RD_ATTACHMENT_RFQ_SOURCE_IMAGE');
    expect(rust).toContain('procurement_rd_attachment_rfq_source_image');
    for (const [index, segment] of RFQ_STATEMENT_SEGMENTS.entries())
      expect(rust).toContain(JSON.stringify(index < RFQ_STATEMENT_SEGMENTS.length - 1 ? segment + '\n' : segment));
    expect(rust).toContain('bind_count: 2');
  });

  test('attachment-read-sources plans the RFQ branch and keeps the bill branch frame', () => {
    const a = src('attachment-read-sources.ts');
    expect(a).toContain("import {nativeProcurementReadFirst,PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE} from './native-procurement-read';");
    expect(a).toContain('nativeProcurementReadFirst<Native>(PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE,[id,companyId],database)');
    expect(a).not.toContain('arraySelectBy');
    expect(a).not.toContain('read-tail-r55');
    expect(a).not.toContain('procurementCommandSourceImage');
    expect(a).not.toContain('ARRAY(SELECT product_id FROM procurement_rfq_lines');
    expect(a).not.toContain('ARRAY(SELECT supplier_id FROM procurement_rfq_offers');
    // The bill branch keeps its exact frame, binds, and ARRAY/UNION subquery.
    expect(count(a, '${procurementAttachmentReadOuterFrame(')).toBe(1);
    expect(count(a, '.bind(id,companyId)')).toBe(1);
    expect(a).toContain('ARRAY(SELECT fulfillment_id FROM procurement_bill_match_receipts WHERE match_id=r.id UNION SELECT r.fulfillment_id) receipt_ids');
    expect(a).toContain('jsonbAggBy("procurement_bill_match_lines"');
  });

  test('the surviving r45 frame renders the bill statement byte-identically', () => {
    expect(procurementAttachmentReadOuterFrame('procurement_bill_matches', 'BILL_IMAGE',
      'NULL::text warehouse_id',
      'ARRAY[]::text[] product_ids',
      'ARRAY[r.supplier_id] supplier_ids',
      'r.invoice_id',
      'ARRAY(SELECT fulfillment_id FROM procurement_bill_match_receipts WHERE match_id=r.id UNION SELECT r.fulfillment_id) receipt_ids',
    )).toBe(BILL_FRAME);
    expect(sha(src('read-tail-r45.ts'))).toBe('7e85a1f2555ab7d26ef18662380522a8db6d4f78cac5f5be0a27a9d1f3b120ec');
  });

  test('no write, lock or cross-owner source was touched', () => {
    expect(src('read-tail-r45.ts')).not.toMatch(/FOR\s+(UPDATE|SHARE)|LOCK\s+TABLE|INSERT\s+INTO|DELETE\s+FROM|UPDATE\s+\w+\s+SET/i);
    expect(src('purchases.ts')).toContain('FOR UPDATE');
    expect(src('bill-purchases.ts')).toContain('FOR SHARE OF f,o');
    expect(src('attachment-purchases.ts')).toContain('FOR SHARE');
    expect(src('package-obligations.ts')).toContain('LOCK TABLE procurement_rfqs,');
    expect(src('package-obligations.ts')).toContain('command_receipts IN SHARE MODE');
  });

  test('worktree SELECT count is 75 - 2 = 73', () => {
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
    expect(total).toBeLessThan(75);
    expect(total).toBe(73);
  });
});
