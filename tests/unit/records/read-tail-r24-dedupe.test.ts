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

describe('Records request attachment source image native cutover', () => {
  test('routes the whole request image through the allow-listed native plan', async () => {
    const db = {};
    await legalRequestAttachmentSourceImage(db as never, 'c1', 'r1');
    expect(nativeRecordsReadFirst).toHaveBeenCalledWith(
      'records_rd_legal_request_source_image',
      ['r1', 'c1'],
      'c1',
      db,
      'image',
    );
  });

  test('keeps source leases and removes the TypeScript child aggregate SQL', () => {
    expect(shared).toContain('LOCK TABLE employee_requests,employee_request_events IN SHARE ROW EXCLUSIVE MODE');
    expect(shared).toContain('LOCK TABLE approval_instances,approval_steps,approval_decisions IN SHARE ROW EXCLUSIVE MODE');
    expect(shared).not.toContain('childRowAgg');
    expect(shared).not.toContain('SELECT ');
    expect(shared).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE/i);
    expect(shared).toContain('nativeRecordsReadFirst<string>');
  });

  test('r11-r23 families and all Records source locks stay independent', () => {
    const records = readFileSync(resolve(srcRoot, 'adapters/records.ts'), 'utf8');
    expect(records).not.toContain('const recordVersionExistsSql ='); // r11
    expect(records).toContain('const recordRowSelectSql ='); // r12
    expect(records).not.toContain('const referenceEdgesSql ='); // r14 retired
    expect(records).not.toContain('const recordContextDetailSql ='); // r15 retired
    const ai = readFileSync(resolve(srcRoot, 'adapters/ai-usage-projection.ts'), 'utf8');
    expect(ai).toContain('export const requestAiUsageProjection ='); // r16
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-sql.ts'), 'utf8')).toContain('export const ownerVersionExistsSql ='); // r17
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-count-sql.ts'), 'utf8')).toContain('export const requestAiUsageCountSql ='); // r18
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-exists-sql.ts'), 'utf8')).toContain('export const existsGuardSql ='); // r19
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-select-all.ts'), 'utf8')).toContain('export const selectAllWhereSql ='); // r20
    expect(readFileSync(resolve(srcRoot, 'adapters/read-tail-employee-request-columns.ts'), 'utf8')).toContain('export const employeeRequestColumnsSql ='); // r21
  });
});

describe('Records read-tail r24 retirement check', () => {
  test('retirement:ts-statements drops the child aggregate and image SQL (6 -> 4)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // The legal request source-image and its child aggregate moved to the
    // native Records command-plan registry: 6 -> 4.
    expect(total).toBe(4);
    expect(total).toBeLessThan(6);
  });
});
