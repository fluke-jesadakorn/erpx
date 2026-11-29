import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import {
  nativeRecordsReadPlan,
  RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
} from '../../../modules/records/server/src/adapters/native-records-read';

const rust = readFileSync(
  resolve(__dirname, '../../../modules/records/server/src/adapters/native_records_read_sql.rs'),
  'utf8',
);
const sql = rust.match(
  /const SQL_LEGAL_REQUEST_SOURCE_IMAGE: &str = r#"(.*?)"#;/s,
)?.[1];
const config = JSON.stringify({
  privateBaseUrl: 'http://127.0.0.1:3197',
  timeoutMs: 1000,
  holdings: [
    {
      origin: 'https://ezze-dev.jesadakorn.com',
      holdingSlug: 'ezze',
      holdingId: 'h004',
      companyId: 'ezze-co',
    },
  ],
});

describe('native Records command-plan client', () => {
  test('the Rust source image keeps the retired bytes', () => {
    expect(sql).toBeDefined();
    expect(createHash('sha256').update(sql!).digest('hex')).toBe(
      '563da7850c2613ca153973a90f28dc92bd5473e87e1f07c55a7d6a0220fdeb98',
    );
    expect(sql!.match(/SELECT /g)).toHaveLength(6);
    expect(sql!.match(/\?/g)).toHaveLength(2);
  });

  test('sends only the allow-listed kind and values, then returns the planned statement', async () => {
    const requests: { method: string; url: URL; headers: Headers; body: string | undefined }[] = [];
    const plan = await nativeRecordsReadPlan(
      config,
      RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
      ['request', 'company'],
      'ezze-co',
      async (method, url, headers, body) => {
        requests.push({ method, url, headers, body });
        return Response.json({
          data: { statements: [{ sql: sql!, values: ['request', 'company'] }] },
        });
      },
    );
    expect(plan.sql).toBe(sql);
    expect(plan.values).toEqual(['request', 'company']);
    expect(requests).toHaveLength(1);
    expect(requests[0].method).toBe('POST');
    expect(requests[0].url.pathname).toBe('/api/v1/holdings/ezze/records/command-plan');
    expect(requests[0].headers.get('host')).toBe('ezze-dev.jesadakorn.com');
    expect(requests[0].headers.get('origin')).toBe('https://ezze-dev.jesadakorn.com');
    expect(JSON.parse(requests[0].body!)).toEqual({
      kind: RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
      values: ['request', 'company'],
    });
  });

  test('fails closed on an unknown company, mismatched binds or a non-read statement', async () => {
    const reply = (value: unknown) => async () => Response.json(value);
    await expect(
      nativeRecordsReadPlan(config, RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE, ['r', 'c'], 'other', reply({})),
    ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
    await expect(
      nativeRecordsReadPlan(
        config,
        RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
        ['r', 'c'],
        'ezze-co',
        reply({ data: { statements: [{ sql: sql!, values: ['r', 'c', 'extra'] }] } }),
      ),
    ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
    await expect(
      nativeRecordsReadPlan(
        config,
        RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
        ['r', 'c'],
        'ezze-co',
        reply({ data: { statements: [{ sql: 'DELETE FROM employee_requests', values: ['r', 'c'] }] } }),
      ),
    ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
  });
});
