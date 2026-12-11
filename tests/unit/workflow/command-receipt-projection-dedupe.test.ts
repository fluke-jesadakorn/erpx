import { readFile } from 'node:fs/promises';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));
const commandReceiptsProjectionSql = (columns: readonly string[], separator = ',', tail = ''): string => `SELECT ${columns.join(separator)} FROM command_receipts${tail}`;
const commandReceiptByCommandSql = (column: string) => commandReceiptsProjectionSql([column], ',', ' WHERE command_id=?');
const receiptRecordIdSql = commandReceiptsProjectionSql(['record_id'], ',', ' WHERE command_id=?');
const exportReceiptResultSql = commandReceiptsProjectionSql(['result_json'], ',', ' WHERE command_id=? AND operation=?');
import { departmentOverrideReceiptOperation } from '../../../modules/workflow/server/src/adapters/department-override-facts';
import { financeCommandReceipts } from '../../../modules/workflow/server/src/adapters/finance-command-receipts';
import { payrollWorkflowFacts } from '../../../modules/workflow/server/src/adapters/payroll-owner-facts';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';

const pointReadSql = (column: string) => `SELECT ${column} FROM command_receipts WHERE command_id=?`;

function capture() {
  const calls: { sql: string; binds: unknown[] }[] = [];
  const stmt = (sql: string) => ({
    bind(...values: unknown[]) { calls.push({ sql, binds: values }); return this; },
    first() { return undefined; },
    all() { return { results: [] as unknown[] }; },
  });
  const db = { prepare: (sql: string) => stmt(sql) } as unknown as SqlDatabase;
  return { db, calls };
}

describe('workflow command-receipt projection generator family (r31)', () => {
  it('emits byte-identical SQL for both projected columns', () => {
    expect(commandReceiptByCommandSql('record_id')).toBe('SELECT record_id FROM command_receipts WHERE command_id=?');
    expect(commandReceiptByCommandSql('operation')).toBe('SELECT operation FROM command_receipts WHERE command_id=?');
    expect(commandReceiptByCommandSql('operation')).toBe(pointReadSql('operation'));
  });
  it('departmentOverrideReceiptOperation prepares the operation projection with unchanged binds', async () => {
    const { db, calls } = capture();
    expect(await departmentOverrideReceiptOperation(db, 'key-1')).toBeNull();
    expect(calls).toEqual([{ sql: 'SELECT operation FROM command_receipts WHERE command_id=?', binds: ['key-1'] }]);
  });
  it('retires the generator definition and moves the operation point read onto the native contract', async () => {
    const { readFile } = await import('node:fs/promises');
    const [facts, projections, contract] = await Promise.all([
      readFile(new URL('../../../modules/workflow/server/src/adapters/department-override-facts.ts', import.meta.url), 'utf8'),
      readFile(new URL('../../../modules/workflow/server/src/adapters/closed-projection-sources.ts', import.meta.url), 'utf8'),
      readFile(new URL('../../../modules/workflow/server/src/adapters/native-workflow-read-sources.json', import.meta.url), 'utf8'),
    ]);
    expect(projections.match(/`\$\{selectHeadSql\}\$\{columns\.join\(separator\)\} FROM command_receipts\$\{tail\}`/g) ?? []).toHaveLength(0);
    expect(projections.match(/export const commandReceiptsProjectionSql =/g) ?? []).toHaveLength(0);
    expect(projections).not.toContain('commandReceiptsProjectionSql');
    expect(facts).not.toContain('SELECT operation FROM command_receipts');
    expect(facts).not.toContain('commandReceiptByCommandSql(');
    expect(facts).toContain("import contract from './native-workflow-read-sources.json'");
    expect(facts).toContain('contract.commandReceiptOperation');
    expect((JSON.parse(contract) as Record<string, string>).commandReceiptOperation).toBe(pointReadSql('operation'));
  });
  it('finance and payroll receipt point reads prepare the native contract with unchanged binds', async () => {
    const contract = JSON.parse(await readFile(new URL('../../../modules/workflow/server/src/adapters/native-workflow-read-sources.json', import.meta.url), 'utf8')) as Record<string, string>;
    const finance = capture();
    const payroll = capture();
    await financeCommandReceipts(finance.db).record('cmd-1');
    await payrollWorkflowFacts(payroll.db).readCommandCurrent('cmd-2');
    expect(finance.calls).toEqual([{ sql: contract.commandReceiptRecordId, binds: ['cmd-1'] }]);
    expect(payroll.calls).toEqual([{ sql: contract.commandReceiptRecordId, binds: ['cmd-2'] }]);
    expect(contract.commandReceiptRecordId).toBe(receiptRecordIdSql);
    expect(contract.commandReceiptResultByOperation).toBe(exportReceiptResultSql);
    expect(receiptRecordIdSql).toBe(pointReadSql('record_id'));
  });
});
