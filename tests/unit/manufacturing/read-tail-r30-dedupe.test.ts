import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

/** The r30 scope-CTE emitter is retired: the package-obligation facts query
 * moved to the native RD_PACKAGE_OBLIGATIONS_FACTS plan and the posting
 * source-state query to RD_POSTING_SOURCE_STATE. */
describe('manufacturing read-tail r30 scope CTE family', () => {
  it('retires the r30 helper to the native facts and posting-state RD plans', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r30-sql.ts'))).toBe(false);
    const pkg = src('package-obligations.ts');
    const posting = src('posting-setup-sources.ts');
    expect(pkg.split('manufacturingScopeCte(').length - 1).toBe(0);
    expect(pkg).toContain('MANUFACTURING_RD_PACKAGE_OBLIGATIONS_FACTS');
    expect(posting).not.toContain('manufacturingScopeCte(');
    expect(posting).toContain('MANUFACTURING_RD_POSTING_SOURCE_STATE');
    expect(pkg).not.toContain('WITH scope AS(SELECT ?::text company_id,?::boolean full)');
    expect(posting).not.toContain('WITH scope AS(SELECT ?::text company_id)');
  });

  it('leaves locks and neighboring helpers untouched', () => {
    expect(src('purchases.ts')).not.toContain('manufacturingExistsSelect'); // retired: sole caller manufacturingSelectedAssignmentExists inlines the probe
    expect(src('purchases.ts')).not.toContain('export const manufacturingScopedCte');
    expect(src('package-obligations.ts')).not.toContain('manufacturingCostAllocationProbe'); // r28 retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan
    expect(src('finance-record-sources.ts')).toContain('const manufacturingJournalSelect=');
    expect(src('production-command-sources.ts')).toContain('MANUFACTURING_LOCK_ORDER');
    expect(src('purchases.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
    expect(src('package-obligations.ts')).toContain('MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS');
  });

  it('keeps the manufacturing owner SELECT KPI at 22 after the orphan-helper retirement (33->29)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(22); // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r16/r17/r20/r21/r29/r30 orphan helpers retired 33->29. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(56);
  });
});
