import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));
vi.mock('../../../modules/records/server/src/adapters/native-records-read', () => ({
  RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE: 'records_rd_legal_request_source_image',
  nativeRecordsReadFirst: vi.fn(async () => null),
}));

import { nativeRecordsReadFirst } from '../../../modules/records/server/src/adapters/native-records-read';
import {
  legalRequestAttachmentSourceImage,
} from '../../../modules/records/server/src/adapters/legal-attachment-read-sources';

const srcRoot = resolve(__dirname, '../../../modules/records/server/src');
const shared = readFileSync(resolve(srcRoot, 'adapters/legal-attachment-read-sources.ts'), 'utf8');

describe('Records request-events source image native cutover', () => {
  test('plans the request image with the unchanged id and company binds', async () => {
    const db = {};
    await legalRequestAttachmentSourceImage(db as never, 'company', 'request');
    expect(nativeRecordsReadFirst).toHaveBeenCalledWith(
      'records_rd_legal_request_source_image',
      ['request', 'company'],
      'company',
      db,
      'image',
    );
  });

  test('removes the child aggregate and events SQL while retaining the source locks', () => {
    expect(shared).not.toContain('childRowAgg');
    expect(shared).not.toContain('SELECT jsonb_agg');
    expect(shared).toContain('LOCK TABLE employee_requests,employee_request_events IN SHARE ROW EXCLUSIVE MODE');
    expect(shared).toContain('LOCK TABLE approval_instances,approval_steps,approval_decisions IN SHARE ROW EXCLUSIVE MODE');
    expect(shared).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE/i);
  });

  test('r11-r28 families and all Records source locks stay independent', () => {
    const records = readFileSync(resolve(srcRoot, 'adapters/records.ts'), 'utf8');
    expect(records).not.toContain('const recordVersionExistsSql ='); // r11
    expect(records).toContain('const recordRowSelectSql ='); // r12
    expect(records).not.toContain('const referenceEdgesSql ='); // r14 retired
    expect(records).not.toContain('const recordContextDetailSql ='); // r15 retired
    expect(records).not.toContain('export const recordContextDetailSql ='); // r27/r28 retired
    const ai = readFileSync(resolve(srcRoot, 'adapters/ai-usage-projection.ts'), 'utf8');
    expect(ai).toContain('export const requestAiUsageProjection ='); // r16
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-sql.ts'), 'utf8')).toContain('export const ownerVersionExistsSql ='); // r17
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-count-sql.ts'), 'utf8')).toContain('export const requestAiUsageCountSql ='); // r18
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-exists-sql.ts'), 'utf8')).toContain('export const existsGuardSql ='); // r19
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-select-all.ts'), 'utf8')).toContain('export const selectAllWhereSql ='); // r20
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-employee-request-columns.ts'), 'utf8')).toContain('export const employeeRequestColumnsSql ='); // r21
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-projection-source-guard.ts'), 'utf8')).toContain('export const projectionSourceGuardSql ='); // r25
  });
});

describe('Records read-tail r29 retirement check', () => {
  test('retirement:ts-statements keeps the native image cut (6 -> 4)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(4);
    expect(total).toBeLessThan(6);
  });
});
