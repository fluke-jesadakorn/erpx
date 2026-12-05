import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import { audit } from '../../../scripts/testing/ts-sql-execution-audit';

const srcRoot = resolve(__dirname, '../../../modules/sales/server/src');
const read = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const registry = read('native_sales_read_sql.rs');
const locks = read('native_lock_sql.rs');
const transport = read('native-sales-read.ts');
const pricing = read('pricing-purchases.ts');
const purchases = read('followup-purchases.ts');
const metric = read('metric-purchases.ts');
const notifications = read('notifications.ts');
const workflow = read('workflow-notification-source.ts');
const followups = read('followups.ts');
const obligations = read('package-obligations.ts');
const followupSource = read('followup-source-sql.ts');
const sha = (value: string) => createHash('sha256').update(value).digest('hex');

function rustSql(text: string, constant: string): string {
  const start = text.indexOf(`const ${constant}: &str`);
  expect(start).toBeGreaterThanOrEqual(0);
  let index = text.indexOf('"', start) + 1;
  let value = '';
  while (index < text.length) {
    if (text[index] === '\\') {
      const escape = text[index + 1];
      if (escape === 'n') { value += '\n'; index += 2; continue; }
      if (escape === '"') { value += '"'; index += 2; continue; }
      if (escape === '\\') { value += '\\'; index += 2; continue; }
      throw new Error(`UNKNOWN_RUST_ESCAPE:${escape}`);
    }
    if (text[index] === '"') break;
    value += text[index++];
  }
  return value;
}

const reads = [
  ['SQL_NOTIFICATION_SETTINGS', 72, '8f3843b3d170743fc12de888c4e4845da326bcd815db695c6986f02481a53242', 1],
  ['SQL_NOTIFICATION_BY_FULFILLMENT', 69, '88c9880faee3b78165f52cde602412cdfd77d3474014d8595efdba5effcd868b', 1],
  ['SQL_FOLLOWUP_EVENTS', 80, '940dfc690909479731137f4425caab98b4d6a4d77407a902627df9c361624e16', 1],
  ['SQL_FOLLOWUP_GUARD', 43, 'fcdcadb09e06f2afd13d38d5ea1041d98c17d85fd63e78198c995b7824d0f4a8', 1],
  ['SQL_PRICING_SCOPE_READ', 672, '172d6ec948d417cbe094a4f2680dff96c5807b1ae3749da9036868635e4da27d', 4],
  ['SQL_PRICING_SCOPE_SALES', 673, '7615bc154c1cc18a3597d1ec696a9a7e0b35f6dc1f35490b517162caa56984ab', 4],
  ['SQL_FOLLOWUP_AUTHORITY', 686, '27dd2ceb1b57757c4d4a227733a0442b27f86092e8c46cbd661da3bcea0a74ab', 6],
  ['SQL_METRIC_AUTHORITY', 840, '8fdc97d69ebb06f24bba2824dfdb3009c57ee9ec0fc03d16a9f3921d4501e87c', 7],
] as const;

describe('Sales read-tail r18 native cutover', () => {
  test.each(reads)('%s is byte-identical and allow-listed', (constant, length, hash, binds) => {
    const sql = rustSql(registry, constant);
    expect(sql).toHaveLength(length);
    expect(sha(sql)).toBe(hash);
    expect((sql.match(/\?/g) ?? []).length).toBe(binds);
    expect(registry).toContain(`"${constant.replace('SQL_', 'SALES_RD_').toLowerCase()}"`);
    expect(registry).toContain(`bind_count: ${binds},`);
    for (const word of ['INSERT', 'UPDATE ', 'DELETE', 'LOCK TABLE']) expect(sql.toUpperCase()).not.toContain(word);
  });

  test('the removed TS SQL helpers and call sites are absent', () => {
    for (const file of ['by-key.ts', 'point-read.ts', 'read-tail-r29-sql.ts']) {
      expect(existsSync(resolve(srcRoot, 'adapters', file))).toBe(false);
    }
    expect(followupSource).not.toContain('authorityScopeRead');
    expect(followupSource).not.toContain('actorScopeTuple');
    expect(pricing).not.toContain('authorityScopeRead');
    expect(pricing).not.toContain('scopeTuple');
    expect(metric).not.toContain('authorityScopeRead');
    expect(metric).not.toContain('crmAssignmentExists');
    expect(purchases).not.toContain('authorityScopeRead');
    expect(purchases).not.toContain('actorScopeTuple');
    expect(notifications).not.toContain('byKey(');
    expect(workflow).not.toContain('pointRead(');
    expect(followups).not.toContain('pointRead(');
  });

  test('callers transport only bounded identities through the native plan', () => {
    expect(transport).toContain("export const SALES_RD_NOTIFICATION_SETTINGS = 'sales_rd_notification_settings';");
    expect(transport).toContain("export const SALES_RD_METRIC_AUTHORITY = 'sales_rd_metric_authority';");
    expect(transport).toContain("export const SALES_LOCK_PACKAGE_OBLIGATIONS = 'sales_lock_package_obligations';");
    expect(transport).toContain('export async function nativeSalesLock(');
    expect(notifications).toContain('nativeSalesReadFirst<Row>(SALES_RD_NOTIFICATION_SETTINGS,[actor.companyId],write)');
    expect(workflow).toContain('nativeSalesReadFirst<{id:string}>(SALES_RD_NOTIFICATION_BY_FULFILLMENT,[fulfillmentId],db)');
    expect(followups).toContain('nativeSalesReadAll<Row>(SALES_RD_FOLLOWUP_EVENTS,[id],write)');
    expect(purchases).toContain('SALES_RD_FOLLOWUP_AUTHORITY');
    expect(purchases).toContain('SALES_RD_FOLLOWUP_GUARD');
    expect(metric).toContain('SALES_RD_METRIC_AUTHORITY');
    expect(pricing).toContain('SALES_RD_PRICING_SCOPE_READ');
    expect(pricing).toContain('SALES_RD_PRICING_SCOPE_SALES');
  });

  test('the package source lock is a native lock kind', () => {
    const sql = rustSql(locks, 'SQL_SALES_LOCK_PACKAGE_OBLIGATIONS');
    expect(sql).toHaveLength(381);
    expect(sha(sql)).toBe('0fee5f5aef552e5c4d8f189287d17d39cb35aa26357257181a20275020ccf0f2');
    expect((sql.match(/\?/g) ?? []).length).toBe(0);
    expect(locks).toContain('pub const SALES_LOCK_PACKAGE_OBLIGATIONS: &str = "sales_lock_package_obligations";');
    expect(obligations).toContain('nativeSalesLock(SALES_LOCK_PACKAGE_OBLIGATIONS,[],database)');
    expect(obligations).not.toContain('LOCK TABLE sales_price_lists,sales_price_list_items,customer_followups');
  });

  test('retained dynamic builders stay cross-owner and bounded', () => {
    for (const code of [read('calendar-customer-followups-facts.ts'), read('customers.ts'), read('followup-purchases.ts')]) {
      expect(code).toContain('followupCustomerOrder');
    }
    expect(read('commerce-facts.ts')).toContain('assertion(db,facts.key,facts.guardId');
    expect(read('commerce-owner-sources.ts')).toContain('LOCK TABLE sales_price_lists,sales_price_list_items IN SHARE MODE');
  });

  test('strict Sales SQL execution findings drop to the retained dynamic families', () => {
    const findings = audit().filter(finding => finding.path.startsWith('modules/sales/'));
    expect(findings).toHaveLength(7);
    expect(findings.every(finding => ['calendar-customer-followups-facts.ts', 'commerce-facts.ts', 'commerce-owner-sources.ts', 'customers.ts', 'followup-purchases.ts', 'followups.ts'].some(file => finding.path.endsWith(file)))).toBe(true);
  });

  test('retirement:ts-statements drops from 16 to 14', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(14);
  });
});
