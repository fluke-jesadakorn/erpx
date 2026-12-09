import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import { SALES_RD_OWNER_NAME_PROJECTION } from '../../../modules/sales/server/src/adapters/native-sales-read';

const srcRoot = resolve(__dirname, '../../../modules/sales/server/src');
const read = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const registry = read('native_sales_read_sql.rs');
const shared = read('followup-source-sql.ts');
const followups = read('followups.ts');
const calendar = read('calendar-customer-followups-facts.ts');

describe('native Sales owner-name projection', () => {
  test('retired projection literal is byte-identical in the Rust registry', () => {
    const marker = 'const SQL_OWNER_NAME_PROJECTION: &str = "';
    const at = registry.indexOf(marker);
    expect(at).toBeGreaterThanOrEqual(0);
    const end = registry.indexOf('";', at + marker.length);
    expect(end).toBeGreaterThan(at);
    const sql = registry.slice(at + marker.length, end).replace(/\\"/g, '"');
    expect(sql).toHaveLength(347);
    expect(createHash('sha256').update(sql).digest('hex')).toBe(
      'b96e9c3bb47b4403ad7719ae87c607b816addf96bf1ceb598a135574f34774ae',
    );
    expect((sql.match(/\?/g) ?? []).length).toBe(0);
    expect(registry).toContain(`"${SALES_RD_OWNER_NAME_PROJECTION}"`);
    expect(registry).toContain('bind_count: 0,');
  });

  test('TS callers compose the planned fragment with no SQL mirror', () => {
    expect(shared).not.toContain('export const ownerNameProjection=');
    // Calendar and followups list reads are native-owned (owner_name inlined
    // in the registry), while the followups evidence read still plans the fragment.
    expect(calendar).not.toContain('nativeSalesPlan(SALES_RD_OWNER_NAME_PROJECTION,[])');
    expect(calendar).toContain('SALES_RD_CALENDAR_FOLLOWUPS_TRUE');
    expect(calendar).not.toContain('${ownerName}');
    expect(calendar).not.toContain('${ownerNameProjection}');
    expect(followups).toContain('nativeSalesPlan(SALES_RD_OWNER_NAME_PROJECTION,[])');
    expect(followups).not.toContain('${ownerName}');
    expect(followups).not.toContain('${ownerNameProjection}');
  });
});
