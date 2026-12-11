import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

/** The r20 EXISTS-guard emitter is retired: the approved-profile,
 * approved-specification, independent-QC, order-version and
 * current-reservation guards plan through the native owner registry; the
 * fragments manufacturingExistsSelect helper is retired (its sole remaining
 * caller, manufacturingSelectedAssignmentExists, inlines the probe text). */
describe('manufacturing read-tail r20 EXISTS-guard family', () => {
  it('retires the r20 helper to the native guard plans', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r20-sql.ts'))).toBe(false);
    for (const file of ['accounting.ts', 'production-command-sources.ts']) {
      expect(src(file).split('manufacturingExistsGuard(').length - 1).toBe(0);
    }
    expect(src('production-command-sources.ts')).toContain('MANUFACTURING_GUARD_COMPLETED_ROUTING');
    expect(src('posting-setup-sources.ts')).toContain('MANUFACTURING_RD_POSTING_SOURCE_STATE');
    expect(src('initial-physical-stock-sources.ts')).toContain('nativeManufacturingLane28StockHistory');
    expect(src('attachment-purchases.ts')).toContain('MANUFACTURING_GUARD_ATTACHMENT_PURCHASE_SOURCE');
  });

  it('retires the fragments EXISTS helper; its sole caller inlines the probe byte-identically', () => {
    const probe = src('purchases.ts');
    expect(probe.match(/manufacturingExistsSelect/g) ?? []).toHaveLength(0); // retired: sole caller inlines the SELECT 1 probe
    expect(probe).not.toContain('manufacturingSelectedAssignmentExists'); // retired round 16: sole caller record-purchases.ts inlines the probe
    expect(probe).not.toContain('manufacturingNativeProductionProbe'); // retired round 16: sole caller record-purchases.ts inlines the probe
    expect(src('record-purchases.ts')).toContain('EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array(production_source.module_id)))');
    expect(src('record-purchases.ts')).toContain('EXISTS(SELECT 1 FROM (${nativeIds}) native_production WHERE native_production.id=${id})');
    expect(src('purchases.ts')).toContain('MANUFACTURING_RD_COMMAND_RECEIPT');
  });

  it('leaves locks untouched', () => {
    expect(src('purchases.ts')).not.toContain('export const manufacturingRowsSelect');
    expect(src('purchases.ts')).toContain('export const manufacturingIdSelect');
    expect(src('package-obligations.ts')).toContain('MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS');
    expect(src('finance-record-sources.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES');
    expect(src('attachment-read.ts')).toContain('MANUFACTURING_LOCK_ATTACHMENT_SOURCES');
    expect(src('purchases.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
    expect(src('production-command-sources.ts')).toContain('MANUFACTURING_LOCK_ORDER');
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
    expect(total).toBe(22); // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r16/r17/r20/r21/r29/r30 orphan helpers retired 33->29. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral); r24 scoped-select + fragments agg/probe helpers inlined at sole callers (round 16, SELECT-neutral).
    expect(total).toBeLessThan(83);
  });
});
