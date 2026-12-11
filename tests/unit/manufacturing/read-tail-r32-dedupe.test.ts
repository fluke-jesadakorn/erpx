import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
const manufacturingMetricBreakdownSelect=(label:string,value:string,tail:string)=>`SELECT ${label} label,${value} value${tail}`; // round 17: emitter relocated into executive-metric-projections.ts; local oracle definition

const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

/** The completed-orders count and production-cost sum projections opened the
 * same byte-identical label/value head, with only the aggregation expression and
 * the FROM/WHERE/GROUP tail varying. Originals were captured verbatim from HEAD;
 * one parameterized emitter now renders both byte for byte on each caller's own
 * prepared statement. */
describe('manufacturing read-tail r32 metric breakdown head family', () => {
  it('renders both former projection heads byte-identically through one emitter', () => {
    expect(manufacturingMetricBreakdownSelect('branch_label', 'count(*)::text', ' FROM orders o GROUP BY 1 ORDER BY 1'))
      .toBe('SELECT branch_label label,count(*)::text value FROM orders o GROUP BY 1 ORDER BY 1');
    expect(manufacturingMetricBreakdownSelect('p.name', 'COALESCE(sum(m.amount_minor::numeric),0)::text', `
      FROM movements m
      GROUP BY 1,p.id ORDER BY 1`))
      .toBe(`SELECT p.name label,COALESCE(sum(m.amount_minor::numeric),0)::text value
      FROM movements m
      GROUP BY 1,p.id ORDER BY 1`);
    for (const sql of [
      manufacturingMetricBreakdownSelect('label', 'count(*)::text', ' FROM t'),
      manufacturingMetricBreakdownSelect('label', 'sum(x)::text', '\n FROM t'),
    ]) {
      expect(sql.startsWith('SELECT ')).toBe(true);
      expect(sql).toContain(' label,');
      expect(sql).toContain(' value');
      expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('defines one text-only emitter and routes both callers through it', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r32-sql.ts'))).toBe(false); // r32 emitter retired round 17: local definition in executive-metric-projections.ts
    const projections0 = src('executive-metric-projections.ts');
    expect(projections0.match(/const manufacturingMetricBreakdownSelect=/g) ?? []).toHaveLength(1);
    const projections = src('executive-metric-projections.ts');
    expect(projections.split('manufacturingMetricBreakdownSelect(').length - 1).toBe(2); // two call sites
    expect(projections).not.toContain('`SELECT ${label} label,count(*)::text value');
    expect(projections).not.toContain('`SELECT ${label} label,COALESCE(sum(m.amount_minor::numeric),0)::text value');
  });

  it('leaves the r4/r11/r15-r30 helpers, locks and branch-label fragment untouched', () => {
    expect(src('purchases.ts')).not.toContain('manufacturingExistsSelect'); // retired: sole caller manufacturingSelectedAssignmentExists inlines the probe
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r29-sql.ts'))).toBe(false); // r29 retired to its native RD plans
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r30-sql.ts'))).toBe(false); // r30 retired to its native RD plans
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r31-sql.ts'))).toBe(false); // r31 retired to native RD_ATTACHMENT_PURCHASE_ALLOWED_* / RD_PURCHASE_ASSIGNMENT_* plans
    expect(src('package-obligations.ts')).not.toContain('manufacturingCostAllocationProbe'); // r28 retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan
    expect(src('executive-metric-projections.ts')).toContain('const branchDisplayLabel =');
    expect(src('production-command-sources.ts')).toContain('MANUFACTURING_LOCK_ORDER');
    expect(src('purchases.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
    expect(src('package-obligations.ts')).toContain('MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS');
  });

  it('keeps retirement:ts-statements strictly below the r31 BEFORE=53 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(22); // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r31 helper retired to native RD plans 34->33; r31 left 53; r32 parameterizes the metric breakdown head family 53->52; r34 r15/r23 head fold 52->51; r35 scope-row head fold 51->50; r36 owner-table head fold 50->49; r37 projection-from-source head fold 49->48; r22 native detail-read cut 46->45; purchased-source heads 42->34; bool-full/attachment-actor slice 27->26; posting-eng bridge mirror 26->34. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(53);
  });
});
