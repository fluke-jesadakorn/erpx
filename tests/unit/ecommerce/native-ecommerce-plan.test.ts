import { describe, expect, test, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
import {
  LOCK_CART,
  LOCK_CHECKOUT,
  LOCK_COMMERCE_PRODUCTS,
  LOCK_ECOMMERCE_SOURCES,
  LOCK_PACKAGE_SOURCES,
  RD_CART,
  RD_SOURCE_CART,
  RD_SOURCE_CHANNEL,
  RD_SOURCE_LISTING,
  RD_SOURCE_CHECKOUT,
  ecommerceNativeLock,
  ecommerceNativePlan,
  ecommerceNativeRead,
  ecommercePlanSql,
} from '../../../modules/ecommerce/server/src/adapters/ecommerce-read-tail-r3-sources';
import { ecommerceCommerceSourceReadLocks } from '../../../modules/ecommerce/server/src/adapters/commerce-source-locks';
import { OperationalAttachmentEcommerceFacts } from '../../../modules/ecommerce/server/src/adapters/attachments-operational-facts';

const srcRoot = resolve(__dirname, '../../../modules/ecommerce/server/src');
const read = (path: string) => readFileSync(resolve(srcRoot, path), 'utf8');
const contract = JSON.parse(read('adapters/ecommerce-read-tail-r3-sources.json')) as Record<string, string>;
const cartScope = 'c.company_id=? AND (?::text IS NULL OR c.branch_id=?) AND (?::text IS NULL OR c.department_id=?)';
const cartRead = `SELECT c.* FROM ecommerce_carts c WHERE c.id=? AND ${cartScope}`;

function recorder() {
  const calls: { sql: string; values: unknown[] }[] = [];
  const db = {
    prepare(sql: string) {
      return {
        bind(...values: unknown[]) {
          calls.push({ sql, values });
          return {} as never;
        },
      };
    },
  };
  return { db: db as never, calls };
}

describe('Ecommerce read-tail r3 native plan contract', () => {
  test('the cart read and lock are byte-identical with six ordered binds', () => {
    expect(ecommercePlanSql(RD_CART)).toBe(cartRead);
    expect(ecommercePlanSql(LOCK_CART)).toBe(`${cartRead} FOR UPDATE`);
    expect((ecommercePlanSql(RD_CART).match(/\?/g) ?? []).length).toBe(6);
    expect((ecommercePlanSql(LOCK_CART).match(/\?/g) ?? []).length).toBe(6);
    expect(ecommercePlanSql(LOCK_CHECKOUT).endsWith('FOR UPDATE OF x,c,o')).toBe(true);
    expect((ecommercePlanSql(LOCK_CHECKOUT).match(/\?/g) ?? []).length).toBe(6);
  });

  test('the three source locks stay byte-identical and bind-free', () => {
    expect(ecommercePlanSql(LOCK_COMMERCE_PRODUCTS)).toBe('LOCK TABLE commerce_products IN SHARE MODE');
    expect(ecommercePlanSql(LOCK_ECOMMERCE_SOURCES)).toBe('LOCK TABLE ecommerce_channels,ecommerce_listings,ecommerce_carts,ecommerce_cart_lines,ecommerce_checkouts,ecommerce_fulfillment_links,ecommerce_return_links IN SHARE ROW EXCLUSIVE MODE');
    expect(ecommercePlanSql(LOCK_PACKAGE_SOURCES)).toBe('LOCK TABLE command_receipts,audit_events,money_transaction_snapshots IN SHARE MODE');
    for (const kind of [LOCK_COMMERCE_PRODUCTS, LOCK_ECOMMERCE_SOURCES, LOCK_PACKAGE_SOURCES]) {
      expect((ecommercePlanSql(kind).match(/\?/g) ?? []).length).toBe(0);
    }
  });

  test('the plan adapter prepares on the caller unit with unchanged binds', () => {
    const readRecorder = recorder();
    ecommerceNativeRead(readRecorder.db, RD_CART, ['cart-1', 'company', null, null, null, null]);
    expect(readRecorder.calls).toEqual([{ sql: cartRead, values: ['cart-1', 'company', null, null, null, null] }]);

    const lockRecorder = recorder();
    ecommerceNativeLock(lockRecorder.db, LOCK_CART, ['cart-1', 'company', 'branch', 'branch', 'department', 'department']);
    expect(lockRecorder.calls[0]).toEqual({
      sql: `${cartRead} FOR UPDATE`,
      values: ['cart-1', 'company', 'branch', 'branch', 'department', 'department'],
    });

    const sourceRecorder = recorder();
    const statements = ecommerceCommerceSourceReadLocks(sourceRecorder.db);
    expect(statements).toHaveLength(1);
    expect(sourceRecorder.calls).toEqual([{ sql: ecommercePlanSql(LOCK_ECOMMERCE_SOURCES), values: [] }]);
  });

  test('the four source-identity reads prepare on the caller unit with one bind', () => {
    for (const [kind, id] of [
      [RD_SOURCE_CHANNEL, 'channel-1'],
      [RD_SOURCE_LISTING, 'listing-1'],
      [RD_SOURCE_CART, 'cart-1'],
      [RD_SOURCE_CHECKOUT, 'checkout-1'],
    ] as const) {
      const { db, calls } = recorder();
      ecommerceNativeRead(db, kind, [id]);
      expect(calls).toEqual([{ sql: ecommercePlanSql(kind), values: [id] }]);
      expect((ecommercePlanSql(kind).match(/\?/g) ?? []).length).toBe(1);
      expect(ecommercePlanSql(kind).trim()).toMatch(/^SELECT /);
    }
    const boundary = read('adapters/purchase-boundary.ts');
    expect(boundary).toContain('ecommerceNativeRead(database,kind,[target.id])');
    expect(boundary).not.toContain('database.prepare(sql)');
  });

  test('kind categories and bind arity fail closed', () => {
    const { db } = recorder();
    expect(() => ecommerceNativeRead(db, LOCK_CART, [])).toThrow('ECOMMERCE_NATIVE_READ_KIND_REQUIRED');
    expect(() => ecommerceNativeLock(db, RD_CART)).toThrow('ECOMMERCE_NATIVE_LOCK_KIND_REQUIRED');
    expect(() => ecommerceNativePlan(db, RD_CART, [])).toThrow('ECOMMERCE_NATIVE_PLAN_BINDS_INVALID');
    expect(() => ecommerceNativeLock(db, LOCK_ECOMMERCE_SOURCES, [1])).toThrow('ECOMMERCE_NATIVE_PLAN_BINDS_INVALID');
  });

  test('the attachment version step is planned through the platform helper', () => {
    const { db, calls } = recorder();
    OperationalAttachmentEcommerceFacts(db).versionStep('ecommerce_listing', 'listing-1', 3, 7);
    expect(calls).toEqual([{
      sql: 'UPDATE ecommerce_listings SET version=version+1,updated_at=? WHERE id=? AND version=?',
      values: [7, 'listing-1', 3],
    }]);
    expect(calls).toHaveLength(1);
  });

  test('the Rust contract owns every kind and remains a single statement', () => {
    const rust = read('adapters/ecommerce_read_tail_r3.rs');
    const json = read('adapters/ecommerce-read-tail-r3-sources.json');
    const keys = {
      [RD_CART]: 'ecommerceCartRead',
      [RD_SOURCE_CHANNEL]: 'ecommerceSourceChannelRead',
      [RD_SOURCE_LISTING]: 'ecommerceSourceListingRead',
      [RD_SOURCE_CART]: 'ecommerceSourceCartRead',
      [RD_SOURCE_CHECKOUT]: 'ecommerceSourceCheckoutRead',
      [LOCK_CART]: 'ecommerceCartLock',
      [LOCK_CHECKOUT]: 'ecommerceCheckoutLock',
      [LOCK_COMMERCE_PRODUCTS]: 'ecommerceCommerceProductsLock',
      [LOCK_ECOMMERCE_SOURCES]: 'ecommerceEcommerceSourcesLock',
      [LOCK_PACKAGE_SOURCES]: 'ecommercePackageSourcesLock',
    } as const;
    for (const kind of Object.keys(keys) as (keyof typeof keys)[]) {
      expect(rust).toContain(kind);
      expect(contract).toHaveProperty(keys[kind]);
    }
    expect(json).not.toContain(';');
    expect(rust).toContain('include_str!("ecommerce-read-tail-r3-sources.json")');
  });
});
