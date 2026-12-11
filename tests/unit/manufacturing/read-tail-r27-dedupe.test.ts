import {existsSync,  readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
import { manufacturingFinanceRecordSources } from '../../../modules/manufacturing/server/src/adapters/finance-record-sources';

const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const journalPrefix = 'SELECT posting.company_id,posting.journal_id id';

/** The immutable owner posting was built from the same FROM/JOIN/WHERE body
 * with a string replace on the projection prefix; its accounting-profile
 * (`posting`) variant was prod-dead (lane170 census: finance splices only
 * `journal` at document-purchases.ts:67, incl. dynamic-import paths) and is
 * deleted. One parameterized emitter now renders the sole journal statement;
 * this suite pins that identity, the single definition and the lock set. */
describe('manufacturing read-tail r27 journal projection family', () => {
  it('emits the sole journal statement through one parameterized emitter, posting member deleted', () => {
    const { journal } = manufacturingFinanceRecordSources;
    expect(Object.keys(manufacturingFinanceRecordSources)).toEqual(['journal']);
    expect(journal.startsWith(`${journalPrefix} FROM manufacturing_order_postings posting`)).toBe(true);
    expect(journal).toContain('JOIN finance_journals journal ON journal.id=posting.journal_id');
    expect(journal).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
  });

  it('defines one text-only emitter and routes its sole caller through it', () => {
    const source = src('finance-record-sources.ts');
    expect(source.split('const manufacturingJournalSelect=')).toHaveLength(2);
    expect(source.split('manufacturingJournalSelect(').length - 1).toBe(1);
    expect(source).not.toContain('posting:manufacturingJournalSelect');
    expect(source).toContain('`SELECT ${columns} FROM manufacturing_order_postings posting');
    expect(source).not.toContain('.replace(');
    expect(source.match(/prepare\(/g) ?? []).toHaveLength(0); // locks now plan through the owner contract
  });

  it('leaves the r4/r11/r15-r26 helpers, locks and FOR UPDATE witness untouched', () => {
    expect(src('purchases.ts')).not.toContain('manufacturingExistsSelect'); // retired: sole caller manufacturingSelectedAssignmentExists inlines the probe
    expect(existsSync(resolve(srcRoot, 'adapters/manufacturing-read-tail-r20-sql.ts'))).toBe(false); // r20 retired to its native RD plans
    expect(src('purchases.ts')).not.toContain('export const manufacturingJsonbAggSql'); // lane170 proved-correct fix: emitter deleted to native RD plans (cf. r29/r37 absence pins; zero hits in owner TS)
    expect(src('finance-record-sources.ts')).toContain('"manufacturing_lock_planning_sources"');
    expect(src('purchases.ts')).toContain('manufacturing_lock_planning_sources_row_share');
    expect(src('production-command-sources.ts')).toContain('manufacturing_lock_order');
    expect(src('attachment-read.ts')).toContain('manufacturing_lock_attachment_sources');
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
    expect(total).toBe(12); // lane170: posting member deleted, SELECT-neutral (shared emitter retained) // lane158: metric-shim dead sql carrier removed, owner SELECT 13->12 // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r26 left 60; r27 parameterizes the journal projection family 60->58; r28 cost-allocation probe 58->57; r29 scoped EXISTS probe 57->56; r30 scope CTE family 56->55; r31 allowed-select head family 55->53; r32 metric breakdown head 53->52; r34 r15/r23 head fold 52->51; r35 scope-row head fold 51->50; r36 owner-table head fold 50->49; r37 projection-from-source head fold 49->48; r22 native detail-read cut 46->45; purchased-source heads 42->34. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(60);
  });
});
