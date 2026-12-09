import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import {
  SALES_RD_CALENDAR_JSONB_MEMBER,
  SALES_RD_CALENDAR_OWNER_MEMBER,
} from '../../../modules/sales/server/src/adapters/native-sales-read';

const srcRoot = resolve(__dirname, '../../../modules/sales/server/src');
const read = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const registry = read('native_sales_read_sql.rs');
const facts = read('calendar-customer-followups-facts.ts');
const transport = read('native-sales-read.ts');
const obligations = read('package-obligations.ts');
const sha = (value: string) => createHash('sha256').update(value).digest('hex');

function rustSql(constant: string): string {
  const marker = `const ${constant}: &str = "`;
  const at = registry.indexOf(marker);
  expect(at).toBeGreaterThanOrEqual(0);
  const end = registry.indexOf('";', at + marker.length);
  expect(end).toBeGreaterThan(at);
  return registry.slice(at + marker.length, end).replace(/\\"/g, '"');
}

const families = [
  ['JSONB', 'SQL_CALENDAR_JSONB_MEMBER', SALES_RD_CALENDAR_JSONB_MEMBER, 47, 'ddb288d52bf8acb52a47bf2eea49610d30b148853bd7fe66f8f3f0891f30a2de'],
  ['OWNER', 'SQL_CALENDAR_OWNER_MEMBER', SALES_RD_CALENDAR_OWNER_MEMBER, 286, '1b151d5c3b91f97a545426aad55b63b5ff385d010e05867d9c02cab041233751'],
] as const;

describe('native Sales calendar membership fragments', () => {
  test.each(families)('%s fragment is byte-identical and allow-listed', (_name, constant, kind, length, hash) => {
    const sql = rustSql(constant);
    expect(sql).toHaveLength(length);
    expect(sha(sql)).toBe(hash);
    expect((sql.match(/\?/g) ?? []).length).toBe(1);
    expect(sql.startsWith('IN')).toBe(true);
    expect(registry).toContain(`"${kind}"`);
    expect(registry).toContain('bind_count: 0,');
    expect(sql.toUpperCase()).not.toMatch(/INSERT|UPDATE |DELETE|LOCK TABLE/);
  });

  test('TS facts dispatch the native calendar statement with the fixed expression inlined', () => {
    expect(transport).toContain(`export const SALES_RD_CALENDAR_JSONB_MEMBER = '${SALES_RD_CALENDAR_JSONB_MEMBER}';`);
    expect(transport).toContain(`export const SALES_RD_CALENDAR_OWNER_MEMBER = '${SALES_RD_CALENDAR_OWNER_MEMBER}';`);
    // The calendar facts read is native-owned now (fragments inlined in the
    // registry); the fragment kinds stay registered for their other callers.
    expect(facts).toContain('SALES_RD_CALENDAR_FOLLOWUPS_PURCHASE_READ:SALES_RD_CALENDAR_FOLLOWUPS_PURCHASE_DENY');
    expect(facts).toContain('SALES_RD_CALENDAR_FOLLOWUPS_TRUE');
    expect(facts).toContain('nativeSalesReadAll<{');
    expect(facts).not.toContain('nativeSalesPlan(SALES_RD_CALENDAR_JSONB_MEMBER,[])');
    expect(facts).not.toContain('followupCustomerOrderTailRead(');
    expect(facts).not.toContain('jsonb_array_elements_text');
    expect(facts).not.toContain('people_payrollProjectionSources');
    expect(facts).not.toContain('const inList');
  });

  test('r7-r17 generators and source locks stay untouched', () => {
    for (const literal of [
      'const orderDeliveryExistsSql=',
      'const commandAuditPrefixSql=',
      'const allRows=',
      'const factKind=',
      'const scopedSource=',
      'const ecommerceOrderScope=',
    ]) expect(obligations).toContain(literal);
    expect(read('followup-purchases.ts')).toContain('const followupExists=');
    expect(read('followup-purchases.ts').match(/LOCK TABLE/g) ?? []).toHaveLength(0);
    expect(obligations).toContain('SALES_LOCK_PACKAGE_OBLIGATIONS');
  });
});
