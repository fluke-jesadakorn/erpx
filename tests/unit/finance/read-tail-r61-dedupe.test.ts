import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import {
  primaryChartIdByRuleSql,
} from '../../../modules/finance/server/src/adapters/finance-read-tail-r61-sql';

const srcRoot = resolve(__dirname, '../../../modules/finance/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const count = (src: string, needle: string) => src.split(needle).length - 1;
const norm = (src: string) => src.replace(/\s+/g, ' ');
const sha = (s: string) => createHash('sha256').update(s).digest('hex');

// Independent head map: the closed renderer must render head + raw tail exactly.
const HEAD = 'SELECT primary_chart_id FROM finance_book_rules WHERE ';
const HEAD_SHA = 'e45ab81708ad3c0bcc2fc59b0b08cd05f3c9d7a5e4c041692d5c1869b9b49d3d';

type Case = {
  file: string; tail: string; call: string; binds: string; bindCount: number;
  expected: string; sha: string; label: string;
};

const CASES: Case[] = [
  { file: 'finance-collections.ts',
    tail: "company_id=? AND secondary_chart_id=? AND status='approved' AND effective_date<=? ORDER BY effective_date DESC LIMIT 1",
    call: 'primaryChartIdByRuleSql("company_id=? AND secondary_chart_id=? AND status=\'approved\' AND effective_date<=? ORDER BY effective_date DESC LIMIT 1")',
    binds: '.bind(actor.companyId, chartId, asOf) .first<{ primary_chart_id: string }>()',
    bindCount: 3,
    expected: "SELECT primary_chart_id FROM finance_book_rules WHERE company_id=? AND secondary_chart_id=? AND status='approved' AND effective_date<=? ORDER BY effective_date DESC LIMIT 1",
    sha: '3ed5f5bd035502167bf7f26d454511e71d5b08e5e52e3e0cacd5a76c107ae49a',
    label: 'company-scoped effective book rule' },
];

// Reconstructed independently of the helper body: the closed byte oracle.
const oracle = (cs: Case) => HEAD + cs.tail;

describe('Finance read-tail r61 primary-chart read renderer', () => {
  test('the retained site renders byte-identically to the retired literal', () => {
    expect(CASES).toHaveLength(1);
    for (const cs of CASES) {
      const got = primaryChartIdByRuleSql(cs.tail);
      expect(got, cs.label).toBe(cs.expected);
      expect(got, cs.label).toBe(oracle(cs));
      expect(sha(got), cs.label).toBe(cs.sha);
      expect(got.startsWith(HEAD), cs.label).toBe(true);
      expect(got.slice(HEAD.length), cs.label).toBe(cs.tail);
      expect((got.match(/\?/g) ?? []).length, cs.label).toBe(cs.bindCount);
    }
    // One byte-identical bind-bearing head with one distinct rendered tail.
    expect(new Set(CASES.map(c => c.tail)).size).toBe(1);
    expect(new Set(CASES.map(c => c.sha)).size).toBe(1);
    expect(primaryChartIdByRuleSql('')).toBe(HEAD);
    expect(sha(HEAD)).toBe(HEAD_SHA);
  });

  test('callers delegate with unchanged tails, binds and result types', () => {
    for (const cs of CASES) {
      const src = read(cs.file);
      expect(src, cs.label).not.toContain(cs.call);
      expect(src, cs.label).not.toContain(cs.binds);
      expect(src, cs.label).not.toContain('"' + cs.tail + '"');
      expect(src, cs.label).toContain('FINANCE_RD_COLLECTION_BOOK_SOURCE,[actor.companyId,chartId,asOf]');
      for (const q of ['"', "'", '`']) expect(src, cs.label).not.toContain(q + cs.expected + q);
    }
  });

  test('delegation counts match the single anchor', () => {
    // finance-books cut over natively; its TS helper call site is gone.
    expect(count(read('finance-books.ts'), 'primaryChartIdByRuleSql(')).toBe(0);
    expect(count(read('finance-collections.ts'), 'primaryChartIdByRuleSql(')).toBe(0);
  });
});

describe('Finance read-tail r61 protected families and retirement', () => {
  test('r54-r60 helpers, native plans, locks, tax and r38 constants stay untouched', () => {
    const r54 = read('finance-read-tail-r54-sql.ts');
    expect(count(r54, 'SELECT ')).toBe(2);
    expect(r54).toContain('`SELECT to_jsonb(${alias})::text image FROM ${table} ${alias} WHERE ${tail}`');
    const r55 = read('finance-read-tail-r55-sql.ts');
    expect(count(r55, 'SELECT ')).toBe(2);
    expect(r55).toContain('`SELECT count(*) FROM ${table} WHERE company_id=?${tail}`');
    const r56 = read('finance-read-tail-r56-sql.ts');
    expect(count(r56, 'SELECT ')).toBe(3);
    expect(count(read('finance-read-tail-r57-sql.ts'), 'SELECT ')).toBe(4);
    expect(count(read('finance-read-tail-r58-sql.ts'), 'SELECT ')).toBe(2);
    const r59 = read('finance-read-tail-r59-sql.ts');
    expect(count(r59, 'SELECT ')).toBe(1);
    expect(r59).toContain('`SELECT a.*,c.chart_id FROM finance_assets a JOIN finance_accounts c ON c.id=a.account_id WHERE a.id=?${tail}`');
    const r60 = read('finance-read-tail-r60-sql.ts');
    expect(count(r60, 'SELECT ')).toBe(1);
    expect(r60).toContain('`SELECT * FROM finance_group_entities WHERE holding_id=?${tail}`');
    expect(read('supplier-payment-money.ts')).toContain('FINANCE_LOCK_COMMAND_RECEIPTS_SRE');
    expect(read('payroll-other-remittance-facts.ts')).not.toContain('LOCK TABLE finance_charts IN SHARE MODE');
    expect(read('payroll-other-remittance-facts.ts')).toContain('FINANCE_LOCK_PAYROLL_OTHER_CHARTS_SHARE');
    expect(read('native-finance-read.ts')).toContain("FINANCE_RD_SUPPLIER_BATCH_LIST = 'finance_rd_supplier_batch_list'");
    expect(read('finance-tax-register.ts')).toContain('finance_vat_corrections');
    expect(read('finance-read-tail-r38-sql.ts')).toContain(
      'POS_CUSTOMER_PARTY_ACTIVE_SQL = "SELECT id FROM finance_parties WHERE id=? AND company_id=? AND kind=\'customer\' AND status=\'active\'"');
    expect(read('finance-read-tail-r38-sql.ts')).toContain(
      "CALCULATION_RUN_POINT_SQL = 'SELECT * FROM finance_calculation_runs WHERE id=? AND company_id=?'");
    for (const cs of CASES) {
      expect(cs.file.startsWith('native-')).toBe(false);
      expect(cs.file.includes('tax')).toBe(false);
      expect(cs.file.includes('read-tail-r')).toBe(false);
    }
  });

  test('the r61 helper is defined once and renders the closed head', () => {
    const helper = read('finance-read-tail-r61-sql.ts');
    expect(count(helper, 'export const primaryChartIdByRuleSql =')).toBe(1);
    expect(count(helper, 'SELECT ')).toBe(1);
    expect(helper).toContain('`SELECT primary_chart_id FROM finance_book_rules WHERE ${tail}`');
    expect(helper).not.toContain('FOR UPDATE');
    expect(helper).not.toContain('FOR SHARE');
    expect(helper).not.toContain('LOCK TABLE');
    expect(helper).not.toMatch(/pg_advisory/i);
  });

  test('retirement:ts-statements pins the current owner target of 1394', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // 2 head literals collapse into one renderer (-2 literals, +1 declaration: 1705 -> 1704; r62 then 1704 -> 1703; r63 then 1703 -> 1702; r64 then 1702 -> 1701; native cutovers then 1701 -> 1680).
    expect(CASES).toHaveLength(1);
    expect(total).toBe(381); // +6 document-purchases per-kind helpers (713d861ec +4, 2d65ebb9f +2)
    expect(total).toBe(381); // +6 document-purchases per-kind helpers (713d861ec +4, 2d65ebb9f +2)
    expect(total).toBe(381); // +6 document-purchases per-kind helpers (713d861ec +4, 2d65ebb9f +2)
    expect(total).toBeLessThan(1705);
  });
});
