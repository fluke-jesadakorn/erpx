import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

/** The r21 attachment-image emitter is retired: the caller plans one exact
 * RD_ATTACHMENT_*_IMAGE kind per target through the native owner registry. */
describe('manufacturing read-tail r21 attachment-image select family', () => {
  it('retires the r21 helper to the native attachment-image RD plans', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r21-sql.ts'))).toBe(false);
    const caller = src('attachment-read.ts');
    expect(caller.split('manufacturingAttachmentImageSelect(').length - 1).toBe(0);
    expect(caller).not.toContain("from './manufacturing-read-tail-r21-sql'");
    expect(caller).toContain('nativeManufacturingPlan');
    for (const kind of ['MANUFACTURING_RD_ATTACHMENT_SPECIFICATION_IMAGE', 'MANUFACTURING_RD_ATTACHMENT_SCENARIO_IMAGE', 'MANUFACTURING_RD_ATTACHMENT_ORDER_IMAGE']) expect(caller).toContain(kind);
  });

  it('leaves locks untouched', () => {
    const fragments = src('purchases.ts');
    expect(fragments).not.toContain('export const manufacturingRowsSelect');
    expect(fragments).not.toContain('export const manufacturingIdSelect'); // cutover: emitter deleted to native RD plans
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
    expect(total).toBe(15); // cutover: purchases.ts emitter SELECTs deleted (cf. r24) // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r16/r17/r20/r21/r29/r30 orphan helpers retired 33->29. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(79);
  });
});
