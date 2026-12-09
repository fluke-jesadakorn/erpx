import { readFile, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { createHash } from 'node:crypto';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));

const adapters = new URL('../../../modules/maintenance/server/src/adapters/', import.meta.url);
const src = (name: string) => readFile(new URL(name, adapters), 'utf8');
const srcRoot = resolve(__dirname, '../../../modules/maintenance/server/src');
const sha = (s: string) => createHash('sha256').update(s).digest('hex');

/** r30's alias-row head still renders the Finance Work/Plan source images. The
 * local scoped CTEs that used it were removed with the native package-facts
 * cutover, so no composed CTE remains in TypeScript. */
const headWork = 'SELECT work.*';
const headPlan = 'SELECT plan.*';
const ownerTail = (table: string, alias: string, assetsSql: string) =>
  `,COALESCE(asset.source_valid AND asset.branch_id=${alias}.branch_id AND asset.department_id IS NOT DISTINCT FROM ${alias}.department_id,false) source_valid FROM ${table} ${alias} LEFT JOIN (${assetsSql}) asset ON asset.id=${alias}.asset_id AND asset.company_id=${alias}.company_id`;

describe('maintenance read-tail r30 alias-row head delegation', () => {
  it('pins the byte-identical head oracles', () => {
    expect(sha(headWork)).toBe('3e65e16a1a6202c05220c7939fb6a3ff19d3d334e71038d89410f0268c06d4b8');
    expect(sha(headPlan)).toBe('473470c3cedbffcb3f8488913194b9c3c9198622cd2e72d3932467a0eedaa0f9');
  });

  it('renders both Finance source images byte-identically through aliasRowsSql', async () => {
    const { aliasRowsSql } = await import('../../../modules/maintenance/server/src/adapters/read-tail-r30-alias-rows');
    const { maintenancePackageSettlementSources } = await import('../../../modules/maintenance/server/src/adapters/package-obligations');
    const { assetPackageSettlementSources: assets } = await import('../../../modules/assets/server/src/public/package-obligations');

    expect(aliasRowsSql('work', '')).toBe(headWork);
    expect(aliasRowsSql('plan', '')).toBe(headPlan);

    const work = aliasRowsSql('work', ownerTail('maintenance_work_orders', 'work', assets.assets));
    const plans = aliasRowsSql('plan', ownerTail('maintenance_preventive_plans', 'plan', assets.assets));
    expect(maintenancePackageSettlementSources.work).toBe(work);
    expect(maintenancePackageSettlementSources.plans).toBe(plans);
    expect(sha(maintenancePackageSettlementSources.work)).toBe('f4345473af8c4a40895e707b37b7aabd72e97335f8aa7f0fc44616e6bed77684');
    expect(sha(maintenancePackageSettlementSources.plans)).toBe('d79081edd19928e152c075010ea96f95518d77aac4840a5e54201cde66699d83');
  });

  it('keeps one head definition and removes the local scoped CTE callers', async () => {
    const helper = await src('read-tail-r30-alias-rows.ts');
    const pkg = await src('package-obligations.ts');
    expect(helper.match(/SELECT/g)).toBeNull();
    expect(helper).toContain('renderHead(heads.aliasRows');
    expect((JSON.parse(await src('read-head-sources.json')) as { aliasRows: string }).aliasRows).toBe('SELECT {alias}.*{tail}');
    expect(pkg).toContain('aliasRowsSql(alias,`,COALESCE(asset.source_valid');
    expect(pkg).not.toContain('export const scopedSourceCte=');
    expect(pkg).not.toContain('scopedSourceCte(');
    expect(pkg).not.toContain('MATERIALIZED(${scopedSourceCte');
    expect(pkg).not.toContain('WITH scope AS(SELECT ?::text company_id');
    expect(pkg).not.toContain('LOCK TABLE');
  });

  it('leaves locks, native reads and cross-owner consumers untouched', async () => {
    const names = ['package-obligations.ts', 'asset-settlement-refs.ts', 'calendar-maintenance-facts.ts', 'projection-lookup.ts', 'purchase-sources.ts', 'work.ts'];
    const texts = await Promise.all(names.map(src));
    expect(texts[0]).toContain('export const maintenancePackageSettlementSources');
    expect(texts[1]).toContain('export const settlementRefSource');
    expect(texts[1]).toContain('LOCK TABLE maintenance_work_orders,maintenance_preventive_plans IN SHARE MODE');
    expect(texts[2]).toContain('MAINTENANCE_RD_CALENDAR_FACTS_TRUE');
    expect(texts[2]).toContain('nativeMaintenanceReadAll');
    expect(texts[3]).toContain('export const projectionHead');
    expect(texts[3]).toContain('export const existsGuardPrefix');
    expect(texts[4]).toContain('LOCK TABLE maintenance_work_orders,maintenance_preventive_plans,maintenance_preventive_occurrences IN SHARE ROW EXCLUSIVE MODE');
    expect(texts[5]).not.toContain('SELECT');
    for (const text of texts) {
      expect(text).not.toMatch(/INSERT\s+INTO|DELETE\s+FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory/i);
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
