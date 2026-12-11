import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import {
  reservedStockAggSql,
} from '../../../modules/inventory/server/src/adapters/read-tail-sql';

const srcRoot = resolve(__dirname, '../../../modules/inventory/server/src');
const adapterDir = resolve(srcRoot, 'adapters');
const src = (name: string) => readFileSync(resolve(adapterDir, name), 'utf8');
const selectCount = (text: string) => (text.match(/SELECT /g) ?? []).length;
const readOnly = (sql: string) => {
  expect(sql).toContain('SELECT ');
  expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
}

// Lane-18 cutover retired the POS stock snapshot from TypeScript: the axum
// owner now owns reservedStockAggSql and qualityHeldExistsSql for that read, so
// pos-facts.ts is no longer a composed-SQL caller.
const reservedOwners = [
  ['commerce-page-sources.ts', 0],
  ['commerce-joined-facts.ts', 0],
] as const;
const qualityOwners: readonly (readonly [string, number])[] = [];
const imageOwners = [] as const;

describe('Inventory read-tail r17 parameterized agg/EXISTS-family dedupe', () => {
  test('canonical helpers render the exact byte-identical SQL and stay read-only', () => {
    expect(reservedStockAggSql('r.warehouse_id=s.warehouse_id AND r.product_id=s.product_id'))
      .toBe('COALESCE((SELECT SUM(r.quantity_milli) FROM inventory_active_reservations r WHERE r.warehouse_id=s.warehouse_id AND r.product_id=s.product_id),0)');
    expect(reservedStockAggSql('r.order_line_id=l.id'))
      .toBe('COALESCE((SELECT SUM(r.quantity_milli) FROM inventory_active_reservations r WHERE r.order_line_id=l.id),0)');
    for (const sql of [
      reservedStockAggSql('r.order_line_id=l.id'),
    ]) readOnly(sql);
  });

  test('each r17 helper literal is defined exactly once in the canonical owner', () => {
    const shared = src('read-tail-sql.ts');
    expect(shared.split('COALESCE((SELECT SUM(r.quantity_milli) FROM inventory_active_reservations r WHERE ${predicate}),0)')).toHaveLength(2);
    expect(shared).not.toContain('export const qualityHeldExistsSql'); // retired to native plans
    expect(shared).not.toContain('export const initialPhysicalCountImageSql'); // retired to INVENTORY_RD_*_COUNT_SOURCE_IMAGE plans
  });

  test('commerce page sources are planned by the native registry, no TS statement text', () => {
    const page = src('commerce-page-sources.ts');
    expect(page).toContain('inventory_rd_commerce_stock_page');
    expect(page).toContain('inventory_rd_commerce_movements_page');
    expect(page).not.toContain('SELECT s.*');
    expect(page).not.toContain('SELECT m.*');
    expect(page).not.toContain('reservedStockAggSql');
    expect(selectCount(page)).toBe(0);
    // The shared helper literal stays in its canonical owner for the
    // retained read tail; only the commerce page call site retired.
    expect(src('read-tail-sql.ts')).toContain('export const reservedStockAggSql');
  });

  test('active-reservation SUM is composed, never inlined, in every named adapter', () => {
    const inline = 'COALESCE((SELECT SUM(r.quantity_milli) FROM inventory_active_reservations r WHERE ';
    for (const [name] of reservedOwners) expect(src(name), name).not.toContain(inline);
    for (const [name, calls] of reservedOwners) {
      expect(src(name).match(/reservedStockAggSql\(/g) ?? [], name).toHaveLength(calls);
    }
    // The commerce order-line availability guard is owner-planned in Rust.
    expect(src('commerce-joined-facts.ts')).toContain("'inventory_guard_commerce_order_line_available'");
  });

  test('quality_held EXISTS guard is composed, never inlined, in every named adapter', () => {
    const inline = 'CASE WHEN EXISTS(SELECT 1 FROM (${qualityProjectionSources.inventory_quality_holds}) h WHERE ';
    for (const [name] of qualityOwners) expect(src(name), name).not.toContain(inline);
    for (const [name, calls] of qualityOwners) {
      expect(src(name).match(/qualityHeldExistsSql\(/g) ?? [], name).toHaveLength(calls);
    }
  });

  test('initial-count image source adapters use fixed native read plans', () => {
    const inline = 'EXISTS(SELECT 1 FROM inventory_counts c WHERE c.id=source.id AND (?::text IS NULL OR c.branch_id=?))';
    for (const name of imageOwners) {
      const text = src(name);
      expect(text, name).not.toContain(inline);
      expect(text.match(/initialPhysicalCountImageSql\(/g) ?? [], name).toHaveLength(1);
    }
    // Manufacturing and POS source images are now fixed native read plans.
    const manufacturing = src('manufacturing-initial-physical-stock-count-source.ts');
    expect(manufacturing).not.toContain('initialPhysicalCountImageSql');
    expect(manufacturing).toContain('inventory_rd_manufacturing_count_source_image');
    const pos = src('pos-initial-physical-stock-count-source.ts');
    expect(pos).not.toContain('initialPhysicalCountImageSql');
    expect(pos).toContain('inventory_rd_pos_count_source_image');
  });

  test('retirement:ts-statements stays strictly below the r17 BEFORE=416 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += selectCount(readFileSync(path, 'utf8'));
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(416);
  });
});
