import { describe, expect, test, vi } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { createHash } from 'node:crypto';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
vi.mock('server-only', () => ({}));
import { selectOneFrom } from '../../../modules/benefits/server/src/adapters/benefits-read-sql';
import { nativeBenefitLock } from '../../../modules/benefits/server/src/adapters/native-benefit-read';
import { benefitAssignmentSelectSql } from '../../../modules/benefits/server/src/adapters/purchases';

const srcRoot = resolve(__dirname, '../../../modules/benefits/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const sha = (sql: string) => createHash('sha256').update(sql).digest('hex');

// Byte oracle captured at HEAD before the r30 fold. The inline 332-byte
// `SELECT 1 FROM assignments selected WHERE selected.id=? AND ...` assignment
// guard duplicated the head already rendered by the owner-local `selectOneFrom`.
// It now routes through that renderer. Rendered SQL, bind order, module predicate
// and both composed callers must be unchanged.
const predicate = () => {
  const match = src('purchases.ts').match(/benefitAssignmentModulePredicate="([^"]*)"/);
  if (!match) throw Error('assignment module predicate literal not found');
  return match[1];
};
const preDedupe = () => `SELECT 1 FROM assignments selected WHERE selected.id=? AND ${predicate()}`;
const PRE_DEDUPE_SHA = 'e5906a186e3f5d8a2cbb30b3b1f8e9f67169b892b0aad8b1e37e348303d5c0a5';

const readOnly = (sql: string) => {
  expect(sql).toContain('SELECT ');
  expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
};

const kpi = () => {
  let total = 0;
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = resolve(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
    }
  };
  walk(srcRoot);
  return total;
};

describe('benefits read-tail r30 select-one head dedupe', () => {
  test('the renderer reproduces the pre-dedupe assignment guard byte-for-byte', () => {
    const before = preDedupe();
    expect(benefitAssignmentSelectSql).toBe(before);
    expect(sha(benefitAssignmentSelectSql)).toBe(PRE_DEDUPE_SHA);
    expect(Buffer.from(benefitAssignmentSelectSql)).toEqual(Buffer.from(before));
    expect(Buffer.byteLength(benefitAssignmentSelectSql)).toBe(332);
    expect(benefitAssignmentSelectSql.match(/\?/g) ?? []).toHaveLength(1);
    readOnly(benefitAssignmentSelectSql);
  });

  test('the composed callers keep their exact bytes and bind positions', () => {
    const guard = benefitAssignmentSelectSql;
    expect(`EXISTS(${guard})`).toBe(`EXISTS(${preDedupe()})`);
    expect(`prepare(${guard}).bind(actor.assignmentId)`).toContain('bind(actor.assignmentId)');
    expect(guard.indexOf('?')).toBe('SELECT 1 FROM assignments selected WHERE selected.id='.length);
    expect(guard).toContain(predicate());
  });

  test('one renderer owns the SELECT-1 head and the assignment guard delegates to it', () => {
    const head = src('benefits-read-sql.ts');
    expect(head.match(/`SELECT 1 FROM \$\{source\}\$\{tail\}`/g) ?? []).toHaveLength(1);
    const purchases = src('purchases.ts');
    expect(purchases).toContain('selectOneFrom');
    expect(purchases).toContain("selectOneFrom('assignments selected',` WHERE selected.id=?");
    expect(purchases).not.toContain('`SELECT 1 FROM assignments selected WHERE');
    expect(purchases.match(/selectOneFrom\(/g) ?? []).toHaveLength(1);
    expect(purchases.match(/SELECT 1 FROM/g) ?? []).toHaveLength(0);
    // benefitAssignmentModulePredicate is owner-local; the kept live
    // benefitAssignmentSelectSql above renders it byte-for-byte.
    expect(purchases.match(/export const benefitAssignmentModulePredicate\s*=/g) ?? []).toHaveLength(0);
    expect(purchases.match(/const benefitAssignmentModulePredicate\s*=/g) ?? []).toHaveLength(1);
  });

  test('the fold adds no write, row-lock, native registry or cross-owner consumer', () => {
    for (const name of ['benefits-read-sql.ts', 'purchases.ts']) {
      expect(src(name), name).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE/i);
      expect(src(name), name).not.toContain('@erpx/benefits-server/adapters/benefits-native-read');
    }
    expect(src('purchases.ts').match(/LOCK\s+TABLE/g) ?? []).toHaveLength(0);
    expect(src('purchases.ts')).toContain('benefits_lk_source_read_share_row_exclusive');
    const record = src('record-purchases.ts');
    expect(record.match(/benefitAssignmentSelectSql/g) ?? []).toHaveLength(3); // import + two EXISTS callers
  });

  test('retirement:ts-statements is 14, strictly below the r29/r30 BEFORE=26 baseline', () => {
    expect(kpi()).toBe(14);
    expect(kpi()).toBeLessThan(26);
  });
});

// The three fixed Benefits source locks retired from the adapters. Their exact
// `LOCK TABLE` text moved to the native owner contract; callers keep the same
// synchronous statement lists, batch order and caller-unit transaction scope.
const lockSql = {
  ['benefits_lk_package_obligations_share']: 'LOCK TABLE benefit_plans,benefit_plan_events,benefit_enrollment_windows,benefit_window_events,benefit_dependents,benefit_dependent_events,benefit_elections,benefit_election_events,benefit_payroll_inputs,command_receipts IN SHARE MODE',
  ['benefits_lk_people_package_obligations_share']: 'LOCK TABLE benefit_plans,benefit_plan_events,benefit_dependents,benefit_dependent_events,benefit_enrollment_windows,benefit_window_events,benefit_elections,benefit_election_events,benefit_payroll_inputs IN SHARE MODE',
  ['benefits_lk_source_read_share_row_exclusive']: 'LOCK TABLE benefit_plans,benefit_plan_events,benefit_enrollment_windows,benefit_window_events,benefit_dependents,benefit_dependent_events,benefit_elections,benefit_election_events,benefit_payroll_inputs IN SHARE ROW EXCLUSIVE MODE',
} as const;
const lockContract = () =>
  JSON.parse(readFileSync(resolve(srcRoot, 'adapters', 'benefits-lock-plans.json'), 'utf8')) as Record<string, string>;

describe('benefits read-tail r31 native lock registry', () => {
  test('the owner contract carries the three retired LOCK TABLE statements byte for byte', () => {
    expect(lockContract()).toEqual(lockSql);
    for (const [kind, sql] of Object.entries(lockSql)) {
      expect(sql.startsWith('LOCK TABLE '), kind).toBe(true);
      expect(sql, kind).not.toContain(';');
      expect(sql.match(/\?/g) ?? [], kind).toHaveLength(0);
    }
  });

  test('nativeBenefitLock prepares the fixed statement on the caller unit', async () => {
    const calls: { sql: string; values: readonly unknown[] }[] = [];
    const database = {
      prepare(sql: string) {
        return {
          bind(...values: unknown[]) {
            calls.push({ sql, values });
            return { run: async () => ({ results: [], success: true, meta: { changes: 0, duration: 0 } }) };
          },
        };
      },
    } as unknown as SqlDatabase;
    const statement = nativeBenefitLock(database, 'benefits_lk_source_read_share_row_exclusive');
    expect((statement as unknown as { then?: unknown }).then).toBeUndefined();
    await statement.run();
    expect(calls).toEqual([{ sql: lockSql['benefits_lk_source_read_share_row_exclusive'], values: [] }]);
  });

  test('unknown kinds and unexpected binds fail closed', () => {
    const database = { prepare: () => ({ bind: () => ({}) }) } as unknown as SqlDatabase;
    expect(() => nativeBenefitLock(database, 'benefits_lk_unknown')).toThrow('BENEFIT_LOCK_PLAN_INVALID');
    expect(() => nativeBenefitLock(database, 'benefits_lk_package_obligations_share', ['unexpected'])).toThrow('BENEFIT_LOCK_PLAN_INVALID');
  });

  test('the three lock callers delegate without composing LOCK TABLE', () => {
    for (const [name, kind] of [
      ['purchases.ts', 'benefits_lk_source_read_share_row_exclusive'],
      ['package-obligations.ts', 'benefits_lk_package_obligations_share'],
      ['people-package-obligations.ts', 'benefits_lk_people_package_obligations_share'],
    ] as const) {
      expect(src(name), name).toContain(kind);
      expect(src(name), name).toContain('nativeBenefitLock');
      expect(src(name), name).not.toContain('LOCK TABLE');
    }
    expect(src('purchases.ts')).toContain('return [nativeBenefitLock(database,"benefits_lk_source_read_share_row_exclusive"),...benefitPeopleSourceLocks(database),...benefitEligibilitySourceLocks(database)]');
    expect(src('package-obligations.ts')).toContain('database.batch([nativeBenefitLock(database,"benefits_lk_package_obligations_share"),...benefitEligibilitySettlementLocks(database)])');
    expect(src('people-package-obligations.ts')).toContain('await nativeBenefitLock(database,"benefits_lk_people_package_obligations_share").run()');
  });

  test('the Rust registry pins the TypeScript lock contract', () => {
    const rust = src('native_benefit_lock_sql.rs');
    for (const [kind, sql] of Object.entries(lockSql)) {
      expect(rust, kind).toContain(`"${kind}"`);
      expect(rust, kind).toContain(sql);
    }
    expect(rust).toContain('pub fn lock_statement(kind: &str)');
    expect(rust).toContain('include_str!("benefits-lock-plans.json")');
  });
});
