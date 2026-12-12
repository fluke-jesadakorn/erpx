import { describe, expect, test } from 'vitest';
import { existsSync, readFileSync, readdirSync, type Dirent } from 'node:fs';
import { actualSourceExists } from '../../../modules/procurement/server/src/adapters/read-tail-r39';

const src = (name: string) => readFileSync(
  new URL(`../../../modules/procurement/server/src/adapters/${name}`, import.meta.url), 'utf8',
);

describe('Procurement read-tail r39 parameterized family dedupe', () => {
  test('actualSourceExists renders the two record-source witnesses byte-identically', () => {
    expect(actualSourceExists('procurement_rfqs', 'actual_rfq', '${id}'))
      .toBe('(SELECT 1 FROM procurement_rfqs actual_rfq WHERE actual_rfq.id=${id})');
    expect(actualSourceExists('procurement_bill_matches', 'actual_bill', '${id}'))
      .toBe('(SELECT 1 FROM procurement_bill_matches actual_bill WHERE actual_bill.id=${id})');
  });

  test('both record-source call sites delegate and keep no inline witness', () => {
    const file = src('record-purchases.ts');
    expect(file).toContain('actualSourceExists(');
    expect(file.match(/actualSourceExists\(/g)?.length).toBe(2);
    expect(file).not.toContain('SELECT 1 FROM procurement_rfqs actual_rfq WHERE');
    expect(file).not.toContain('SELECT 1 FROM procurement_bill_matches actual_bill WHERE');
    expect(src('read-tail-r39.ts')).toContain('export const actualSourceExists =');
  });

  test('no write, lock, command_receipts or r17-r38 helper was touched', () => {
    expect(existsSync(new URL('../../../modules/procurement/server/src/adapters/read-tail-sql.ts', import.meta.url))).toBe(false); // lane 168 retired
    expect(existsSync(new URL('../../../modules/procurement/server/src/adapters/read-tail-r19.ts', import.meta.url))).toBe(false); // lane 186 retired tableRead
    for (const [n, e] of [
      ['r23', 'billReceiptBinding'], ['r25', 'foreignBillReceiptWitness'],
      ['r33', 'quotedProjection'],
    ] as const) expect(src(`read-tail-${n}.ts`)).toContain(`export const ${e} =`); // lane 147 retired r24/r26/r27/r28/r29/r32/r34/r38
    expect(src('purchases.ts')).toContain('procurement_lock_source_');
    expect(src('attachment-purchases.ts')).toContain('procurement_lock_attachment_');
  });

  test('worktree SELECT count is strictly lower than the recorded BEFORE=109', () => {
    const root = new URL('../../../modules/procurement/server/src/', import.meta.url);
    const files: URL[] = [];
    const walk = (dir: URL) => {
      for (const entry of readdirSync(dir, { withFileTypes: true }) as Dirent[]) {
        const p = new URL(entry.name + (entry.isDirectory() ? '/' : ''), dir);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) files.push(p);
      }
    };
    walk(root);
    const total = files.reduce((n, p) => n + (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length, 0);
    expect(total).toBeLessThan(109);
  });
});
