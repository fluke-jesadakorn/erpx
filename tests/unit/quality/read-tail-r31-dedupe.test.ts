import { describe, expect, test, vi } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
import { qualityPackageScopeCte, qualityClockCte } from '../../../modules/quality/server/src/adapters/quality-scope-sql';
import { packageClockSql } from '@erpx/commercial-server/public/purchased-capability-sql';

const srcRoot = resolve(__dirname, '../../../modules/quality/server/src');
const read = (path: string) => readFileSync(resolve(srcRoot, path), 'utf8');

// Pre-dedupe byte oracles captured from the r30 source. The two package-scope
// CTE heads were inline `(SELECT ...)` literals; both now route through one
// owner-local scopeSql head. Every rendered string below is unchanged.
const before = {
  packageScope: '(SELECT ?::text company_id,?::boolean full)',
  clock: (name: string) => `WITH ${name} AS MATERIALIZED (SELECT ${packageClockSql} now_ms)`,
  scopeTuple: {
    current: '(SELECT ?::text company_id,?::text branch_id,NULL::text department_id) quality_scope',
    actor: '(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope',
    calendar: '(SELECT h.company_id,h.branch_id,NULL::text department_id) quality_calendar_scope',
  },
};

const kpi = () => {
  let total = 0;
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = resolve(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith('.ts')) {
        total += (readFileSync(path, 'utf8').match(/INSERT INTO|DELETE FROM|UPDATE [a-z_]+ SET|SELECT /g) ?? []).length;
      }
    }
  };
  walk(srcRoot);
  return total;
};

describe('quality read-tail r31 package-scope head dedupe', () => {
  test('the shared scopeSql head reproduces both pre-dedupe CTE strings byte-for-byte', () => {
    expect(qualityPackageScopeCte).toBe(before.packageScope);
    expect(qualityPackageScopeCte).not.toContain('${');
    for (const name of ['quality_source_clock', 'quality_entry_clock', 'quality_calendar_clock']) {
      expect(qualityClockCte(name)).toBe(before.clock(name));
    }
  });

  test('binds and guard order are unchanged by the head fold', () => {
    // The Company/full CTE keeps exactly its two binds, in order; the clock
    // CTE keeps none. No bind is introduced or reordered by scopeSql.
    expect(qualityPackageScopeCte.match(/\?/g)).toHaveLength(2);
    expect(qualityPackageScopeCte).toContain('?::text company_id,?::boolean full');
    expect(qualityClockCte('x').match(/\?/g)).toBeNull();
    expect(qualityClockCte('x')).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
    expect(qualityPackageScopeCte).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('one owner-local head helper replaces the two inline scope heads', () => {
    const head = read('adapters/quality-scope-sql.ts');
    expect(head.match(/SELECT /g) ?? []).toHaveLength(0);
    expect(head).toContain('import {evidenceHead} from "./inspection-evidence-source-sql";');
    expect(head).toContain('export const scopeSql = (columns:string) => `(${evidenceHead(columns, \'\', \'\')})`');
    expect(head).toContain('export const withScopeSql = (body:string) => `(${body})`;');
    expect(head).toContain('qualityPackageScopeCte = scopeSql("?::text company_id,?::boolean full")');
    expect(head).toContain('${scopeSql(`${packageClockSql} now_ms`)}');
    expect(head).not.toContain('qualityPackageScopeCte = "(SELECT');
    expect(head).not.toContain('AS MATERIALIZED (SELECT ${packageClockSql}');
  });

  test('call sites keep the same CTE, scope-tuple and guard compositions', () => {
    const supplyScope=read('adapters/supply-package-obligations.ts');
    expect(supplyScope).not.toContain('qualityPackageScopeCte');
    expect(supplyScope).not.toContain('.prepare(');
    expect(supplyScope).toContain('RD_SUPPLY_PACKAGE_OBLIGATIONS,[input.companyId,input.packageId==="supply"],database');
    expect(read('adapters/native_quality_read_sql.rs')).toContain('WITH scope AS(SELECT ?::text company_id,?::boolean full),holds AS MATERIALIZED(');
    const manufScope=read('adapters/manufacturing-package-obligations.ts');
    expect(manufScope).toContain('nativeQualityPlanAll(RD_MANUFACTURING_OBLIGATIONS');
    expect(manufScope).not.toContain('qualityPackageScopeCte');
    expect(manufScope).not.toContain('scopeSql');
    // Guard order in the Supply package obligation statement is unchanged.
    const supply = read('adapters/native_quality_read_sql.rs');
    const pass = supply.indexOf('inventory_quality_inspections inspection WHERE inspection.hold_id=hold.id');
    const cancel = supply.indexOf('inventory_quality_cancellations event JOIN command_receipts receipt');
    const dispose = supply.indexOf("event.id='quality-disposition-'||receipt.command_id");
    expect(pass).toBeGreaterThan(-1);
    expect(cancel).toBeGreaterThan(pass);
    expect(dispose).toBeGreaterThan(cancel);
    expect(read('adapters/supply-package-obligations.ts')).not.toContain('.prepare(');

    // The scope-tuple heads carried by purchases/attachment-read remain the
    // exact strings pinned before this pass; calendar's tuple now lives in
    // the registered enforced calendar-facts kind.
    expect(read('adapters/purchases.ts')).toContain('nativeQualityPlanFirst<{allowed:boolean}>(RD_CURRENT_SCOPE');
    expect(read('adapters/purchases.ts')).not.toContain('qualityWorkScopeTuple(');
    expect(read('adapters/attachment-read.ts')).not.toContain('qualityWorkScopeTuple(');
    expect(read('adapters/native_quality_read_sql.rs')).toContain('(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope');
    expect(read('adapters/calendar-quality-facts.ts')).not.toContain('qualityWorkScopeTuple(');
    expect(read('adapters/native_quality_read_sql.rs')).toContain('(SELECT h.company_id,h.branch_id,NULL::text department_id) quality_calendar_scope');
    const tuple = read('adapters/quality-work-scope-sql.ts');
    expect(tuple).toContain('import {scopeSql} from "./quality-scope-sql";');
    expect(tuple).toContain('`${scopeSql(columns)}${separator}${alias}`');
    expect(tuple.match(/SELECT /g) ?? []).toHaveLength(0);

    const clockSites = [
      ['adapters/record-purchases.ts', 'quality_source_clock'],
    ] as const;
    for (const [path, name] of clockSites) {
      expect(read(path)).toContain(`qualityClockCte("${name}")`);
      expect(read(path)).not.toContain(`WITH ${name} AS MATERIALIZED (SELECT`);
    }
    expect(read('adapters/calendar-quality-facts.ts')).not.toContain('qualityClockCte');
    expect(read('adapters/native_quality_read_sql.rs')).toContain('WITH quality_calendar_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)');
    const entry = read('adapters/product-entry.ts');
    expect(entry).not.toContain('qualityClockCte');
    expect(entry).toContain('RD_PRODUCT_ENTRY_SOURCE');
    expect(read('adapters/native_quality_read_sql.rs')).toContain('WITH quality_entry_clock AS MATERIALIZED');
  });

  test('retirement:ts-statements is strictly lower than the BEFORE=31 baseline', () => {
    expect(kpi()).toBeLessThan(31);
    expect(kpi()).toBe(1);
  });
});
