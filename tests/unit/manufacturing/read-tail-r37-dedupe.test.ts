import { readFile, readdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
import { manufacturingSettlementFactSelect } from '../../../modules/manufacturing/server/src/adapters/manufacturing-read-tail-r17-sql';
import {
  manufacturingApprovedSpecificationSelect,
  manufacturingPurchaseOrderRows,
  manufacturingPurchaseScopedRows,
  manufacturingPurchaseSourceSelect,
  manufacturingPurchaseSpecificationRows,
} from '../../../modules/manufacturing/server/src/adapters/purchases';
import { manufacturingPackageSettlementOrdersCte } from '../../../modules/manufacturing/server/src/adapters/package-obligations';
import { manufacturingPurchaseScopedSelect } from '../../../modules/manufacturing/server/src/adapters/manufacturing-read-tail-r24-sql';
import { manufacturingProjectionFromSelect } from '../../../modules/manufacturing/server/src/adapters/manufacturing-read-tail-r37-sql';

const adapter = (name: string) => new URL(`../../../modules/manufacturing/server/src/adapters/${name}`, import.meta.url);
const publicSrc = (name: string) => new URL(`../../../modules/manufacturing/server/src/public/${name}`, import.meta.url);
const sha256 = (text: string) => createHash('sha256').update(text).digest('hex');
const S = (alias: string) => manufacturingPurchaseScopedRows(alias);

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
    render: () => manufacturingSettlementFactSelect("'order' kind,o.id,to_jsonb(o)::text fact", "orders o WHERE o.status NOT IN ('completed','cancelled') OR NOT o.source_valid"),
    oracle: `SELECT 'order' kind,o.id,to_jsonb(o)::text fact FROM orders o WHERE o.status NOT IN ('completed','cancelled') OR NOT o.source_valid`,
    sha256: '27a3080fb83f7509db9b1dfcd86f986ff25602ac9c73aff13346d5eef1d40fcb',
  },
  {
    name: 'settlement/specification',
    render: () => manufacturingSettlementFactSelect("'specification',s.id,to_jsonb(s)::text", "manufacturing_specifications s,scope WHERE scope.full AND s.company_id=scope.company_id AND s.status NOT IN ('approved','rejected','retired')"),
    oracle: `SELECT 'specification',s.id,to_jsonb(s)::text FROM manufacturing_specifications s,scope WHERE scope.full AND s.company_id=scope.company_id AND s.status NOT IN ('approved','rejected','retired')`,
    sha256: '6cdec7f05e35eb613c1129daca219a6f5c89c3229cf293122fc529494f327c53',
  },
  {
    name: 'settlement/completed-cost',
    render: () => manufacturingSettlementFactSelect("'completed-cost',o.id,to_jsonb(o)::text", "orders o LEFT JOIN manufacturing_cost_snapshots cost ON cost.order_id=o.id WHERE o.status='completed' AND (cost.id IS NULL OR cost.total_minor<>o.material_cost_minor+o.labor_cost_minor+o.overhead_cost_minor OR cost.output_quantity_milli IS DISTINCT FROM o.reported_output_milli)"),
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
  {
    name: 'purchase/specification-rows',
    render: () => manufacturingPurchaseSpecificationRows,
    sha256: 'f98ad9547bb5569a2067995199448ba1b87ecdf9b08b85f2fb55961402da1f4a',
  },
  {
    name: 'purchase/order-rows',
    render: () => manufacturingPurchaseOrderRows,
    sha256: 'c37261115d5dd6a1ed16892a6bdded753faabfa8f49926653285ca07b33f379f',
  },
  {
    name: 'purchase/source-witness',
    render: () => manufacturingPurchaseSourceSelect('specification'),
    sha256: 'd084e62252c4036bcbbd6c77ea5305e33e8aa9eea6330d630f70049d40085d61',
  },
  {
    name: 'purchase/source-scoped-witness',
    render: () => manufacturingPurchaseSourceSelect('scenario'),
    sha256: '324df316a2d7d4571294ad606c5eba36e7a22ca6d7f44c69e755ad0dd06a20ee',
  },
  {
    name: 'purchase/approved-specification',
    render: () => manufacturingApprovedSpecificationSelect('scenario'),
    sha256: '73dd291a09aedf2f985384f6388fc162b4f30ced71f569670234611ac1f6a07d',
  },
  {
    name: 'purchase/settlement-orders-cte',
    render: () => manufacturingPackageSettlementOrdersCte(),
    sha256: '4eb8b164cab7aacd34d4a6b1c0f49c85832b1d646b94285cd9e3ade6aac97895',
  },
];

/** Post-fold whole-file pins proving each delegating helper keeps its own
 * arguments, callers and surrounding text byte-unchanged beyond the head. */
const SETTLEMENT_HELPER_SHA256 = '6148599099b4f976ed67ce0b00159ace964e446d550ad4bc2d4ee3c2a8b7a846';
const SCOPED_HELPER_SHA256 = 'adff1bbe57ae0038ac67e0fef8cd0bfcf3d43fd00f256828c0e01e57318b2baa';
/** Lock-bearing, native and cross-owner witnesses are untouched by r37. */
const NATIVE_COMMAND_SHA256 = '0a3bcfed70df2dc8db900eb4927a7aaf45c06083166280ffb3131cf4f9a9c2cb'; // attachment-image + executive-cost + purchase + attachment-purchase-record/allowed + purchase-source guard + five-file workspace-record/posting-setup/metric + bool-full/attachment-actor + posting-setup-eng appended
const FINANCE_RECORD_SHA256 = '8af7875e4c3da11f3b2d19d3053dffb7302c0bb1ba32d37d7840efb58edc1dbd';
const COMMAND_CALLER_SHA256 = 'd6c1fc09ddf81231443821d61359853eeda7892819caec083d2a2407e5060394';
const OBLIGATIONS_CALLER_SHA256 = '9f4dcbc95b19e1e73664025b0ab953e236a47f7177c13e9bc206847054f74e5c';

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
    expect(purchases).toContain('from "./manufacturing-read-tail-r37-sql"');
    expect(purchases.split('manufacturingProjectionFromSelect(').length - 1).toBe(6);
    for (const inline of [
      '"SELECT 1 FROM command_receipts',
      '`SELECT source.*',
      '`SELECT s.id,s.company_id',
      '`SELECT o.id,o.company_id',
      '`SELECT planning.*',
      '`SELECT id,advanced,',
      '`SELECT 1 FROM (${rows',
    ]) expect(purchases, inline).not.toContain(inline);
    // The clock CTE has no FROM head, so it keeps its one deliberate SELECT.
    expect(purchases.split('SELECT').length - 1).toBe(1);
    expect(purchases).toContain('`${name} AS MATERIALIZED (SELECT ${packageClockSql} now_ms)`');

    const obligations = await readFile(adapter('package-obligations.ts'), 'utf8');
    expect(obligations).toContain('from "./manufacturing-read-tail-r37-sql"');
    expect(obligations.split('manufacturingProjectionFromSelect(').length - 1).toBe(1);
    expect(obligations).not.toContain('SELECT o.* FROM (');
    expect(obligations.split('SELECT').length - 1).toBe(0);
    expect(obligations).toContain('export const manufacturingPackageSettlementOrdersCte');
    expect(obligations.split('manufacturingPackageSettlementOrdersCte()').length - 1).toBe(0); // retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan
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
    const helper = await readFile(adapter('manufacturing-read-tail-r37-sql.ts'), 'utf8');
    expect(helper.match(/export const manufacturingProjectionFromSelect/g) ?? []).toHaveLength(1);
    expect(helper.split('SELECT').length - 1).toBe(1);
    expect(helper).toContain('`SELECT ${projection} FROM ${source}`');
    expect(helper).not.toMatch(/prepare\(|\.run\(|\.all\(|\.first\(/);
    expect(helper).not.toMatch(/LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory/i);

    const settlement = await readFile(adapter('manufacturing-read-tail-r17-sql.ts'), 'utf8');
    expect(settlement).toContain("from \"./manufacturing-read-tail-r37-sql\"");
    expect(settlement.split('manufacturingProjectionFromSelect(').length - 1).toBe(1);
    expect(settlement).toContain('manufacturingProjectionFromSelect(projection, source)');
    expect(settlement).not.toContain('`SELECT ${projection} FROM ${source}`');

    const scoped = await readFile(adapter('manufacturing-read-tail-r24-sql.ts'), 'utf8');
    expect(scoped).toContain("from \"./manufacturing-read-tail-r37-sql\"");
    expect(scoped.split('manufacturingProjectionFromSelect(').length - 1).toBe(1);
    expect(scoped).toContain('manufacturingProjectionFromSelect(projection, `${manufacturingPurchaseScopedRows(alias)} ${tail}`)');
    expect(scoped).not.toContain('`SELECT ${projection} FROM ${manufacturingPurchaseScopedRows(alias)} ${tail}`');
  });

  it('leaves both delegating helpers byte-stable beyond the delegated head', async () => {
    expect(sha256(await readFile(adapter('manufacturing-read-tail-r17-sql.ts'), 'utf8'))).toBe(SETTLEMENT_HELPER_SHA256);
    expect(sha256(await readFile(adapter('manufacturing-read-tail-r24-sql.ts'), 'utf8'))).toBe(SCOPED_HELPER_SHA256);
    // Every caller keeps its own prepared statement and binds; r37 never prepares.
    expect((await readFile(adapter('package-obligations.ts'), 'utf8')).split('manufacturingSettlementFactSelect(').length - 1).toBe(0); // retired to the native RD_PACKAGE_OBLIGATIONS_FACTS plan
    expect((await readFile(adapter('metric-purchases.ts'), 'utf8')).split('manufacturingPurchaseScopedSelect(').length - 1).toBe(1);
    expect((await readFile(adapter('record-purchases.ts'), 'utf8')).split('manufacturingPurchaseScopedSelect(').length - 1).toBe(1);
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

  it('pins the manufacturing owner SELECT KPI at 34 after the purchased-source head fold (42->34)', async () => {
    let total = 0;
    for (const file of await tsFiles(new URL('../../../modules/manufacturing/server/src/', import.meta.url))) {
      total += (await readFile(file, 'utf8')).split('SELECT').length - 1;
    }
    expect(total).toBe(34); // purchased-production source heads 42->34; bool-full/attachment-actor slice 27->26; posting-eng bridge mirror 26->34.
    expect(total).toBeLessThan(42);
  });
});
