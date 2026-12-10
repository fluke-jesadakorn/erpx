import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { createServer, type Server } from 'node:http';
import { resolve } from 'node:path';
import { afterEach, describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import { commerceSettlementLineSql, type CommerceSettlementLineScope } from '../../../modules/commerce/server/src/adapters/read-tail-r25-dedupe-sql';

const root = resolve(import.meta.dirname ?? process.cwd(), '../../..');
const adapters = resolve(root, 'modules/commerce/server/src/adapters');
const src = resolve(root, 'modules/commerce/server/src');
const read = (file: string) => readFileSync(resolve(adapters, file), 'utf8');
const norm = (s: string) => s.replace(/\s+/g, ' ');
const sha = (s: string) => createHash('sha256').update(s, 'utf8').digest('hex');

type Site = {
  id: string;
  scope: CommerceSettlementLineScope;
  file: string;
  wire: string;
  sql: string;
  call: string;
  digest: string;
};

/** r25 family: the two settlement line-head fragments in the Sales and Supply
 * withdrawal source witnesses. The exact statement text is owned by the
 * native `SOURCE_FRAGMENTS` channel in `native_commerce_read_sql.rs`; the TS
 * embedders plan it through `nativeCommerceReadPlan(kind, [])` (zero binds)
 * and await the returned text. These literals are the byte-identity oracle
 * the stubbed native route must reproduce. */
const FAMILY: Site[] = [
  {
    id: 'sales-settlement-lines',
    scope: 'sales',
    file: 'sales-package-sources.ts',
    wire: 'commerce_rd_sales_settlement_lines',
    sql: "SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind IN ('quote','sales')",
    call: "commerceSettlementLineSql('sales')",
    digest: '05653e1e64c254350a9d7cc17d3c2e936dbbf5a13abd29320f97b3aabf28fdbf',
  },
  {
    id: 'supply-settlement-lines',
    scope: 'supply',
    file: 'supply-package-sources.ts',
    wire: 'commerce_rd_supply_settlement_lines',
    sql: "SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind='purchase'",
    call: "commerceSettlementLineSql('supply')",
    digest: '0128d860e98f675172bf9ddaefe00c09204320b00f718fc09378a79b13dad7ec',
  },
];

let server: Server | undefined;
afterEach(() => {
  server?.close();
  server = undefined;
  delete process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG;
});

/** Stub the mounted native command-plan route: validates the typed kind and
 * zero binds, then replies with the byte-exact fragment for that kind. */
async function listenFragments(): Promise<void> {
  server = createServer((req, res) => {
    const chunks: Buffer[] = [];
    req.on('data', chunk => chunks.push(Buffer.from(chunk)));
    req.on('end', () => {
      const body = JSON.parse(Buffer.concat(chunks).toString('utf8')) as { kind?: unknown; values?: unknown };
      const site = FAMILY.find(entry => entry.wire === body.kind);
      if (!site || !Array.isArray(body.values) || body.values.length !== 0) {
        res.writeHead(400, { 'content-type': 'application/json' });
        res.end(JSON.stringify({ error: { code: 'COMMERCE_READ_FAILED', message: 'unknown fragment kind' } }));
        return;
      }
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ data: { statements: [{ sql: site.sql, values: [] }] } }));
    });
  });
  await new Promise<void>(resolve => server!.listen(0, '127.0.0.1', resolve));
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('no listener');
  process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = JSON.stringify({
    privateBaseUrl: `http://127.0.0.1:${address.port}`,
    host: 'acme.example.com',
    holdingSlug: 'acme',
    origin: 'https://acme.example.com',
    timeoutMs: 1000,
  });
}

describe('Commerce read-tail r25 settlement line-head native fragment cutover', () => {
  test('both scopes plan byte-identical fragments through the native channel', async () => {
    await listenFragments();
    expect(FAMILY).toHaveLength(2);
    for (const site of FAMILY) {
      const after = await commerceSettlementLineSql(site.scope);
      expect(after, site.id).toBe(site.sql);
      expect(Buffer.from(after, 'utf8'), site.id).toEqual(Buffer.from(site.sql, 'utf8'));
      expect(sha(after), site.id).toBe(site.digest);
      expect((after.match(/SELECT /g) ?? []).length, site.id).toBe(1);
      expect(after, site.id).not.toMatch(/FOR UPDATE|FOR SHARE|LOCK TABLE/);
    }
    expect(sha(FAMILY.map((site) => site.sql).join('\n'))).toBe('cae16cb8b6427cd8e4344925e0bfd8a0f404e7b24d16556524d1302e21478fb5');
    expect(await commerceSettlementLineSql('sales')).not.toBe(await commerceSettlementLineSql('supply'));
  });

  test('both call sites await the native fragment and keep no residual literal', () => {
    const factories: Record<string, string> = {
      'sales-package-sources.ts': 'salesCommerceSettlementSourcesAsync',
      'supply-package-sources.ts': 'supplyCommerceSettlementSourcesAsync',
    };
    for (const site of FAMILY) {
      const text = read(site.file);
      expect(norm(text), `${site.id} async factory`).toContain(namedFactory(factories[site.file]!));
      expect(norm(text), `${site.id} delegation`).toContain(norm(site.call));
      expect(norm(text), `${site.id} import`).toContain(norm("import { commerceSettlementLineSql } from"));
      expect(text, `${site.id} retired literal`).not.toContain(site.sql);
      expect(text.split('commerceSettlementLineSql(').length - 1, site.id).toBe(1);
      expect(text, `${site.id} sync lines field`).not.toMatch(/^\s*lines:/m);
    }
    // Source witnesses keep their own native ports; no bind was hoisted.
    expect(norm(read('sales-package-sources.ts'))).toContain(norm('orders:commerceOrdersReadSql(\'*\', "kind IN (\'quote\',\'sales\')")'));
    expect(norm(read('supply-package-sources.ts'))).toContain(norm('orders:commerceOrdersReadSql(\'*\', "kind=\'purchase\'")'));
  });

  test('no executable head remains in TS; near-miss JOIN variants stay inline', () => {
    let heads = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) heads += (readFileSync(p, 'utf8').match(/SELECT line\.\* FROM commerce_order_lines line JOIN commerce_orders parent ON parent\.id=line\.order_id WHERE /g) ?? []).length;
      }
    };
    walk(src);
    expect(heads).toBe(0);
    const renderer = read('read-tail-r25-dedupe-sql.ts');
    expect(renderer.split('export async function commerceSettlementLineSql').length - 1).toBe(1);
    expect(renderer).toContain('nativeCommerceReadPlan(');
    expect(renderer).toContain('RD_SALES_SETTLEMENT_LINES');
    expect(renderer).toContain('RD_SUPPLY_SETTLEMENT_LINES');
    expect(renderer).not.toContain('SELECT ');
    // Aliased/JOINED siblings are not byte-identical to this head.
    expect(read('sales-package-sources.ts')).toContain('SELECT delivery.*,parent.company_id');
    expect(read('supply-package-sources.ts')).toContain('SELECT receipt.* FROM commerce_fulfillments receipt');
  });

  test('protected r18-r24 renderers, row locks, native registries and accounting locks stay untouched', () => {
    expect(read('read-tail-r21-dedupe-sql.ts')).toContain('`SELECT ${columns} FROM commerce_orders WHERE ${tail}`');
    expect(read('guarded-source-dedupe-sql.ts')).not.toContain('SELECT 1 FROM command_receipts');
    expect(read('guarded-source-dedupe-sql.ts')).toContain('`SELECT 1 FROM commerce_fulfillments WHERE ${tail}`');
    expect(read('attachment-parent-guard-sql.ts')).toContain('`EXISTS(SELECT 1 FROM commerce_fulfillments f WHERE f.${parent}=child.${child} AND f.order_id=o.id)`');
    expect(read('commerce.ts')).toContain("COMMERCE_LOCK_RETURN_UPDATE");
    expect(read('commerce-goods-accounting.ts')).toContain('COMMERCE_LOCK_FULFILLMENT_UPDATE');
    expect(read('commerce-goods-accounting.ts')).toContain('RD_INVOICE_GOODS_CARRYING');
    expect(read('native_commerce_read_sql.rs')).toContain('assert_eq!(STATEMENTS.len(), 237);');
    // The two source witnesses keep their IN SHARE MODE lock statements byte-for-byte.
    expect(read('sales-package-sources.ts')).toContain('COMMERCE_LOCK_SALES_SETTLEMENT_SOURCES');
    expect(read('supply-package-sources.ts')).toContain('COMMERCE_LOCK_SUPPLY_SETTLEMENT_SOURCES');
  });

  test('retirement:ts-statements pins the owner TypeScript SELECT KPI at 142 (before 143)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(src);
    expect(total).toBe(142);
    expect((read('sales-package-sources.ts').match(/SELECT /g) ?? []).length).toBe(11);
    expect((read('supply-package-sources.ts').match(/SELECT /g) ?? []).length).toBe(7);
    expect((read('read-tail-r25-dedupe-sql.ts').match(/SELECT /g) ?? []).length).toBe(0);
  });

  test('native source fragments own the byte-exact r25 literals; TS embedders plan them', () => {
    const plans = read('native_commerce_read_sql.rs');
    const kinds = [
      { kind: 'RD_SALES_SETTLEMENT_LINES', wire: 'commerce_rd_sales_settlement_lines' },
      { kind: 'RD_SUPPLY_SETTLEMENT_LINES', wire: 'commerce_rd_supply_settlement_lines' },
    ];
    for (const { kind, wire } of kinds) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(read('native-commerce-read.ts')).toContain(`export const ${kind} = '${wire}';`);
    }
    for (const site of FAMILY) expect(plans).toContain(`"${site.sql}"`);
    expect(plans).toContain('pub const SOURCE_FRAGMENTS: &[NativeCommerceReadStatement] = &[');
    expect(plans).toContain('pub fn source_fragment(kind: &str)');
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 237);');
    expect(plans).toContain('fn settlement_line_source_fragments_keep_their_exact_literals()');
    expect(norm(read('sales-package-sources.ts'))).toContain(norm("commerceSettlementLineSql('sales')"));
    expect(norm(read('supply-package-sources.ts'))).toContain(norm("commerceSettlementLineSql('supply')"));
  });
});

function namedFactory(name: string): string {
  return `export async function ${name}(`;
}
