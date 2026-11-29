import { readFile, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { describe, it, expect } from 'vitest';

const srcRoot = resolve(__dirname, '../../../modules/operations/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFile(new URL(`../../../modules/operations/server/src/adapters/${name}`, import.meta.url), 'utf8');

/** The command-receipt version guard was the last owner-local fixed-SQL family
 *  whose only production caller had already moved to the native command-plan
 *  registry. Its TS literal is retired here; the native plan keeps the exact
 *  predicate bytes. */
const retiredArms = [
  "receipt.record_id=t.id AND receipt.operation IN ('task.complete','task.approve','task.cancel')",
  "receipt.operation='routine.schedule.end' AND receipt.record_id=s.id",
  "receipt.result_json::jsonb->>'state'",
  "(receipt.result_json::jsonb->>'version')::bigint<=",
] as const;

describe('operations read-tail r10 receipt-guard retirement', () => {
  it('removes the dead owner-local helper with no TypeScript fallback', async () => {
    const files = await readdir(adapters);
    expect(files).not.toContain('operations-receipt-version-exists.ts');
    const sources = await Promise.all(files.filter(f => f.endsWith('.ts')).map(f => read(f)));
    for (const source of sources) {
      expect(source).not.toContain('operationsReceiptVersionExists');
      expect(source).not.toContain('command_receipts receipt WHERE');
    }
  });

  it('keeps every retired guard arm byte-identical in the native registry', async () => {
    const registry = await read('native_operations_read_sql.rs');
    for (const arm of retiredArms) expect(registry).toContain(arm);
    expect(registry).toContain('pub const RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS: &str');
    expect(registry).toContain('READ_WORK_OPERATIONS_PACKAGE_OBLIGATIONS,');
    const caller = await read('work-package-obligations.ts');
    expect(caller).toContain('OPERATIONS_RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS');
    expect(caller).not.toContain('operationsReceiptVersionExists');
  });

  it('retirement:ts-statements lowers the operations SELECT KPI from 43 to 42', async () => {
    let total = 0;
    const walk = async (dir: string) => {
      for (const entry of await readdir(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) await walk(p);
        else if (entry.name.endsWith('.ts')) total += ((await readFile(p, 'utf8')).match(/SELECT /g) ?? []).length;
      }
    };
    await walk(srcRoot);
    expect(total).toBe(41);
    expect(total).toBeLessThan(43);
  });
});
