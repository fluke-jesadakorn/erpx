import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import { tableRead } from '../../../modules/sales/server/src/adapters/followup-source-sql';

const srcRoot = resolve(__dirname, '../../../modules/sales/server/src');
const read = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const followupSource = read('followup-source-sql.ts');
const registry = read('native_sales_read_sql.rs');
const workflowSource = read('workflow-notification-source.ts');
const followups = read('followups.ts');
const notifications = read('notifications.ts');
const purchases = read('followup-purchases.ts');
const obligations = read('package-obligations.ts');
const native = read('native-sales-read.ts');
const sha = (value: string) => createHash('sha256').update(value).digest('hex');

function rustSql(constant: string): string {
  const start = registry.indexOf(`const ${constant}: &str`);
  expect(start).toBeGreaterThanOrEqual(0);
  let index = registry.indexOf('"', start) + 1;
  let value = '';
  while (index < registry.length) {
    if (registry[index] === '\\') { value += registry[index + 1] === 'n' ? '\n' : registry[index + 1]; index += 2; continue; }
    if (registry[index] === '"') break;
    value += registry[index++];
  }
  return value;
}

const oracle = [
  ['SQL_NOTIFICATION_BY_FULFILLMENT', 69, '88c9880faee3b78165f52cde602412cdfd77d3474014d8595efdba5effcd868b'],
  ['SQL_FOLLOWUP_EVENTS', 80, '940dfc690909479731137f4425caab98b4d6a4d77407a902627df9c361624e16'],
  ['SQL_NOTIFICATION_SETTINGS', 72, '8f3843b3d170743fc12de888c4e4845da326bcd815db695c6986f02481a53242'],
] as const;

describe('Sales read-tail r34 pointRead folded onto native reads', () => {
  test.each(oracle)('%s stays byte-identical to the pre-r34 oracle', (constant, length, hash) => {
    const sql = rustSql(constant);
    expect(sql).toHaveLength(length);
    expect(sha(sql)).toBe(hash);
  });

  test('tableRead remains the one owner-local projection composer', () => {
    expect((followupSource.match(/export const tableRead\s*=/g) ?? []).length).toBe(1);
    expect(followupSource).toContain('export const tableRead=(columns:string,table:string)=>`SELECT ${columns} FROM ${table}`;');
    expect(tableRead('C', 'T')).toBe('SELECT C FROM T');
    expect(followupSource).not.toContain('authorityScopeRead');
  });

  test('all retired callers use native point reads and bind the same identities', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/point-read.ts'))).toBe(false);
    expect(existsSync(resolve(srcRoot, 'adapters/by-key.ts'))).toBe(false);
    expect(workflowSource).toContain('nativeSalesReadFirst<{id:string}>(SALES_RD_NOTIFICATION_BY_FULFILLMENT,[fulfillmentId],db)');
    expect(followups).toContain('nativeSalesReadAll<Row>(SALES_RD_FOLLOWUP_EVENTS,[id],write)');
    expect(notifications).toContain('nativeSalesReadFirst<Row>(SALES_RD_NOTIFICATION_SETTINGS,[actor.companyId],write)');
  });
});

describe('Sales read-tail r34 retirement check', () => {
  test('locks, cross-owner sources and native reads stay untouched', () => {
    expect(purchases).not.toContain('LOCK TABLE customer_followups,customer_followup_events IN SHARE ROW EXCLUSIVE MODE');
    expect(obligations).toContain('SALES_LOCK_PACKAGE_OBLIGATIONS');
    expect(followupSource).not.toContain('@erpx/people-payroll-server/public/commercial-owner-projection-sources');
    expect(followupSource).not.toContain('export const clockNowMs=');
    expect(followupSource).not.toContain('@erpx/commercial-server/public/purchased-capability-sql');
    expect(native).toContain('export const SALES_RD_PRICE_LIST_ACTIVE');
    expect(native).toContain('export const SALES_RD_NOTIFICATION_RECONCILIATION_INSTALLED');
  });

  test('retirement:ts-statements drops from 46 to 14', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
      }
    };
    walk(srcRoot);
    // r34: pointRead no longer inlines SELECT; it delegates to tableRead (-1).
    // r18: authority reads and the scope tuple moved to the native registry (-2).
    // r35: delivery-presence head shared by order/return/notice guards (-1).
    expect(total).toBe(14);
    expect(total).toBeLessThan(46);
  });
});
