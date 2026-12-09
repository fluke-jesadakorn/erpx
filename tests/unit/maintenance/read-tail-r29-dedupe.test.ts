import { readFile, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));

const adapters = new URL('../../../modules/maintenance/server/src/adapters/', import.meta.url);
const src = (name: string) => readFile(new URL(name, adapters), 'utf8');
const srcRoot = resolve(__dirname, '../../../modules/maintenance/server/src');

/** r29's descriptor head still renders through settlementRefSource; the local
 * package facts read that used the same head moved to the native registry. */
const noExtra = 'SELECT company_id,branch_id branch_id,department_id department_id,version FROM maintenance_work_orders WHERE id=? AND company_id=?';

describe('maintenance read-tail r29 descriptor-head delegation', () => {
  it('renders the descriptor caller byte-identically through settlementRefSource', async () => {
    const { settlementRefSource } = await import('../../../modules/maintenance/server/src/adapters/asset-settlement-refs');
    expect(settlementRefSource('company_id,branch_id branch_id,department_id department_id,version', 'maintenance_work_orders', ' WHERE id=? AND company_id=?')).toBe(noExtra);
    expect(settlementRefSource('x', 't')).toBe('SELECT x FROM t');
    expect(noExtra).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
  });

  it('leaves the canonical head, retained locks and native Work reads intact', async () => {
    const names = [
      'asset-settlement-refs.ts', 'projection-lookup.ts', 'work.ts',
      'package-obligations.ts', 'finance-record-sources.ts', 'purchase-sources.ts',
      'calendar-maintenance-facts.ts', 'executive-metric-projections.ts',
    ];
    const texts = await Promise.all(names.map(src));
    expect(texts[0].match(/SELECT/g)).toBeNull();
    expect(texts[0]).toContain('renderHead(heads.settlementRef');
    expect((JSON.parse(await src('read-head-sources.json')) as { settlementRef: string }).settlementRef).toBe('SELECT {columns} FROM {source}{tail}');
    expect(texts[0]).toContain('LOCK TABLE maintenance_work_orders,maintenance_preventive_plans IN SHARE MODE');
    for (const symbol of ['export const projectionHead', 'export const projectionLookup', 'export const existsGuardPrefix', 'export const notExistsGuardPrefix']) {
      expect(texts[1]).toContain(symbol);
    }
    expect(texts[2]).not.toContain('SELECT');
    expect(texts[2]).toContain('MAINTENANCE_RD_WORK_DOWNTIME');
    expect(texts[3]).toContain('MAINTENANCE_RD_PACKAGE_FACTS');
    expect(texts[3]).not.toContain('export const factRow=');
    expect(texts[3]).not.toContain('export const scopedSourceCte=');
    expect(texts[3]).not.toContain('LOCK TABLE');
    expect(texts[4]).toContain('const journalLineSum=');
    expect(texts[5]).toContain('LOCK TABLE maintenance_work_orders,maintenance_preventive_plans,maintenance_preventive_occurrences IN SHARE ROW EXCLUSIVE MODE');
    expect(texts[6]).toContain('MAINTENANCE_RD_CALENDAR_FACTS_TRUE');
    expect(texts[6]).toContain('nativeMaintenanceReadAll');
    expect(texts[7]).toContain('MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_DEFAULT');
    expect(texts[7]).toContain('nativeMaintenancePlan');
    for (const text of texts) {
      expect(text).not.toMatch(/INSERT\s+INTO|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory/i);
    }
  });

  it('retirement:ts-statements stays strictly below the pre-cutover baseline', async () => {
    let total = 0;
    const walk = async (dir: string) => {
      for (const entry of await readdir(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) await walk(p);
        else if (entry.name.endsWith('.ts')) total += ((await readFile(p, 'utf8')).match(/SELECT/g) ?? []).length;
      }
    };
    await walk(srcRoot);
    expect(total).toBe(1);
    expect(total).toBeLessThan(18);
  });
});
