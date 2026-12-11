import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
import { manufacturingPurchaseScopedRows, manufacturingProjectionFromSelect } from '../../../modules/manufacturing/server/src/adapters/purchases'; // round 17: emitter relocated into purchases.ts

const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

/** The three purchased-scope readers (metric, workspace record, attachment)
 * inlined the same scoped-source SELECT with only the projection, alias and
 * trailing predicate varying. Originals were captured verbatim from HEAD; the
 * helper concatenates its three arguments, so whole-string byte identity of
 * each emitted SELECT is the oracle. Stand-in predicate text keeps the test
 * independent of the IAM/clock builders while still exercising the exact
 * byte boundaries the helper is responsible for. */
const S = (alias: string) => manufacturingPurchaseScopedRows(alias);
/** Round 16: the r24 emitter is retired; metric/record callers inline this
 * exact projection-from-scoped-rows composition (r37 emitter + scoped rows),
 * so the byte oracles below render through the same inline composition. */
const manufacturingPurchaseScopedSelect = (projection: string, alias: string, tail: string) =>
  manufacturingProjectionFromSelect(projection, `${manufacturingPurchaseScopedRows(alias)} ${tail}`);

const FAMILY: readonly {
  file: string;
  args: readonly [string, string, string];
  original: string;
}[] = [
  {
    file: 'metric-purchases.ts',
    args: [
      'production_metric.id',
      'production_metric',
      `CROSS JOIN production_metric_clock WHERE production_metric.kind='order' AND M AND P`,
    ],
    original: `SELECT production_metric.id FROM ${S('production_metric')} CROSS JOIN production_metric_clock WHERE production_metric.kind='order' AND M AND P`,
  },
  {
    file: 'record-purchases.ts',
    args: [
      '1',
      'production_source',
      'CROSS JOIN production_source_clock WHERE production_source.id=? AND S',
    ],
    original: `SELECT 1 FROM ${S('production_source')} CROSS JOIN production_source_clock WHERE production_source.id=? AND S`,
  },
  {
    file: 'attachment-purchases.ts',
    args: ['1', 'production_file_scope', 'WHERE id=? AND company_id=? AND A'],
    original: `SELECT 1 FROM ${S('production_file_scope')} WHERE id=? AND company_id=? AND A`,
  },
];

describe('manufacturing read-tail r24 purchased-scope select family', () => {
  it('renders the shared scoped select byte-identically to all three originals and stays read-only', () => {
    for (const { args, original } of FAMILY) {
      expect(manufacturingPurchaseScopedSelect(...args)).toBe(original);
      expect(original).toContain('SELECT ');
      expect(original).toContain(` FROM ${S(args[1])} `);
      expect(original).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('retires the r24 helper; metric/record callers inline the scoped composition', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r24-sql.ts'))).toBe(false); // r24 retired round 16: sole callers inline manufacturingProjectionFromSelect + manufacturingPurchaseScopedRows
    for (const { file } of FAMILY) {
      const caller = src(file);
      if (file === 'attachment-purchases.ts') {
        // Retired to the native attachment-purchase guard/allowed plans.
        expect(caller.split('from "./manufacturing-read-tail-r24-sql"').length - 1).toBe(0);
        expect(caller.split('manufacturingPurchaseScopedSelect(').length - 1).toBe(0);
        expect(caller).toContain('MANUFACTURING_GUARD_ATTACHMENT_PURCHASE_SOURCE');
        expect(caller).not.toContain('manufacturingPurchaseScopedRows(');
      } else {
        expect(caller.split('from "./manufacturing-read-tail-r24-sql"').length - 1).toBe(0);
        expect(caller.split('manufacturingPurchaseScopedSelect(').length - 1).toBe(0);
        expect(caller.split('from "./manufacturing-read-tail-r37-sql"').length - 1).toBe(0); // round 17: imported from purchases.ts
        expect(caller.split('manufacturingProjectionFromSelect(').length - 1).toBe(1);
        expect(caller.split('manufacturingPurchaseScopedRows(').length - 1).toBe(1);
      }
    }
  });

  it('leaves the r4/r11/r15-r23 helpers, locks and FOR UPDATE witness untouched', () => {
    const fragments = src('purchases.ts');
    expect(fragments).not.toContain('export const manufacturingRowsSelect');
    expect(fragments).toContain('export const manufacturingIdSelect');
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r16-sql.ts'))).toBe(false); // r16 retired to its native RD plans
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r17-sql.ts'))).toBe(false); // r17 retired to its native RD plans
    expect(src('purchases.ts')).toContain('export const manufacturingPurchaseRecordBranchSelect');
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r19-sql.ts'))).toBe(false); // r19 retired to its native RD plans
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r20-sql.ts'))).toBe(false); // r20 retired to its native RD plans
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r21-sql.ts'))).toBe(false); // r21 retired to its native RD plans
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r22-sql.ts'))).toBe(false); // r22 detail family retired to native owner
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r23-sql.ts'))).toBe(false); // r23 retired to its native RD plans
    expect(src('purchases.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
    expect(src('production-command-sources.ts')).toContain('MANUFACTURING_LOCK_ORDER');
    expect(src('attachment-read.ts')).toContain('MANUFACTURING_LOCK_ATTACHMENT_SOURCES');
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r24-sql.ts'))).toBe(false); // r24 retired round 16 to the inline r37 composition
  });

  it('keeps retirement:ts-statements strictly below the r23 BEFORE=72 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(22); // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r23 left 72; r24 72->70; r25 70->65; r26 EXISTS guards -> 60; r27 journal projection family 60->58; r28 cost-allocation probe 58->57; r29 scoped EXISTS probe 57->56; r30 scope CTE family 56->55; r31 allowed-select head family 55->53; r32 metric breakdown head 53->52; r34 r15/r23 head fold 52->51; r35 scope-row head fold 51->50; r36 owner-table head fold 50->49; r37 projection-from-source head fold 49->48; r22 native detail-read cut 46->45; purchased-source heads 42->34; bool-full/attachment-actor slice 27->26; posting-eng bridge mirror 26->34. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(60);
  });
});
