import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { commerceFulfillmentGuardSql, commerceReturnsPointSql } from '../../../modules/commerce/server/src/adapters/guarded-source-dedupe-sql';

const root = resolve(import.meta.dirname ?? process.cwd(), '../../..');
const adapters = resolve(root, 'modules/commerce/server/src/adapters');
const src = resolve(root, 'modules/commerce/server/src');
const read = (file: string) => readFileSync(resolve(adapters, file), 'utf8');
const norm = (s: string) => s.replace(/\s+/g, ' ');
const sha = (s: string) => createHash('sha256').update(s, 'utf8').digest('hex');
const noop = () => read('native-owner-write.ts').match(/export const COMMERCE_OWNER_WRITE_NOOP_SQL = "([^"]+)";/)?.[1] ?? '';

const PENDING = 'order_id=? AND invoice_id IS NULL LIMIT 1';
const ECOM = 'id=? AND order_id=? AND version=?';
const R30 = 'id=? AND version=? AND invoice_id IS NULL';
const TAX_READ = 'id=? AND company_id=?';
const TAX_GUARD = 'id=? AND company_id=? AND version=?';
const CLOSE = "company_id=? AND status='approved' AND return_date<=?";
const REFUND = "invoice_id=? AND status IN ('requested','approved','posted')";

type Site = {
  id: string;
  file: string;
  before: string;
  after: string;
  call: string;
};

/** The retained r23 head renderers and their call sites. The receipt heads and
 * the posting-absence guard moved to mounted native command-plan kinds; the
 * cross-owner fulfillment/return heads and their projections stay in TS. */
const SITES: Site[] = [
  {
    id: 'f3-pending', file: 'workflow-flow-routing-facts.ts',
    before: `SELECT 1 FROM commerce_fulfillments WHERE ${PENDING}`,
    after: commerceFulfillmentGuardSql(PENDING),
    call: `nativeCommerceReadFirst<Record<string, unknown>>(RD_FLOW_FULFILLMENT_PENDING,[id],database)`,
  },
  {
    id: 'f3-ecommerce', file: 'ecommerce-sources.ts',
    before: `SELECT 1 FROM commerce_fulfillments WHERE ${ECOM}`,
    after: commerceFulfillmentGuardSql(ECOM),
    call: `nativeCommerceReadFirst<unknown>(RD_FULFILLMENT_CURRENT, [id, orderId, version], db)`,
  },
  {
    id: 'f3-commerce-rule30', file: 'commerce.ts',
    before: `EXISTS(SELECT 1 FROM commerce_fulfillments WHERE ${R30})`,
    after: `EXISTS(${commerceFulfillmentGuardSql(R30)})`,
    call: `nativeCommerceGuard(db, facts.key, facts.guardId, RD_GUARD_FULFILLMENT_INVOICE_ABSENT, facts.values)`,
  },
  {
    id: 'f2-tax-read', file: 'finance-tax-source-version.ts',
    before: `SELECT version FROM commerce_returns WHERE ${TAX_READ}`,
    after: commerceReturnsPointSql('version', TAX_READ),
    call: `nativeCommerceReadFirst<{version:number}>(RD_RETURN_VERSION_BY_COMPANY,[id,companyId],db)`,
  },
  {
    id: 'f2-tax-guard', file: 'finance-tax-source-version.ts',
    before: `EXISTS(SELECT 1 FROM commerce_returns WHERE ${TAX_GUARD})`,
    after: `EXISTS(${commerceReturnsPointSql('1', TAX_GUARD)})`,
    call: `nativeCommerceGuard(db,key,label,RD_GUARD_RETURN_VERSION,[id,companyId,version])`,
  },
  {
    id: 'f2-close-guard', file: 'finance-close-source.ts',
    before: `NOT EXISTS(SELECT 1 FROM commerce_returns WHERE ${CLOSE})`,
    after: `NOT EXISTS(${commerceReturnsPointSql('1', CLOSE)})`,
    call: `\`NOT EXISTS(\${commerceReturnsPointSql('1',"${CLOSE}")})\``,
  },
  {
    id: 'f2-close-count', file: 'finance-close-source.ts',
    before: `SELECT COUNT(*) FROM commerce_returns WHERE ${CLOSE}`,
    after: commerceReturnsPointSql('COUNT(*)', CLOSE),
    call: `pendingRefundCount:commerceReturnsPointSql('COUNT(*)',"${CLOSE}")`,
  },
  {
    id: 'f2-refund', file: 'finance-refund-source.ts',
    before: `SELECT 1 FROM commerce_returns WHERE ${REFUND}`,
    after: commerceReturnsPointSql('1', REFUND),
    call: `nativeCommerceReadFirst<Record<string, unknown>>(RD_BILLING_CORRECTION_EXTERNAL_CREDIT, [invoiceId], db)`,
  },
];

describe('Commerce read-tail r23 head-dedupe retirement', () => {
  test('all retained sites render byte-identically to the retired literals', () => {
    for (const site of SITES) {
      expect(site.after, site.id).toBe(site.before);
      expect(sha(site.after), site.id).toBe(sha(site.before));
      expect((site.after.match(/SELECT /g) ?? []).length, site.id).toBe(1);
    }
    expect(commerceReturnsPointSql('1', 'x')).not.toBe(commerceReturnsPointSql('version', 'x'));
  });

  test('every call site delegates with unchanged tails, columns and binds', () => {
    const byFile = new Map<string, Site[]>();
    for (const site of SITES) byFile.set(site.file, [...(byFile.get(site.file) ?? []), site]);
    for (const [file, sites] of byFile) {
      const text = read(file);
      for (const site of sites) {
        expect(norm(text), `${site.id} delegation`).toContain(norm(site.call));
        expect(text, `${site.id} retired literal`).not.toContain(site.before);
        expect(text, `${site.id} retired literal (quoted)`).not.toContain(`'${site.before}'`);
        expect(text, `${site.id} retired literal (quoted)`).not.toContain(`"${site.before}"`);
      }
    }
    expect(norm(read('finance-tax-source-version.ts'))).toContain(norm('nativeCommerceReadFirst<{version:number}>(RD_RETURN_VERSION_BY_COMPANY,[id,companyId],db)'));
    expect(norm(read('finance-tax-source-version.ts'))).toContain(norm('nativeCommerceGuard(db,key,label,RD_GUARD_RETURN_VERSION,[id,companyId,version])'));
    expect(norm(read('finance-close-source.ts'))).toContain(norm('[companyId,endDate]'));
    expect(norm(read('finance-refund-source.ts'))).toContain(norm('nativeCommerceReadFirst<Record<string, unknown>>(RD_BILLING_CORRECTION_EXTERNAL_CREDIT, [invoiceId], db)'));
    expect(norm(read('commerce.ts'))).toContain(norm('facts.values)'));
  });

  test('the posting receipts and absence guard are owned by the native registry', () => {
    const guards = read('guarded-source-dedupe-sql.ts');
    expect(guards).not.toContain('SELECT 1 FROM command_receipts');
    expect(guards).not.toContain('COMMERCE_RECEIPT_GUARD_SQL');
    expect(guards).not.toContain('COMMERCE_POSTING_RECEIPT_RECORD_GUARD_SQL');
    expect(guards).not.toContain('COMMERCE_MFG_INITIALIZED_GUARD_SQL');
    // Byte-parity authority retained for public/native_read.rs only.
    expect(guards).toContain('COMMERCE_POSTING_ABSENT_SQL');
    const plans = read('native_commerce_read_sql.rs');
    for (const kind of [
      'RD_POSTING_RECEIPT',
      'RD_POSTING_RECEIPT_RECORD',
      'RD_MFG_INITIALIZED_RECEIPT',
      'RD_COMMAND_RECEIPT',
      'RD_FLOW_ASSIGN_RECEIPT',
      'RD_GUARD_POSTING_ABSENT',
      'RD_POSTING_HISTORY_STATE',
    ]) {
      expect(plans, kind).toContain(`kind: ${kind},`);
    }
    for (const file of [
      'posting-setup.ts',
      'sales-goods-posting-setup.ts',
      'manufacturing-posting-setup.ts',
      'pos-posting-setup.ts',
      'manufacturing-existing-posting-setup.ts',
      'pos-startup-masters.ts',
      'manufacturing-initial-physical-stock-masters.ts',
      'purchase-boundary.ts',
      'workflow-purchases.ts',
    ]) {
      expect(read(file), `${file} receipt constant`).not.toMatch(/COMMERCE_(RECEIPT|MFG_INITIALIZED|POSTING_RECEIPT_RECORD)_GUARD_SQL/);
    }
  });

  test('one executable head per family; no residual inline literals', () => {
    let receipts = 0;
    let fulfillments = 0;
    let returns = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) {
          const text = readFileSync(p, 'utf8');
          receipts += (text.match(/SELECT 1 FROM command_receipts WHERE/g) ?? []).length;
          fulfillments += (text.match(/SELECT 1 FROM commerce_fulfillments WHERE/g) ?? []).length;
          returns += (text.match(/SELECT [^ ]* FROM commerce_returns WHERE/g) ?? []).length;
        }
      }
    };
    walk(src);
    expect(receipts).toBe(0);
    expect(fulfillments).toBe(1);
    expect(returns).toBe(7);
    const guards = read('guarded-source-dedupe-sql.ts');
    expect(guards.split('`SELECT 1 FROM commerce_fulfillments WHERE ${tail}`').length - 1).toBe(1);
    expect(guards.split('`SELECT ${columns} FROM commerce_returns WHERE ${tail}`').length - 1).toBe(1);
  });

  test('protected r18-r22 families, locks and native kinds stay untouched', () => {
    // Row locks stay inline in their owner call sites.
    expect(read('commerce.ts')).toContain("'SELECT id FROM commerce_returns WHERE id=? FOR UPDATE'");
    expect(read('commerce-goods-accounting.ts')).toContain('"SELECT id FROM commerce_fulfillments WHERE id=? FOR UPDATE"');
    // r18-r22 native kinds, order renderer and noop constant are unchanged.
    expect(read('native_commerce_read_sql.rs')).toContain('assert_eq!(STATEMENTS.len(), 119);');
    expect(read('read-tail-r21-dedupe-sql.ts')).toContain('`SELECT ${columns} FROM commerce_orders WHERE ${tail}`');
    expect(noop()).toBe('SELECT 1');
    expect(sha(noop())).toBe('e004ebd5b5532a4b85984a62f8ad48a81aa3460c1ca07701f386135d72cdecf5');
    expect(read('commerce.ts').split('db.prepare(COMMERCE_OWNER_WRITE_NOOP_SQL)').length - 1).toBe(17);
  });

  test('retirement:ts-statements pins the owner TypeScript SELECT KPI at 291 (before 337)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(src);
    expect(total).toBe(291);
  });
});
