import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

/** The r29 scoped-EXISTS emitter is retired: the cost-evidence reader moved
 * to the native RD_EXECUTIVE_COST_* plans and the posting witness to the
 * native lane-28 owner. */
describe('manufacturing read-tail r29 scoped EXISTS probe family', () => {
  it('retires the r29 helper to the native executive-cost and lane-28 plans', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r29-sql.ts'))).toBe(false);
    expect(src('executive-main-evidence-sources.ts').split('manufacturingScopedExistsProbe(').length - 1).toBe(0);
    expect(src('executive-main-evidence-sources.ts')).toContain('MANUFACTURING_RD_EXECUTIVE_COST_READ');
    expect(src('existing-posting-sources.ts')).not.toContain('manufacturingScopedExistsProbe(');
    expect(src('existing-posting-sources.ts')).toContain('nativeManufacturingLane28PostingReferences');
  });

  it('leaves locks and neighboring helpers untouched', () => {
    expect(src('purchases.ts')).not.toContain('manufacturingExistsSelect'); // retired: sole caller manufacturingSelectedAssignmentExists inlines the probe
    expect(src('purchases.ts')).not.toContain('export const manufacturingJsonbAggSql'); // cutover: emitter deleted to native RD plans
    expect(src('package-obligations.ts')).not.toContain('manufacturingCostAllocationProbe'); // r28 retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan
    expect(src('package-obligations.ts')).toContain('MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS');
    expect(src('finance-record-sources.ts')).toContain('const manufacturingJournalSelect=');
    expect(src('production-command-sources.ts')).toContain('MANUFACTURING_LOCK_ORDER');
    expect(src('purchases.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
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
    expect(total).toBe(15); // cutover: purchases.ts emitter SELECTs deleted (cf. r24) // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r16/r17/r20/r21/r29/r30 orphan helpers retired 33->29. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(57);
  });
});
