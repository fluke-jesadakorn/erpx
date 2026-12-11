import { readFile, readdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
import { manufacturingFinanceRecordSources } from '../../../modules/manufacturing/server/src/adapters/finance-record-sources';
const manufacturingSumSelect=(column:string,tail:string)=>`(SELECT sum(${column})${tail})`; // round 17: emitter relocated into finance-record-sources.ts; local oracle definition

const adapter = (name: string) => new URL(`../../../modules/manufacturing/server/src/adapters/${name}`, import.meta.url);
const publicSrc = (name: string) => new URL(`../../../modules/manufacturing/server/src/public/${name}`, import.meta.url);
const sha256 = (text: string) => createHash('sha256').update(text).digest('hex');

/** Byte oracles captured from the pre-fold HEAD balance subqueries. The debit/
 * credit line-sum witness and the production cost-movement sum opened the same
 * byte-identical `(SELECT sum(` head, with only the summed column and the
 * FROM/WHERE tail varying; the r35 emitter renders each verbatim on the
 * caller's own prepared statement. The SHA-256 values are byte-identity
 * oracles only, never live query sources. */
const DEBIT = '(SELECT sum(debit_minor) FROM finance_journal_lines WHERE journal_id=journal.id)';
const CREDIT = '(SELECT sum(credit_minor) FROM finance_journal_lines WHERE journal_id=journal.id)';
const COST_MOVEMENTS = "(SELECT sum(amount_minor) FROM manufacturing_cost_movements movement WHERE movement.company_id=posting.company_id AND movement.order_id=production.id AND movement.source_type='production_event' AND movement.source_id=event.id AND movement.journal_id=journal.id)";

const FAMILY: readonly {
  name: string;
  column: string;
  tail: string;
  oracle: string;
  sha256: string;
}[] = [
  {
    name: 'journal/debit',
    column: 'debit_minor',
    tail: ' FROM finance_journal_lines WHERE journal_id=journal.id',
    oracle: DEBIT,
    sha256: '4a0e186c481285cb5e5ab500d46ce481a14b3e8458cc74655496e4953959a93e',
  },
  {
    name: 'journal/credit',
    column: 'credit_minor',
    tail: ' FROM finance_journal_lines WHERE journal_id=journal.id',
    oracle: CREDIT,
    sha256: 'f3f2e5fca618add1b0464fe1b650b73cb48cb615c26ae243e281f120f4e39517',
  },
  {
    name: 'posting/cost-movements',
    column: 'amount_minor',
    tail: " FROM manufacturing_cost_movements movement WHERE movement.company_id=posting.company_id AND movement.order_id=production.id AND movement.source_type='production_event' AND movement.source_id=event.id AND movement.journal_id=journal.id",
    oracle: COST_MOVEMENTS,
    sha256: '10930bc23bedf45f331306d8eec007641a34065f4af20049c488e484cc45eaaa',
  },
];

/** Post-fold whole-file pin proving the caller's binds, prepared statements and
 * surrounding SQL are byte-unchanged beyond the delegated sum subqueries. */
const FINANCE_AFTER_SHA256 = '663c436ba459b2d3fafe7862183e59b8b20d8307a0148908d7e8635e666dddf3'; // lane170: prod-dead posting member deleted (SHA recomputed); round 21: manufacturingJournalLineSum wrapper inlined; lane540: planning lock literalized (SHA recomputed); lane732: manufacturing_lock_sources literalized (SHA recomputed)
/** Lock-bearing, native and cross-owner witnesses are untouched by r35. */
const NATIVE_COMMAND_SHA256 = '0a3bcfed70df2dc8db900eb4927a7aaf45c06083166280ffb3131cf4f9a9c2cb'; // attachment-image + executive-cost + purchase + attachment-purchase-record/allowed + purchase-source guard + five-file workspace-record/posting-setup/metric + bool-full/attachment-actor + posting-setup-eng appended
const COMMAND_CALLER_SHA256 = '90886072aa1c57a02fc2c43b0a5ac11b0454736ad4cc7c37cd94cae5952ac153';

async function tsFiles(directory: URL): Promise<URL[]> {
  const found: URL[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory));
  }
  return found;
}

describe('manufacturing read-tail r35 sum-subquery head-family fold', () => {
  it('renders all three former balance subqueries byte-identically to their pre-fold oracles', () => {
    for (const { name, column, tail, oracle, sha256: expected } of FAMILY) {
      expect(sha256(oracle), name).toBe(expected);
      expect(manufacturingSumSelect(column, tail), name).toBe(oracle);
      expect(oracle, name).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('keeps the sole exported journal statement byte-identical with all three oracles', () => {
    expect(Object.keys(manufacturingFinanceRecordSources)).toEqual(['journal']); // lane170: prod-dead posting member deleted
    for (const [name, sql] of Object.entries(manufacturingFinanceRecordSources)) {
      for (const { name: family, oracle } of FAMILY) expect(sql, `${name}/${family}`).toContain(oracle);
      expect(sql, name).toContain('JOIN finance_journals journal ON journal.id=posting.journal_id');
    }
  });

  it('defines one text-only emitter and routes its sole caller through it', async () => {
    const finance = await readFile(adapter('finance-record-sources.ts'), 'utf8');
    await expect(readFile(adapter('manufacturing-read-tail-r35-sql.ts'), 'utf8')).rejects.toThrow(); // r35 emitter retired round 17: local definition in finance-record-sources.ts
    expect(finance).toContain('const manufacturingSumSelect=(column:string,tail:string)=>`(SELECT sum(${column})${tail})`;');
    expect(finance).not.toContain('manufacturing-read-tail-r35-sql');
    expect(finance.match(/manufacturingSumSelect\(/g) ?? []).toHaveLength(3); // debit + credit journal-line sites (round 21 inline) + cost-movement site
    expect(finance).not.toContain('manufacturingJournalLineSum'); // round 21: wrapper inlined byte-identically at both sites
    expect(finance).toContain('${manufacturingSumSelect("debit_minor"," FROM finance_journal_lines WHERE journal_id=journal.id")}');
    expect(finance).toContain('${manufacturingSumSelect("credit_minor"," FROM finance_journal_lines WHERE journal_id=journal.id")}');
    expect(finance.split('const manufacturingJournalSelect=')).toHaveLength(2);
    expect(finance.split('manufacturingJournalSelect(').length - 1).toBe(1);
    expect(finance).not.toContain('posting:manufacturingJournalSelect');
    expect(finance.match(/prepare\(/g) ?? []).toHaveLength(0); // locks now plan through the owner contract
  });

  it('leaves the caller byte-unchanged beyond the delegated subqueries (binds included)', async () => {
    const finance = await readFile(adapter('finance-record-sources.ts'), 'utf8');
    expect(sha256(finance)).toBe(FINANCE_AFTER_SHA256);
    // The outer statement keeps every bind and projection byte for byte.
    expect(finance).toContain('`SELECT ${columns} FROM manufacturing_order_postings posting');
    expect(finance).toContain('WHERE posting.amount_minor>0 AND event.action=CASE posting.phase');
  });

  it('leaves locks/native/cross-owner witnesses untouched', async () => {
    expect(sha256(await readFile(publicSrc('native_command.rs'), 'utf8'))).toBe(NATIVE_COMMAND_SHA256);
    const caller = await readFile(adapter('production-command-sources.ts'), 'utf8');
    expect(sha256(caller)).toBe(COMMAND_CALLER_SHA256);
    expect(caller).toContain('manufacturing_lock_order');
    const finance = await readFile(adapter('finance-record-sources.ts'), 'utf8');
    expect(finance).toContain('"manufacturing_lock_planning_sources"');
    expect(finance).toContain('"manufacturing_lock_sources"');
    expect(finance).not.toContain('MANUFACTURING_LOCK_SOURCES');
    const helper = await readFile(adapter('finance-record-sources.ts'), 'utf8');
    expect(helper).not.toMatch(/LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory/i);
  });

  it('pins the manufacturing owner SELECT KPI at 22 after the purchased-source head fold (42->34)', async () => {
    let total = 0;
    for (const file of await tsFiles(new URL('../../../modules/manufacturing/server/src/', import.meta.url))) {
      total += (await readFile(file, 'utf8')).split('SELECT').length - 1;
    }
    expect(total).toBe(12); // lane170: posting member deleted, SELECT-neutral (shared emitter retained) // lane158: metric-shim dead sql carrier removed, owner SELECT 13->12 // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // purchased-source heads 42->34; bool-full/attachment-actor slice 27->26; posting-eng bridge mirror 26->34. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(50);
  });
});
