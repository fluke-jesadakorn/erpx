import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';
import { manufacturingStockFootprintSelect } from '../../../modules/manufacturing/server/src/adapters/manufacturing-read-tail-r23-sql';

const adapter = (name: string) => new URL(`../../../modules/manufacturing/server/src/adapters/${name}`, import.meta.url);

/** Native commerce output-product join, expanded exactly as the retired r15
 * call sites passed it. */
const JP = 'JOIN commerce_products p ON p.id=s.output_product_id';

const ORDERS = `SELECT o.*,s.name specification_name,p.name output_name FROM manufacturing_orders o JOIN manufacturing_specifications s ON s.id=o.specification_id ${JP} WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) ORDER BY o.updated_at DESC`;
const SCOPED = `SELECT o.*,s.output_product_id,s.batch_quantity_milli,p.tracking_mode output_tracking_mode FROM manufacturing_orders o JOIN manufacturing_specifications s ON s.id=o.specification_id ${JP} WHERE o.id=? AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?)`;
const DETAILED = `SELECT o.*,s.name specification_name,s.mode,p.name output_name,p.tracking_mode output_tracking_mode FROM manufacturing_orders o JOIN manufacturing_specifications s ON s.id=o.specification_id ${JP} WHERE o.id=? AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?)`;

async function tsFiles(directory: URL): Promise<URL[]> {
  const found: URL[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory));
  }
  return found;
}

describe('manufacturing read-tail r34 r15/r23 head-fold retirement', () => {
  it('pins the three order witnesses byte-identically in the native owner registry', async () => {
    const native = await readFile(new URL('../../../modules/manufacturing/server/src/public/native_command.rs', import.meta.url), 'utf8');
    for (const sql of [ORDERS, DETAILED, SCOPED]) expect(native).toContain(sql);
    for (const sql of [ORDERS, DETAILED, SCOPED]) {
      expect(sql).toContain('SELECT ');
      expect(sql).toContain(' FROM manufacturing_orders o JOIN manufacturing_specifications s ON s.id=o.specification_id');
      expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('delegates the r23 footprint head without residual inline SQL', async () => {
    const r23 = await readFile(adapter('manufacturing-read-tail-r23-sql.ts'), 'utf8');

    expect(r23.match(/export const manufacturingStockFootprintSelect/g) ?? []).toHaveLength(1);
    expect(r23).not.toMatch(/prepare\(|\.run\(|\.all\(|\.first\(/);
    expect(r23).toContain("from './manufacturing-read-tail-r36-sql'");
    expect(r23).toContain('manufacturingOwnerTableSelect(columns, `orders o JOIN ${table} ${alias} ON ${on}`)');
    expect(r23).not.toContain('`SELECT ${columns} FROM manufacturing_orders');
    expect(manufacturingStockFootprintSelect('x', 'manufacturing_specifications', 's', 's.id=o.specification_id'))
      .toBe('SELECT x FROM manufacturing_orders o JOIN manufacturing_specifications s ON s.id=o.specification_id');
  });

  it('routes the order readers to native kinds and retires the r15 helper', async () => {
    const caller = await readFile(adapter('production-command-sources.ts'), 'utf8');
    expect(caller).not.toContain('manufacturingOrderJoinSelect(');
    expect(caller).toContain('MANUFACTURING_RD_ORDERS');
    expect(caller).toContain('MANUFACTURING_RD_ORDER_DETAIL');
    expect(caller).toContain('MANUFACTURING_RD_SCOPED_ORDER');
  });

  it('leaves locks/native/cross-owner witnesses untouched', async () => {
    const caller = await readFile(adapter('production-command-sources.ts'), 'utf8');
    expect(caller).toContain('MANUFACTURING_LOCK_ORDER');
    const locks = await readFile(adapter('finance-record-sources.ts'), 'utf8');
    expect(locks).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES');
    expect(locks).toContain('MANUFACTURING_LOCK_SOURCES');
    const r23 = await readFile(adapter('manufacturing-read-tail-r23-sql.ts'), 'utf8');
    expect(r23).not.toMatch(/LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE/i);
  });

  it('pins the manufacturing owner SELECT KPI at 30 after the retirement cut', async () => {
    let total = 0;
    for (const file of await tsFiles(new URL('../../../modules/manufacturing/server/src/', import.meta.url))) {
      total += (await readFile(file, 'utf8')).split('SELECT').length - 1;
    }
    expect(total).toBe(27);
    expect(total).toBeLessThan(50);
  });
});
