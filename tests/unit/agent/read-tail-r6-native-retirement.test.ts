import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import type { SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { audit } from '../../../scripts/testing/ts-sql-execution-audit';
import {
  isNativeOwnerWriteNoop,
  nativeOwnerWriteNoop,
  nativeOwnerWriteNoopSql,
} from '../../../modules/agent/server/src/adapters/native-owner-write';

const srcRoot = resolve(__dirname, '../../../modules/agent/server/src');
const read = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

describe('Agent read-tail r6 native retirement', () => {
  it('leaves exactly the two dynamic cross-owner projections (3 -> 2)', () => {
    const findings = audit().filter(finding => finding.path.startsWith('modules/agent/server/src/'));
    expect(findings.map(finding => `${finding.path}:${finding.kind}`)).toEqual([
      'modules/agent/server/src/adapters/ai-gateway.ts:literal',
      'modules/agent/server/src/adapters/executive-metric-projections.ts:sql-value',
    ]);
  });

  it('prepares the inert no-op through the shared native statement helper byte for byte', () => {
    const calls: Array<{ sql: string; values: unknown[] }> = [];
    let prepared = '';
    const statement = {
      bind: (...values: unknown[]) => {
        calls.push({ sql: prepared, values });
        return statement as unknown as SqlStatement;
      },
      first: async () => null,
      all: async () => ({ results: [], success: true, meta: { changes: 0, duration: 0 } }),
      run: async () => ({ results: [], success: true, meta: { changes: 0, duration: 0 } }),
      raw: async () => [],
    } as unknown as SqlStatement;
    const db = {
      prepare(sql: string) {
        prepared = sql;
        return statement;
      },
    };

    const noop = nativeOwnerWriteNoop(db);

    expect(nativeOwnerWriteNoopSql).toBe('SELECT 1');
    expect(calls).toEqual([{ sql: 'SELECT 1', values: [] }]);
    expect(isNativeOwnerWriteNoop(noop)).toBe(true);
  });

  it('keeps the Agent write transport free of direct SQL preparation', () => {
    const source = read('native-owner-write.ts');
    expect(source).toContain('nativeStatement(db, { sql: nativeOwnerWriteNoopSql, values: [] })');
    expect(source).not.toContain('db.prepare(');
    expect(source).not.toMatch(/\.prepare\(/);
  });

  it('pins the residuals as composed cross-owner scope and a dynamic metric projection', () => {
    const gateway = read('ai-gateway.ts');
    const metric = read('executive-metric-projections.ts');
    expect(gateway).toContain('bootstrap.scopeFence');
    expect(gateway).toContain('company.scopeFence');
    expect(metric).toContain('agentMetricCountSql');
    expect(metric).toContain('sourceDb.prepare(sql)');
  });
});
