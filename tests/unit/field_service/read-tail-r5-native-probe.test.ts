import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import {
  requireServiceWorkspaceRecordRead,
  serviceSourceReadScope,
} from '../../../modules/field-service/server/src/adapters/record-purchases';

const srcRoot = resolve(__dirname, '../../../modules/field-service/server/src');
const read = (path: string) => readFileSync(resolve(srcRoot, path), 'utf8');
const sha = (s: string) => createHash('sha256').update(s).digest('hex');
const probes = JSON.parse(read('adapters/record-probe-sources.json')) as {
  sourceReadScopeProbe: string;
  workspaceRecordProbe: string;
};

// Byte oracle for the retired direct-execution guard statement (r3 contract).
const IDS = 'SELECT id FROM field_service_agreements UNION SELECT id FROM field_service_orders';
const GUARD = `SELECT 1 FROM (${IDS}) native_field_record WHERE id=?`;

const mockDatabase = (row: unknown) => {
  const prepared: string[] = [];
  const bound: unknown[][] = [];
  const database = {
    prepare(sql: string) {
      prepared.push(sql);
      return {
        bind(...args: unknown[]) {
          bound.push(args);
          return { first: async () => row };
        },
      };
    },
  };
  return { database, prepared, bound };
};

describe('field_service read-tail r5 native guard cutover', () => {
  test('the fail-closed guard executes the byte-identical owner probe through the platform native-plan transport', async () => {
    const { database, prepared, bound } = mockDatabase(null);
    await expect(requireServiceWorkspaceRecordRead(database as never, {} as never, 'projects', 'missing')).resolves.toBeUndefined();
    expect(prepared).toEqual([GUARD]);
    expect(prepared[0]).toBe(probes.workspaceRecordProbe);
    expect(bound).toEqual([['missing']]);
  });

  test('a generic image matching a native id still fails closed with 503', async () => {
    const { database } = mockDatabase({ 1: 1 });
    await expect(requireServiceWorkspaceRecordRead(database as never, {} as never, 'projects', 'native')).rejects.toMatchObject({ status: 503, code: 'FIELD_RECORD_SOURCE_NATIVE_UNIT_REQUIRED' });
  });

  test('the field_service partition short-circuit never executes SQL', async () => {
    const { database, prepared } = mockDatabase(null);
    await expect(requireServiceWorkspaceRecordRead(database as never, {} as never, 'field_service', 'x')).rejects.toMatchObject({ status: 503, code: 'FIELD_RECORD_SOURCE_NATIVE_UNIT_REQUIRED' });
    expect(prepared).toEqual([]);
  });

  test('the adapter carries no direct execution call site and no SQL literal', () => {
    const adapter = read('adapters/record-purchases.ts');
    expect(adapter).not.toContain('database.prepare');
    expect(adapter).not.toMatch(/\.query\(|\.execute\(/);
    expect(adapter).toContain('executeNativeFirst(database,{sql:probes.workspaceRecordProbe,values:[id]})');
    expect(adapter).not.toContain('SELECT ');
  });

  test('the retained cross-owner scope builder stays byte-identical and executes nothing', async () => {
    const { database, prepared } = mockDatabase(null);
    const scope = await serviceSourceReadScope(database as never, {} as never, 'records');
    expect(scope.where).toBe(`(workspace_records.module_id<>'field_service' AND NOT EXISTS(${probes.sourceReadScopeProbe}))`);
    expect(scope.args).toEqual([]);
    expect(prepared).toEqual([]);
  });

  test('the owner JSON contract and its Rust binding stay byte-identical', () => {
    expect(probes.workspaceRecordProbe).toBe(GUARD);
    expect(sha(probes.sourceReadScopeProbe)).toBe('79c64976f6e5d07073d8053d10924015cfc6f81779d936ead86b33ebcef17eea');
    expect(Object.keys(probes)).toEqual(['sourceReadScopeProbe', 'workspaceRecordProbe']);
    expect(read('adapters/record_probe.rs')).toContain('include_str!("record-probe-sources.json")');
  });

  test('retirement: no owner TS execution site, SQL literal or lock statement remains', () => {
    let selects = 0;
    let executionSites = 0;
    let locks = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) {
          const text = readFileSync(path, 'utf8');
          selects += (text.match(/SELECT/g) ?? []).length;
          executionSites += (text.match(/\.(?:prepare|query|execute)\(|\bassertion\(/g) ?? []).length;
          locks += (text.match(/LOCK TABLE|FOR UPDATE|FOR SHARE/gi) ?? []).length;
        }
      }
    };
    walk(srcRoot);
    expect(selects).toBe(0);
    expect(executionSites).toBe(0);
    expect(locks).toBe(0);
  });
});