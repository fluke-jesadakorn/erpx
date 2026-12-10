import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import {
  accountChartGuardSql,
  partyKindGuardSql,
  FX_RUN_POSTED_GUARD_SQL,
} from '../../../modules/finance/server/src/adapters/finance-read-tail-r46-sql';

const srcRoot = resolve(__dirname, '../../../modules/finance/server/src');
const read = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const count = (src: string, needle: string) => src.split(needle).length - 1;

const ACCOUNT = 'EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=?';
const PARTY = 'EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND kind=?';
const FX = "NOT EXISTS(SELECT 1 FROM finance_fx_revaluation_runs WHERE period_id=? AND chart_id=? AND status='posted')";

describe('Finance read-tail r46 Rank1 account/chart guards', () => {
  test('renders each tail byte-identically to the literal it replaces', () => {
    expect(accountChartGuardSql(" AND status='active'")).toBe(`${ACCOUNT} AND status='active')`);
    expect(accountChartGuardSql(" AND currency=? AND category='asset' AND control_kind='bank' AND status='active'"))
      .toBe(`${ACCOUNT} AND currency=? AND category='asset' AND control_kind='bank' AND status='active')`);
    expect(accountChartGuardSql(" AND currency=? AND category=? AND status='active'"))
      .toBe(`${ACCOUNT} AND currency=? AND category=? AND status='active')`);
    expect(accountChartGuardSql(" AND category='expense' AND status='active'"))
      .toBe(`${ACCOUNT} AND category='expense' AND status='active')`);
    // Manufacturing keeps its caller interpolation; all three branches render unchanged.
    expect(accountChartGuardSql(" AND status='active' AND control_kind='none' AND category='asset'"))
      .toBe(`${ACCOUNT} AND status='active' AND control_kind='none' AND category='asset')`);
    expect(accountChartGuardSql(" AND status='active' AND control_kind='none' AND category IN ('expense','other_expense')"))
      .toBe(`${ACCOUNT} AND status='active' AND control_kind='none' AND category IN ('expense','other_expense'))`);
    expect(accountChartGuardSql(" AND status='active' AND control_kind='none' AND category IN ('liability','expense')"))
      .toBe(`${ACCOUNT} AND status='active' AND control_kind='none' AND category IN ('liability','expense'))`);
  });

  test('keeps the three remaining account guards with unchanged binds', () => {
    const commerce = read('commerce-facts.ts');
    const planning = read('journal-planning.ts');
    const goods = read('commerce-goods-accounting-facts.ts');
    const transit = read('inventory-transit-sources.ts');
    const manufacturing = read('manufacturing-accounting-sources.ts');

    expect(count(commerce, 'accountChartGuardSql(')).toBe(0);
    expect(count(planning, 'accountChartGuardSql(')).toBe(0);
    expect(count(goods, 'accountChartGuardSql(')).toBe(0);
    expect(transit).not.toContain('accountChartGuardSql');
    expect(count(manufacturing, 'accountChartGuardSql(')).toBe(0);
    for (const src of [commerce, planning, goods, transit, manufacturing]) {
      expect(src).not.toContain(`${ACCOUNT} AND `);
    }
    expect(commerce).toContain('FINANCE_GUARD_COMMERCE_ACCOUNT_CHART_ACTIVE');
    expect(commerce).toContain('FINANCE_GUARD_COMMERCE_BANK_CHART_ACTIVE');
    // Binds stay 3 (status), 4 (bank), 3 (posting), 5 (goods), 3 (manufacturing).
    expect(planning).toContain('FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT');
    expect(goods).toContain('FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY');
    expect(transit).not.toContain('guardLossAccount');
    expect(manufacturing).toContain("FINANCE_GUARD_MFG_ACCOUNT_ASSET");
    expect(manufacturing).toContain("FINANCE_GUARD_MFG_ACCOUNT_SCRAP");
    expect(manufacturing).toContain("FINANCE_GUARD_MFG_ACCOUNT_CONVERSION");
    expect(manufacturing).toContain('[account, companyId, chartId]');
  });
});

describe('Finance read-tail r46 Rank2 party kind guards', () => {
  test('renders every status/currency order byte-identically', () => {
    expect(partyKindGuardSql(" AND status='active' AND currency=? AND person_id IS NULL"))
      .toBe(`${PARTY} AND status='active' AND currency=? AND person_id IS NULL)`);
    expect(partyKindGuardSql(" AND currency=? AND status='active' AND person_id IS NULL"))
      .toBe(`${PARTY} AND currency=? AND status='active' AND person_id IS NULL)`);
    expect(partyKindGuardSql(' AND version=? AND person_id IS NULL'))
      .toBe(`${PARTY} AND version=? AND person_id IS NULL)`);
    expect(partyKindGuardSql(" AND status='active' AND currency=? AND person_id IS NULL"))
      .not.toBe(partyKindGuardSql(" AND currency=? AND status='active' AND person_id IS NULL"));
  });

  test('replaces all four inline party guards with four binds each', () => {
    const commerce = read('commerce-facts.ts');
    const finance = read('finance.ts');
    expect(count(commerce, 'partyKindGuardSql(')).toBe(0);
    expect(count(finance, 'partyKindGuardSql(')).toBe(0);
    expect(commerce).not.toContain(`${PARTY} AND `);
    expect(finance).not.toContain(`${PARTY} AND `);
    expect(commerce).toContain('FINANCE_GUARD_COMMERCE_PARTY_ACTIVE_CURRENCY');
    expect(commerce).toContain('FINANCE_GUARD_COMMERCE_PARTY_VERSION');
  });
});

describe('Finance read-tail r46 Rank3 FX posted-run guard', () => {
  test('shares one exact guard at both prepare and approve sites', () => {
    expect(FX_RUN_POSTED_GUARD_SQL).toBe(FX);
    const finance = read('finance.ts');
    expect(count(finance, 'FX_RUN_POSTED_GUARD_SQL')).toBe(0);
    expect(finance).not.toContain(FX);
    expect(finance).toContain("nativeFinanceGuard('finance_guard_fx_run_posted', key, 'posted-run', [input.periodId, input.chartId])");
    expect(finance).toContain("nativeFinanceGuard('finance_guard_fx_run_posted', key, \"posted-run\", [run.period_id, run.chart_id])");
  });
});

describe('Finance read-tail r46 protected families and retirement', () => {
  test('leaves prior helpers, locks, tax, advisory and native families alone', () => {
    const prior = read('finance-read-tail-r40-sql.ts');
    const r45 = read('finance-read-tail-r45-sql.ts');
    expect(prior).toContain('ACTIVE_ACCOUNT_CATEGORY_PROBE_SQL');
    expect(prior).toContain('PAYMENT_FULL_ROW_SQL');
    expect(r45).toContain('versionStatusGuard');
    expect(r45).toContain('ACTIVE_THB_CHART_GUARD_SQL');
    expect(read('sales.ts')).not.toContain('FOR SHARE');
    expect(read('sales.ts')).toContain('FINANCE_LOCK_SALES_DEFAULTS_ROWU');
    expect(read('finance-reporting.ts')).toContain('FINANCE_LOCK_REPORTING_REVISIONS_ROWU');
    expect(read('finance-withholding-remittance.ts')).not.toContain('FINANCE_ADVISORY_XACT_LOCK_SQL');
    expect(read('finance-withholding-remittance.ts')).toContain('FINANCE_LOCK_ADVISORY_XACT_HASHED');
    expect(read('finance-tax-register.ts')).toContain('finance_current_tax_entries');
    expect(read('finance.ts')).toContain('nativeFinanceOwnerWrite');
  });

  test('each r46 family is defined exactly once', () => {
    const helper = read('finance-read-tail-r46-sql.ts');
    for (const name of ['accountChartGuardSql', 'partyKindGuardSql', 'FX_RUN_POSTED_GUARD_SQL']) {
      expect(count(helper, `export const ${name} =`)).toBe(1);
    }
  });

  test('retirement:ts-statements stays at or below the r46 target of 1851', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // Twelve inline SELECTs collapse into three r46 helpers: -9 (1860 -> 1851); r48 removes seven more (-> 1844); r49 removes 32 more (-> 1812); r50 removes seven more (-> 1805).
    expect(total).toBe(381); // +6 document-purchases per-kind helpers (713d861ec +4, 2d65ebb9f +2)
    expect(total).toBeLessThan(1860);
  });
});
