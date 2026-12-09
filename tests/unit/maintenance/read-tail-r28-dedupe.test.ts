import { readFile, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));

const adapters = new URL('../../../modules/maintenance/server/src/adapters/', import.meta.url);
const src = (name: string) => readFile(new URL(name, adapters), 'utf8');
const srcRoot = resolve(__dirname, '../../../modules/maintenance/server/src');

/** r28's fact-row delegate is superseded by the native package-facts plan. The
 * public Work/Plan source images remain for Finance, while the local UNION and
 * its fact-row head no longer live in the TypeScript read tail. */
describe('maintenance read-tail r28 native facts cutover', () => {
  it('keeps the Finance source images byte-identical', async () => {
    const { maintenancePackageSettlementSources } = await import('../../../modules/maintenance/server/src/adapters/package-obligations');
    const { work, plans } = maintenancePackageSettlementSources;
    expect(work.startsWith("SELECT work.*,COALESCE(asset.source_valid AND asset.branch_id=work.branch_id AND asset.department_id IS NOT DISTINCT FROM work.department_id,false) source_valid FROM maintenance_work_orders work LEFT JOIN")).toBe(true);
    expect(plans.startsWith("SELECT plan.*,COALESCE(asset.source_valid AND asset.branch_id=plan.branch_id AND asset.department_id IS NOT DISTINCT FROM plan.department_id,false) source_valid FROM maintenance_preventive_plans plan LEFT JOIN")).toBe(true);
    expect(maintenancePackageSettlementSources.occurrences).toBe('SELECT * FROM maintenance_preventive_occurrences');
    expect(maintenancePackageSettlementSources.workEvents).toBe('SELECT * FROM maintenance_work_events');
  });

  it('removes the local facts UNION and delegates the read and lock to native kinds', async () => {
    const source = await src('package-obligations.ts');
    expect(source).toContain('MAINTENANCE_RD_PACKAGE_FACTS');
    expect(source).toContain('nativeMaintenanceReadAll');
    expect(source).toContain('MAINTENANCE_LK_PACKAGE_SOURCES');
    expect(source).toContain('nativeMaintenanceLock');
    expect(source).not.toContain('export const factRow=');
    expect(source).not.toContain('export const scopedSourceCte=');
    expect(source).not.toContain('factRow(');
    expect(source).not.toContain('WITH scope AS(SELECT ?::text company_id');
    expect(source).not.toContain('LOCK TABLE');
    expect(source).not.toMatch(/INSERT\s+INTO|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory/i);
  });

  it('leaves the retained cross-owner builders and Work repository native', async () => {
    const names = ['asset-settlement-refs.ts', 'work.ts', 'purchase-sources.ts', 'finance-record-sources.ts', 'projection-lookup.ts'];
    const texts = await Promise.all(names.map(src));
    expect(texts[0]).toContain('export const settlementRefSource');
    expect(texts[0]).toContain('LOCK TABLE maintenance_work_orders,maintenance_preventive_plans IN SHARE MODE');
    expect(texts[1]).not.toContain('SELECT');
    expect(texts[1]).toContain('MAINTENANCE_RD_WORK_ITEMS');
    expect(texts[2]).toContain('LOCK TABLE maintenance_work_orders,maintenance_preventive_plans,maintenance_preventive_occurrences IN SHARE ROW EXCLUSIVE MODE');
    expect(texts[3]).toContain('LOCK TABLE operational_inventory_consumptions,maintenance_work_orders,operational_assets IN SHARE MODE');
    for (const symbol of ['export const projectionHead', 'export const projectionLookup', 'export const existsGuardPrefix', 'export const notExistsGuardPrefix']) {
      expect(texts[4]).toContain(symbol);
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
