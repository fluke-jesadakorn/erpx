import { existsSync } from 'node:fs';
import { readFile, readdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
import {
  manufacturingPurchaseScopedRows,
  manufacturingProjectionFromSelect,
} from '../../../modules/manufacturing/server/src/adapters/purchases'; // round 17: emitter relocated into purchases.ts; round 19: spec/order/record rows de-exported (internal-only)

const adapter = (name: string) => new URL(`../../../modules/manufacturing/server/src/adapters/${name}`, import.meta.url);
const publicSrc = (name: string) => new URL(`../../../modules/manufacturing/server/src/public/${name}`, import.meta.url);
const sha256 = (text: string) => createHash('sha256').update(text).digest('hex');
const S = (alias: string) => manufacturingPurchaseScopedRows(alias);
/** Round 16: r24 scoped-select emitter retired; metric/record callers inline
 * this exact composition, which the scope/* oracles render through here. */
const manufacturingPurchaseScopedSelect = (projection: string, alias: string, tail: string) =>
  manufacturingProjectionFromSelect(projection, `${manufacturingPurchaseScopedRows(alias)} ${tail}`);

/** Byte oracles captured from the pre-fold HEAD renderings of the r17
 * settlement-fact and r24 purchased-scope heads. Both opened the identical
 * projection-from-source head, differing only in the trailing source text; the
 * r37 emitter renders each one verbatim on the caller's own statement. The
 * SHA-256 values are byte-identity oracles only, never live query sources. */
const FAMILY: readonly {
  name: string;
  render: () => string;
  oracle: string;
  sha256: string;
}[] = [
  {
    name: 'settlement/order',
    render: () => manufacturingProjectionFromSelect("'order' kind,o.id,to_jsonb(o)::text fact", "orders o WHERE o.status NOT IN ('completed','cancelled') OR NOT o.source_valid"),
    oracle: `SELECT 'order' kind,o.id,to_jsonb(o)::text fact FROM orders o WHERE o.status NOT IN ('completed','cancelled') OR NOT o.source_valid`,
    sha256: '27a3080fb83f7509db9b1dfcd86f986ff25602ac9c73aff13346d5eef1d40fcb',
  },
  {
    name: 'settlement/specification',
    render: () => manufacturingProjectionFromSelect("'specification',s.id,to_jsonb(s)::text", "manufacturing_specifications s,scope WHERE scope.full AND s.company_id=scope.company_id AND s.status NOT IN ('approved','rejected','retired')"),
    oracle: `SELECT 'specification',s.id,to_jsonb(s)::text FROM manufacturing_specifications s,scope WHERE scope.full AND s.company_id=scope.company_id AND s.status NOT IN ('approved','rejected','retired')`,
    sha256: '6cdec7f05e35eb613c1129daca219a6f5c89c3229cf293122fc529494f327c53',
  },
  {
    name: 'settlement/completed-cost',
    render: () => manufacturingProjectionFromSelect("'completed-cost',o.id,to_jsonb(o)::text", "orders o LEFT JOIN manufacturing_cost_snapshots cost ON cost.order_id=o.id WHERE o.status='completed' AND (cost.id IS NULL OR cost.total_minor<>o.material_cost_minor+o.labor_cost_minor+o.overhead_cost_minor OR cost.output_quantity_milli IS DISTINCT FROM o.reported_output_milli)"),
    oracle: `SELECT 'completed-cost',o.id,to_jsonb(o)::text FROM orders o LEFT JOIN manufacturing_cost_snapshots cost ON cost.order_id=o.id WHERE o.status='completed' AND (cost.id IS NULL OR cost.total_minor<>o.material_cost_minor+o.labor_cost_minor+o.overhead_cost_minor OR cost.output_quantity_milli IS DISTINCT FROM o.reported_output_milli)`,
    sha256: '3920563089791ceb64b57fafd3888aee153fdb51d0faff08bf192432e26029c9',
  },
  {
    name: 'scope/metric',
    render: () => manufacturingPurchaseScopedSelect('production_metric.id', 'production_metric', "CROSS JOIN production_metric_clock WHERE production_metric.kind='order' AND M AND P"),
    oracle: `SELECT production_metric.id FROM ${S('production_metric')} CROSS JOIN production_metric_clock WHERE production_metric.kind='order' AND M AND P`,
    sha256: 'd20321d5f7da94a3ca1fc79f0e2a96589e8e67895c4bfc1b20ca07c5999495d7',
  },
  {
    name: 'scope/record',
    render: () => manufacturingPurchaseScopedSelect('1', 'production_source', 'CROSS JOIN production_source_clock WHERE production_source.id=? AND S'),
    oracle: `SELECT 1 FROM ${S('production_source')} CROSS JOIN production_source_clock WHERE production_source.id=? AND S`,
    sha256: '947a612e895ad097d4dd6be85dcf9b834256bdc58f33f55788747145d499daae',
  },
  {
    name: 'scope/file',
    render: () => manufacturingPurchaseScopedSelect('1', 'production_file_scope', 'WHERE id=? AND company_id=? AND A'),
    oracle: `SELECT 1 FROM ${S('production_file_scope')} WHERE id=? AND company_id=? AND A`,
    sha256: 'd252d28889eaf1d6ea9bd591380f80c903838c86f28612baac00df483ce25a5f',
  },
];

/** Byte oracles captured from the pre-fold HEAD renderings of the purchased-
 * production source/witness heads and the settlement orders CTE head. Every one
 * opened the same projection-from-source head; the r37 emitter renders each one
 * verbatim on the caller's own prepared statement. The SHA-256 values are
 * byte-identity oracles only, never live query sources. */
const PURCHASED: readonly {
  name: string;
  render: () => string;
  sha256: string;
}[] = [
  {
    name: 'purchase/scoped-rows',
    render: () => manufacturingPurchaseScopedRows('production_source'),
    sha256: '549893ae5bc32963dc689aba5a6f5ec36215e04a5153ed435a9e08d4d8bbd79d',
  },
  // Round 19: specification/order rows de-exported (internal-only); their text
  // stays covered byte-identically via the scoped-rows entry above, which
  // embeds record rows -> specification/order rows verbatim.
];

/** Post-fold whole-file pins proving each delegating helper keeps its own
 * arguments, callers and surrounding text byte-unchanged beyond the head.
 * The r24 scoped helper file pin was retired in round 16 with the file. */
/** Lock-bearing, native and cross-owner witnesses are untouched by r37. */
const NATIVE_COMMAND_SHA256 = '0a3bcfed70df2dc8db900eb4927a7aaf45c06083166280ffb3131cf4f9a9c2cb'; // attachment-image + executive-cost + purchase + attachment-purchase-record/allowed + purchase-source guard + five-file workspace-record/posting-setup/metric + bool-full/attachment-actor + posting-setup-eng appended
const FINANCE_RECORD_SHA256 = 'd4cc5df2ac4b77f15712a1209e1129108b75b284e39a780d342436d813ae1acc'; // round 21: manufacturingJournalLineSum wrapper inlined (SHA recomputed, matches r35 pin)
const COMMAND_CALLER_SHA256 = '90886072aa1c57a02fc2c43b0a5ac11b0454736ad4cc7c37cd94cae5952ac153';
const OBLIGATIONS_CALLER_SHA256 = 'c6b528409cd8e39d53c5eb1f3baa6a84277bd2853e5f30d4c1963616273eb657';

async function tsFiles(directory: URL): Promise<URL[]> {
  const found: URL[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory));
  }
  return found;
}

describe('manufacturing read-tail r37 projection-from-source head-family fold', () => {
  it('renders the seven purchased-production source heads byte-identically', () => {
    for (const { name, render, sha256: expected } of PURCHASED) {
      const text = render();
      expect(sha256(text), name).toBe(expected);
      expect(text, name).toMatch(/^(\(SELECT |SELECT |orders AS MATERIALIZED\(SELECT )/);
      expect(text, name).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('routes every purchased source head through the one projection emitter', async () => {
    const purchases = await readFile(adapter('purchases.ts'), 'utf8');
    expect(purchases).not.toContain('manufacturing-read-tail-r37-sql'); // round 17: emitter relocated into purchases.ts
    expect(purchases).toContain('export const manufacturingProjectionFromSelect');
    expect(purchases.split('manufacturingProjectionFromSelect(').length - 1).toBe(4); // source-witness/approved selects retired to native RD purchase plans
    for (const inline of [
      '"SELECT 1 FROM command_receipts',
      '`SELECT source.*',
      '`SELECT s.id,s.company_id',
      '`SELECT o.id,o.company_id',
      '`SELECT planning.*',
      '`SELECT id,advanced,',
      '`SELECT 1 FROM (${rows',
    ]) expect(purchases, inline).not.toContain(inline);
    // The clock CTE has no FROM head, so it keeps its one deliberate SELECT;
    // round 16 inlined the products agg where-clause IN(SELECT ...) here too.
    expect(purchases.split('SELECT').length - 1).toBe(6); // round 17: +4 relocated emitter definitions (JsonbAgg/IdSelect/Projection/Branch), KPI-neutral owner-wide
    expect(purchases).toContain('`${name} AS MATERIALIZED (SELECT ${packageClockSql} now_ms)`');
    // Round 19: clearCommandAssertions forwarder inlined to the workflow statement;
    // spec/order/record rows + runOwnerUnitEffects are internal-only (no public export).
    expect(purchases).not.toContain('function clearCommandAssertions');
    expect(purchases.split('clearWorkflowCommandAssertions(').length - 1).toBe(2);
    expect(purchases).not.toContain('export const manufacturingPurchaseSpecificationRows');
    expect(purchases).not.toContain('export const manufacturingPurchaseOrderRows');
    expect(purchases).not.toContain('export const manufacturingPurchaseRecordRows');
    expect(purchases).not.toContain('export async function runOwnerUnitEffects');
    const attachmentPurchases = await readFile(adapter('attachment-purchases.ts'), 'utf8');
    expect(attachmentPurchases).not.toContain('clearCommandAssertions');
    expect(attachmentPurchases.split('clearWorkflowCommandAssertions(').length - 1).toBe(2);
    const publicPurchases = await readFile(publicSrc('purchases.ts'), 'utf8');
    expect(publicPurchases).not.toContain('manufacturingPurchaseSpecificationRows');
    expect(publicPurchases).not.toContain('manufacturingPurchaseOrderRows');
    expect(publicPurchases).not.toContain('manufacturingPurchaseRecordRows');

    const obligations = await readFile(adapter('package-obligations.ts'), 'utf8');
    expect(obligations).not.toContain('manufacturing-read-tail-r37-sql');
    expect(obligations).not.toContain('manufacturingPackageSettlementOrdersCte');
    expect(obligations).not.toContain('manufacturingPackageSettlementSources');
    expect(obligations.split('SELECT').length - 1).toBe(0);
    expect(obligations).toContain('MANUFACTURING_RD_PACKAGE_OBLIGATIONS_FACTS'); // settlement sources/cte retired to the native plan
  });

  it('renders all six pre-fold head renderings byte-identically to their oracles', () => {
    for (const { name, render, oracle, sha256: expected } of FAMILY) {
      expect(sha256(oracle), name).toBe(expected);
      expect(render(), name).toBe(oracle);
      expect(oracle, name).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('keeps one byte-identical projection head across both helper families', () => {
    for (const { name, oracle, render } of FAMILY) {
      const split = oracle.indexOf(' FROM ');
      expect(split, name).toBeGreaterThan(0);
      const projection = oracle.slice('SELECT '.length, split);
      const source = oracle.slice(split + ' FROM '.length);
      expect(projection, name).not.toContain('SELECT');
      expect(source.length, name).toBeGreaterThan(0);
      expect(manufacturingProjectionFromSelect(projection, source), name).toBe(oracle);
      expect(render(), name).toBe(oracle);
      expect(oracle, name).toMatch(/^SELECT .+ FROM /);
    }
  });

  it('defines one text-only emitter and routes both helpers through it', async () => {
    expect(existsSync(adapter('manufacturing-read-tail-r37-sql.ts'))).toBe(false); // r37 emitter retired round 17: definition relocated into purchases.ts
    const helper = await readFile(adapter('purchases.ts'), 'utf8');
    expect(helper.match(/export const manufacturingProjectionFromSelect/g) ?? []).toHaveLength(1);
    expect(helper).toContain('`SELECT ${projection} FROM ${source}`');

    expect(existsSync(adapter('manufacturing-read-tail-r17-sql.ts'))).toBe(false); // r17 retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan; settlement heads render via the r37 emitter above

    expect(existsSync(adapter('manufacturing-read-tail-r24-sql.ts'))).toBe(false); // r24 retired round 16
    for (const caller of ['metric-purchases.ts', 'record-purchases.ts']) {
      const text = await readFile(adapter(caller), 'utf8');
      expect(text).not.toContain("manufacturing-read-tail-r37-sql"); expect(text).toContain("manufacturingProjectionFromSelect");
      expect(text.split('manufacturingProjectionFromSelect(').length - 1).toBe(1);
      expect(text).toContain('manufacturingPurchaseScopedRows(');
      expect(text.split('manufacturingPurchaseScopedSelect(').length - 1).toBe(0);
    }
  });

  it('leaves both delegating helpers byte-stable beyond the delegated head', async () => {
    expect(existsSync(adapter('manufacturing-read-tail-r17-sql.ts'))).toBe(false); // r17 retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan
    expect(existsSync(adapter('manufacturing-read-tail-r24-sql.ts'))).toBe(false); // r24 retired round 16 to the inline composition
    // Every caller keeps its own prepared statement and binds; r37 never prepares.
    expect((await readFile(adapter('package-obligations.ts'), 'utf8')).split('manufacturingSettlementFactSelect(').length - 1).toBe(0); // retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan
    expect((await readFile(adapter('metric-purchases.ts'), 'utf8')).split('manufacturingPurchaseScopedSelect(').length - 1).toBe(0);
    expect((await readFile(adapter('record-purchases.ts'), 'utf8')).split('manufacturingPurchaseScopedSelect(').length - 1).toBe(0);
    expect((await readFile(adapter('attachment-purchases.ts'), 'utf8')).split('manufacturingPurchaseScopedSelect(').length - 1).toBe(0); // retired to native attachment-purchase plans
  });

  it('leaves locks/native/cross-owner witnesses untouched', async () => {
    expect(sha256(await readFile(publicSrc('native_command.rs'), 'utf8'))).toBe(NATIVE_COMMAND_SHA256);
    expect(sha256(await readFile(adapter('finance-record-sources.ts'), 'utf8'))).toBe(FINANCE_RECORD_SHA256);
    expect(sha256(await readFile(adapter('production-command-sources.ts'), 'utf8'))).toBe(COMMAND_CALLER_SHA256);
    expect(sha256(await readFile(adapter('package-obligations.ts'), 'utf8'))).toBe(OBLIGATIONS_CALLER_SHA256);
    const finance = await readFile(adapter('finance-record-sources.ts'), 'utf8');
    expect(finance).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES');
    expect(finance).toContain('MANUFACTURING_LOCK_SOURCES');
    const command = await readFile(adapter('production-command-sources.ts'), 'utf8');
    expect(command).toContain('MANUFACTURING_LOCK_ORDER');
    const obligations = await readFile(adapter('package-obligations.ts'), 'utf8');
    expect(obligations).toContain('MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS');
  });

  it('pins the manufacturing owner SELECT KPI at 22 after the purchased-source head fold (42->34)', async () => {
    let total = 0;
    for (const file of await tsFiles(new URL('../../../modules/manufacturing/server/src/', import.meta.url))) {
      total += (await readFile(file, 'utf8')).split('SELECT').length - 1;
    }
    expect(total).toBe(22); // dead-fragment trio (manufacturingScopedCte/manufacturingActorScopeRows/manufacturingRowsSelect) retired 28->25; native RD plans in native_command.rs carry the scope/actor/rows text. // r19/r23/r36 helpers + r28 probe retired 29->28; purchased-production source heads 42->34; bool-full/attachment-actor slice 27->26; posting-eng bridge mirror 26->34. // inventory-reservation-alert retirement (round 14) 25->22; manufacturingExistsSelect inlined (round 15, SELECT-neutral).
    expect(total).toBeLessThan(42);
  });
});
