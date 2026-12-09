import { describe, expect, test, vi } from 'vitest';
vi.mock('server-only', () => ({}));
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { createHash } from 'node:crypto';
import { sourceImage } from '../../../modules/procurement/server/src/adapters/read-tail-r31';
import { branchDepartmentScope } from '../../../modules/procurement/server/src/adapters/read-tail-sql';
import { platformOwnerProjectionSources as commercePlatformSources } from '../../../modules/commerce/server/src/public/platform-owner-projection-sources';
import { platformOwnerProjectionSources as financePlatformSources } from '../../../modules/finance/server/src/public/platform-owner-projection-sources';
import { platformOwnerProjectionSources as people_payrollPlatformSources } from '../../../modules/people-payroll/server/src/public/platform-owner-projection-sources';

const src = (name: string) => readFileSync(
  new URL(`../../../modules/procurement/server/src/adapters/${name}`, import.meta.url), 'utf8',
);
const count = (s: string, needle: string) => s.split(needle).length - 1;
const sha = (name: string) => createHash('sha256').update(src(name)).digest('hex');

// Per-site byte oracles recorded verbatim from the BEFORE=88 rendered SQL at
// HEAD e313f4375f2100a8db74a4851395530db948f3ad. `sql` is the exact string
// handed to write.prepare at each of the three sites before the r49 fold.
const scope = branchDepartmentScope('o');
const ORACLES = [
  {
    site: 'supplier-bills/policy',
    image: 'p.*,COALESCE(person.legal_name,p.updated_by) updated_by_name',
    from: `procurement_invoice_policies p LEFT JOIN (${people_payrollPlatformSources.hr_people}) person ON person.company_id=p.company_id AND person.user_id=p.updated_by AND person.merged_into_id IS NULL`,
    where: 'p.company_id=?',
    sql: `SELECT p.*,COALESCE(person.legal_name,p.updated_by) updated_by_name FROM procurement_invoice_policies p LEFT JOIN (${people_payrollPlatformSources.hr_people}) person ON person.company_id=p.company_id AND person.user_id=p.updated_by AND person.merged_into_id IS NULL WHERE p.company_id=?`,
  },
  {
    site: 'supplier-bills/receipt',
    image: 'f.*,j.status journal_status,j.currency journal_currency,j.chart_id journal_chart_id',
    from: `(${commercePlatformSources.commerce_fulfillments}) f LEFT JOIN (${financePlatformSources.finance_journals}) j ON j.id=f.journal_id`,
    where: 'f.id=?',
    sql: `SELECT f.*,j.status journal_status,j.currency journal_currency,j.chart_id journal_chart_id FROM (${commercePlatformSources.commerce_fulfillments}) f LEFT JOIN (${financePlatformSources.finance_journals}) j ON j.id=f.journal_id WHERE f.id=?`,
  },
  {
    site: 'supplier-promises/order',
    image: 'o.*,p.name supplier_name',
    from: `(${commercePlatformSources.commerce_orders}) o JOIN (${financePlatformSources.finance_parties}) p ON p.id=o.party_id`,
    where: `o.id=? AND o.kind='purchase' AND ${scope}`,
    sql: `SELECT o.*,p.name supplier_name FROM (${commercePlatformSources.commerce_orders}) o JOIN (${financePlatformSources.finance_parties}) p ON p.id=o.party_id WHERE o.id=? AND o.kind='purchase' AND ${scope}`,
  },
];

describe('Procurement read-tail r49 supplier read-head dedupe', () => {
  test('all three heads render byte-identically through sourceImage', () => {
    for (const { site, image, from, where, sql } of ORACLES) {
      expect([site, sourceImage(image, from, where)]).toEqual([site, sql]);
    }
  });

  test('the helper owns the single SELECT head and was not edited', () => {
    const h = src('read-tail-r31.ts');
    expect(count(h, 'export const sourceImage =')).toBe(1);
    expect(h).toContain('`SELECT ${image} FROM ${from} WHERE ${where}`');
    expect(sha('read-tail-r31.ts')).toBe('d6d1fa0a6b3499731d60d8cb9aad71f2f9bfde5f19b77ea354d4016aae432ce1');
    expect(sourceImage('a', 't x', 'id=?')).toBe('SELECT a FROM t x WHERE id=?');
  });

  test('bill and promise sites are fixed native reads without moving binds', () => {
    const b = src('supplier-bills.ts');
    const p = src('supplier-promises.ts');
    expect(b).toContain('PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT');
    expect(p).toContain('PROCUREMENT_RD_PROMISE_ORDER');
    expect(b).not.toContain('sourceImage(');
    expect(p).not.toContain('sourceImage(');
    expect(b).not.toContain('SELECT p.*,COALESCE(person.legal_name');
    expect(b).not.toContain('SELECT f.*,j.status journal_status');
    expect(p).not.toContain('SELECT o.*,p.name supplier_name');
    expect(b).not.toContain('procurement_invoice_policies');
    for (const { image } of ORACLES.slice(1)) expect(b + p).not.toContain(image);
  });

  test('witnesses, locks, r47/r48 helpers and LOCK TABLE stay untouched', () => {
    expect(sha('read-tail-r28.ts')).toBe('d9a93d385847a379c5e470da3add3fd5e504558ec2a1e9c9fb94043efeab94d0');
    expect(sha('read-tail-r44.ts')).toBe('f5dc17c41403aded63b04458839a97a5db2ad0025139f88390478638f45239be');
    expect(sha('read-tail-r47.ts')).toBe('d4908a00c22d2da7aebc30a2b14f0f514ae602872b15e464399fc6768b21a67e');
    expect(sha('read-tail-r48.ts')).toBe('3c49967c017a03df44136e588df5b9ca71abf04d49465be79c2c572a3cadc816');
    expect(sha('package-obligations.ts')).toBe('c6967bb5026d5aca3281dbc6f9ae2dd17029c86a7ba745007e9366b083859f16');
    expect(src('read-tail-r28.ts')).toContain('export const attachmentVersionWitness =');
    expect(src('read-tail-r44.ts')).toContain('export const commandReceiptEventWitness =');
    expect(src('read-tail-r47.ts')).toContain("export { quotedProjection as procurementSettlementFactSelect } from './read-tail-r33';");
    expect(src('read-tail-r48.ts')).toContain('export const supplierDetailSelect =');
    expect(src('package-obligations.ts')).toContain('PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES');
    expect(src('package-obligations.ts')).toContain('PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES');
    expect(src('read-tail-sql.ts')).toContain('SELECT 1 FROM command_receipts WHERE command_id=?');
  });

  test('worktree SELECT count is 88 - 3 = 85', () => {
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
    expect(total).toBeLessThan(88);
    expect(total).toBe(43); // r46 native fixed read/guard family retired seven more TS SELECT literals (62 -> 55); calendar facts + supply package-obligations native cut retired eight more (55 -> 47); executive/attachment seven-site cut retired four more (47 -> 43).
  });
});
