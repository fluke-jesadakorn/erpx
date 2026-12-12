import { describe, expect, test } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const src = (name: string) => readFileSync(resolve(__dirname, '../../../modules/commercial/server/src/adapters', name), 'utf8');
const rust = () => src('../public/native_read.rs');

describe('Commercial read-tail r7 seat snapshot retirement', () => {
  test('the seat snapshot and summary reads are native owner kinds', () => {
    expect(() => src('commercial-read-tail-r7-sources.ts')).toThrow();
    const seats = src('seats.ts');
    expect(seats).toContain("nativeCommercialOwnerRead('projection.seat-snapshot')");
    expect(seats).toContain("nativeCommercialOwnerRead('projection.seat-summary-rows')");
    expect(seats).not.toContain('COMMERCIAL_RD_SEAT_');
    expect(seats).not.toContain('holdingMonthReadSql');
    expect(seats).not.toContain('SELECT snapshot_id,seat_coverage');
    expect(seats).not.toContain('SELECT intervals_json');
  });

  test('the exact seat bytes remain owner-planned with two binds', () => {
    const owner = rust();
    expect(owner).toContain('"SELECT snapshot_id,seat_coverage,seat_source_count FROM billing_usage_snapshots WHERE holding_id=? AND month=?"');
    expect(owner).toContain('"SELECT intervals_json::text intervals_json,snapshot_id FROM billing_seat_usage WHERE holding_id=? AND month=?"');
  });
});
