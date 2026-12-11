import {existsSync,  readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
import { manufacturingFinanceRecordSources } from '../../../modules/manufacturing/server/src/adapters/finance-record-sources';

const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const journalPrefix = 'SELECT posting.company_id,posting.journal_id id';
const postingPrefix = 'SELECT posting.id posting_id,posting.company_id,posting.journal_id id';

/** The immutable owner posting and its accounting-profile variant were built
 * from the same FROM/JOIN/WHERE body with a string replace on the projection
 * prefix. One parameterized emitter now renders both byte for byte; this suite
 * pins that identity, the single definition and the untouched lock/helper set. */
describe('manufacturing read-tail r27 journal projection family', () => {
  it('emits both former statements byte-identically through one parameterized emitter', () => {
    const { journal, posting } = manufacturingFinanceRecordSources;
    expect(journal.startsWith(`${journalPrefix} FROM manufacturing_order_postings posting`)).toBe(true);
    expect(posting.startsWith(`${postingPrefix} FROM manufacturing_order_postings posting`)).toBe(true);
    expect(posting.slice(postingPrefix.length)).toBe(journal.slice(journalPrefix.length));
    expect(journal).toContain('JOIN finance_journals journal ON journal.id=posting.journal_id');
    for (const sql of [journal, posting]) {
      expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('defines one text-only emitter and routes both callers through it', () => {
    const source = src('finance-record-sources.ts');
    expect(source.split('const manufacturingJournalSelect=')).toHaveLength(2);
    expect(source.split('manufacturingJournalSelect(').length - 1).toBe(2);
    expect(source).toContain('`SELECT ${columns} FROM manufacturing_order_postings posting');
    expect(source).not.toContain('.replace(');
    expect(source.match(/prepare\(/g) ?? []).toHaveLength(0); // locks now plan through the owner contract
  });

  it('leaves the r4/r11/r15-r26 helpers, locks and FOR UPDATE witness untouched', () => {
    expect(src('purchases.ts')).not.toContain('manufacturingExistsSelect'); // retired: sole caller manufacturingSelectedAssignmentExists inlines the probe
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r20-sql.ts'))).toBe(false); // r20 retired to its native RD plans
    expect(src('purchases.ts')).toContain('export const manufacturingJsonbAggSql');
    expect(src('finance-record-sources.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES');
    expect(src('purchases.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
    expect(src('production-command-sources.ts')).toContain('MANUFACTURING_LOCK_ORDER');
    expect(src('attachment-read.ts')).toContain('MANUFACTURING_LOCK_ATTACHMENT_SOURCES');
  });

  it('keeps retirement:ts-statements strictly below the r26 BEFORE=60 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(22); // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r26 left 60; r27 parameterizes the journal projection family 60->58; r28 cost-allocation probe 58->57; r29 scoped EXISTS probe 57->56; r30 scope CTE family 56->55; r31 allowed-select head family 55->53; r32 metric breakdown head 53->52; r34 r15/r23 head fold 52->51; r35 scope-row head fold 51->50; r36 owner-table head fold 50->49; r37 projection-from-source head fold 49->48; r22 native detail-read cut 46->45; purchased-source heads 42->34. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(60);
  });
});
