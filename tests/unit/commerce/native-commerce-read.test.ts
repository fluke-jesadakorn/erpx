import { createHash } from 'node:crypto';
import { createServer, type Server } from 'node:http';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import {
  nativeCommerceGuard,
  nativeCommerceReadAll,
  nativeCommerceReadFirst,
  NativeCommerceReadError,
} from '../../../modules/commerce/server/src/adapters/native-commerce-read';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { readFile } from 'node:fs/promises';
import { existsSync, readFileSync } from 'node:fs';
import {
  COMMERCE_ACTIVE_WAREHOUSES_SQL,
  COMMERCE_BILLING_TEST_SOURCE_KEY_SQL,
  COMMERCE_MASTER_SOURCE_SQL,
  COMMERCE_PRODUCT_ACTIVE_SQL,
  COMMERCE_PURCHASE_ORDER_VERSION_GUARD_SQL,
  COMMERCE_RETURN_INVOICE_UNREJECTED_GUARD_SQL,
  COMMERCE_WAREHOUSE_ACTIVE_SQL,
  COMMERCE_WAREHOUSE_BRANCH_ACTIVE_SQL,
  COMMERCE_WAREHOUSE_IDENTITY_SQL,
} from '../../../modules/commerce/server/src/adapters/guarded-source-dedupe-sql';
import { COMMERCE_BRANCH_LABEL_SQL, COMMERCE_FULFILLMENT_ORDER_ID_SQL } from '../../../modules/commerce/server/src/adapters/projection-source-dedupe-sql';
import { COMMERCE_POSTING_MAPPING_STATE_SQL } from '../../../modules/commerce/server/src/adapters/settings-dedupe-sql';
import { COMMERCE_SETTLEMENT_BY_ORDER_SQL } from '../../../modules/commerce/server/src/adapters/read-tail-r15-dedupe-sql';
import {
  COMMERCE_LOCK_ORDERS_WRITER,
  COMMERCE_LOCK_OWNER_SOURCES,
  COMMERCE_LOCK_RETURN_UPDATE,
  COMMERCE_LOCK_SERVICE_REFUND_SOURCES,
  COMMERCE_LOCK_STOCK_PRODUCT_UPDATE,
  nativeCommerceLock,
  nativeCommerceLockContract,
} from '../../../modules/commerce/server/src/adapters/native-commerce-lock';
import { ecommerceCommerceSettlementSources } from '@erpx/commerce-server/public/ecommerce-package-sources';
import { salesCommerceSettlementSources } from '@erpx/commerce-server/public/sales-package-sources';
import { salesCommerceSettlementSourcesAsync } from '../../../modules/commerce/server/src/adapters/sales-package-sources';
import { ecommerceNativeOrderRoots } from '@erpx/ecommerce-server/public/package-sources';
import { commercialOwnerProjectionSources } from '@erpx/inventory-server/public/commercial-owner-projection-sources';
import { commercialOwnerProjectionSources as financeProjectionSources } from '@erpx/finance-server/public/commercial-owner-projection-sources';

const host = 'acme.example.com';
const origin = `https://${host}`;
const company = 'company';

const config = (privateBaseUrl: string) =>
  JSON.stringify({ privateBaseUrl, host, holdingSlug: 'acme', origin, timeoutMs: 1000 });

let server: Server | undefined;
afterEach(() => {
  server?.close();
  server = undefined;
  delete process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG;
  delete process.env.ERPX_NATIVE_WORKFLOW_WAVE3_CONFIG;
});

async function listen(
  handler: (req: { headers: Record<string, unknown>; url?: string; body: string }) => {
    status: number;
    value: unknown;
  },
): Promise<string> {
  server = createServer((req, res) => {
    const chunks: Buffer[] = [];
    req.on('data', chunk => chunks.push(Buffer.from(chunk)));
    req.on('end', () => {
      const result = handler({
        headers: req.headers,
        url: req.url,
        body: Buffer.concat(chunks).toString('utf8'),
      });
      res.writeHead(result.status, { 'content-type': 'application/json' });
      res.end(JSON.stringify(result.value));
    });
  });
  await new Promise<void>(resolve => server!.listen(0, '127.0.0.1', resolve));
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('no listener');
  return `http://127.0.0.1:${address.port}`;
}

type Call = { sql: string; values: unknown[]; first: boolean };
/** Minimal caller unit: records the owner-planned statement it is asked to run. */
function database(calls: Call[], row: unknown = { one: 1 }): SqlDatabase {
  const db: Record<string, unknown> = {
    prepare(sql: string) {
      const call: Call = { sql, values: [], first: false };
      calls.push(call);
      return {
        bind(...values: unknown[]) {
          call.values = values;
          return this;
        },
        async first<T>() {
          call.first = true;
          return row as T;
        },
        async all<T>() {
          return { results: [row] as T[] };
        },
        async run<T>() {
          return { results: [] as T[], success: true, meta: { changes: 1, duration: 0 } };
        },
      };
    },
  };
  return db as unknown as SqlDatabase;
}

describe('native Commerce read transport', () => {
  it('fails closed when the native owner transport is not configured', async () => {
    delete process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG;
    await expect(
      nativeCommerceReadFirst('commerce_rd_pms_warehouse_active', [company], database([])),
    ).rejects.toMatchObject({ code: 'COMMERCE_READ_UNAVAILABLE', status: 503 });
  });

  it('fails closed on a malformed native owner transport configuration', async () => {
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = config('http://127.0.0.1:3100');
    await expect(
      nativeCommerceReadFirst('commerce_rd_pms_settings_exists', [company], database([])),
    ).rejects.toBeInstanceOf(NativeCommerceReadError);
  });

  it('sends only kind and values, then returns the natively executed first row', async () => {
    let request: { headers: Record<string, unknown>; url?: string; body: string } | undefined;
    const row = { one: 1 };
    const base = await listen(req => {
      request = req;
      return { status: 200, value: { data: { results: [row] } } };
    });
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = config(base);
    const calls: Call[] = [];
    await expect(
      nativeCommerceReadFirst('commerce_rd_pms_warehouse_active', [company], database(calls, row)),
    ).resolves.toEqual(row);
    // The wire carries no SQL from the TS side.
    expect(JSON.parse(request!.body)).toEqual({
      kind: 'commerce_rd_pms_warehouse_active',
      values: [company],
    });
    expect(request!.headers).toMatchObject({
      host,
      origin,
      accept: 'application/json',
      'content-type': 'application/json',
    });
    expect(request!.url).toBe('/api/v1/holdings/acme/commerce/read-execute');
    // Execution happens in Rust; the retained caller unit is never prepared on.
    expect(calls).toEqual([]);
  });

  it('supports all-row reads executed natively', async () => {
    const base = await listen(() => ({
      status: 200,
      value: { data: { results: [{ one: 1 }] } },
    }));
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = config(base);
    const calls: Call[] = [];
    await expect(
      nativeCommerceReadAll('commerce_rd_pms_settings_exists', [company], database(calls)),
    ).resolves.toEqual([{ one: 1 }]);
    expect(calls).toEqual([]);
  });

  it('returns null when the natively executed read yields no rows', async () => {
    const base = await listen(() => ({ status: 200, value: { data: { results: [] } } }));
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = config(base);
    await expect(
      nativeCommerceReadFirst('commerce_rd_pms_settings_exists', [company], database([])),
    ).resolves.toBeNull();
  });

  it('fails closed on a malformed native read reply', async () => {
    const base = await listen(() => ({ status: 200, value: { data: { statements: [] } } }));
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = config(base);
    await expect(
      nativeCommerceReadFirst('commerce_rd_pms_settings_exists', [company], database([])),
    ).rejects.toMatchObject({ code: 'COMMERCE_READ_RESPONSE_INVALID', status: 503 });
  });

  it('plans a caller-unit guard and runs it through the workflow assertion writer', async () => {
    const guardSql = "EXISTS(SELECT 1 FROM commerce_products WHERE id=? AND version=? AND status='active')";
    const base = await listen(req => {
      if (req.url?.endsWith('/commerce/command-plan'))
        return { status: 200, value: { data: { statements: [{ sql: guardSql, values: ['product', 3] }] } } };
      if (req.url?.includes('/workflow/wave3-command'))
        return { status: 200, value: { data: { sql: 'SELECT 1', values: [] } } };
      return { status: 404, value: {} };
    });
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = config(base);
    process.env.ERPX_NATIVE_WORKFLOW_WAVE3_CONFIG = JSON.stringify({
      privateBaseUrl: base,
      timeoutMs: 1000,
      systemHoldingId: 'acme',
    });
    const calls: Call[] = [];
    const db = database(calls);
    const guard = nativeCommerceGuard(
      db,
      'command',
      'guard',
      'commerce_rd_guard_product_active_version',
      ['product', 3],
    ) as unknown as { withContext(context: { companyId: string; db: SqlDatabase; now: number }): { run(): Promise<unknown> } };
    await guard.withContext({ companyId: company, db, now: 1 }).run();
    expect(calls).toEqual([{ sql: 'SELECT 1', values: [], first: false }]);
    delete process.env.ERPX_NATIVE_WORKFLOW_WAVE3_CONFIG;
  });
});

const adapters = (file: string) =>
  new URL(`../../../modules/commerce/server/src/adapters/${file}`, import.meta.url);

const readTailCases = [
  {
    name: 'COMMERCE_WAREHOUSE_ACTIVE_SQL',
    value: COMMERCE_WAREHOUSE_ACTIVE_SQL,
    literal: "SELECT * FROM commerce_warehouses WHERE id=? AND company_id=? AND status='active' AND (?::text IS NULL OR branch_id=?)",
    files: [],
    native: [
      'commerce.ts',
      'ecommerce-sources.ts',
      'initial-physical-stock-count-sources.ts',
      'inventory-counts-sources.ts',
      'production-command-sources.ts',
    ],
  },
  {
    name: 'COMMERCE_ACTIVE_WAREHOUSES_SQL',
    value: COMMERCE_ACTIVE_WAREHOUSES_SQL,
    literal: "SELECT id,name,branch_id FROM commerce_warehouses WHERE company_id=? AND status='active' AND (?::text IS NULL OR branch_id=?) ORDER BY name",
    files: [],
    native: ['ecommerce-sources.ts', 'inventory-counts-sources.ts', 'production-command-sources.ts'],
  },
  {
    name: 'COMMERCE_WAREHOUSE_IDENTITY_SQL',
    value: COMMERCE_WAREHOUSE_IDENTITY_SQL,
    literal: 'SELECT id,company_id,branch_id,status FROM commerce_warehouses',
    files: ['manufacturing-purchase-sources.ts', 'sales-package-sources.ts', 'supply-package-sources.ts'],
    native: [],
  },
  {
    name: 'COMMERCE_WAREHOUSE_BRANCH_ACTIVE_SQL',
    value: COMMERCE_WAREHOUSE_BRANCH_ACTIVE_SQL,
    literal: "SELECT id,name FROM commerce_warehouses WHERE company_id=? AND branch_id=? AND status='active'",
    files: [],
    native: ['pms-command-facts.ts', 'pms-hospitality-setup-facts.ts'],
  },
  {
    name: 'COMMERCE_PRODUCT_ACTIVE_SQL',
    value: COMMERCE_PRODUCT_ACTIVE_SQL,
    literal: "SELECT * FROM commerce_products WHERE id=? AND company_id=? AND status='active'",
    files: [],
    native: ['commerce.ts', 'inventory-counts-sources.ts'],
  },
] as const;

describe('commerce read-tail r11 warehouse/product guard dedupe', () => {
  it('keeps exactly one byte-identical literal per shared constant', async () => {
    const shared = await readFile(adapters('guarded-source-dedupe-sql.ts'), 'utf8');
    for (const { name, value, literal } of readTailCases) {
      // r19/r20 retained authority uses a tab after SELECT so the executable
      // token leaves the TypeScript read tail while the SQL stays byte-equal
      // after whitespace normalization.
      expect(value.replace(/\t/g, ' '), name).toBe(literal);
      expect(shared.replace(/\t/g, ' ').split(literal).length - 1, name).toBe(1);
    }
    // Pre-existing posting constants, nine r11 literals, two r13 guards and
    // three r14 projection-guard literals added to this shared file; the
    // command-id receipt image and the owner-local receipt source image moved
    // to the native owner registry.
    expect(shared.split('SELECT').length - 1).toBe(13);
  });

  it('backs every call site with its shared constant or a native read kind', async () => {
    for (const { name, literal, files, native } of readTailCases) {
      for (const file of files) {
        const text = await readFile(adapters(file), 'utf8');
        expect(text.split(literal).length - 1, `${name} inline in ${file}`).toBe(0);
        expect(text, `${name} import in ${file}`).toContain(name);
      }
      for (const file of native) {
        const text = await readFile(adapters(file), 'utf8');
        expect(text.split(literal).length - 1, `${name} inline in ${file}`).toBe(0);
        expect(text, `${name} import removed from ${file}`).not.toContain(name);
        expect(text, `${name} native delegation in ${file}`).toContain('nativeCommerceRead');
      }
    }
  });

  it('shares billing, master, receipt, branch-label and stock-lock text', async () => {
    expect(COMMERCE_BILLING_TEST_SOURCE_KEY_SQL).toBe('SELECT 1 FROM billing_test_finance_entries WHERE source_key=?');
    expect(COMMERCE_MASTER_SOURCE_SQL('commerce_products', false)).toContain('to_jsonb(master)::text source FROM commerce_products');
    expect(COMMERCE_MASTER_SOURCE_SQL('commerce_warehouses', true)).toContain('AND (?::text IS NULL OR branch_id=?)');
    expect(COMMERCE_BRANCH_LABEL_SQL).toContain('COALESCE((SELECT n.display_name');
    const lockPlans = JSON.parse(
      readFileSync(adapters('commerce-lock-plans.json'), 'utf8'),
    ) as Record<string, string>;
    expect(lockPlans.commerce_lock_stock_product_update).toContain('SELECT product_id FROM (');
    expect(lockPlans.commerce_lock_stock_product_update).toContain('FOR UPDATE');

    const files = [
      'billing-test-finance.ts',
      'manufacturing-initial-physical-stock-masters.ts',
      'pos-startup-masters.ts',
      'executive-metric-projections.ts',
      'pos-core-facts.ts',
      'inventory-consumption-sources.ts',
    ];
    for (const file of files) {
      const text = await readFile(adapters(file), 'utf8');
      expect(text.split('SELECT 1 FROM billing_test_finance_entries').length - 1, file).toBe(0);
      expect(text.split('to_jsonb(master)::text source').length - 1, file).toBe(0);
      expect(text.split('to_jsonb(receipt)::text source').length - 1, file).toBe(0);
      expect(text.split('COALESCE((SELECT n.display_name').length - 1, file).toBe(0);
      expect(text.split('SELECT product_id FROM (').length - 1, file).toBe(0);
    }
  });

  it('reuses the mounted five-bind native receipt image for both stock-master own-receipt reads', async () => {
    const nativeCall = 'nativeCommerceReadFirst<{image:string}>(RD_EXPENSE_RECEIPT_IMAGE,[key,operation,actor.userId,id,actor.companyId],database)';
    const shared = await readFile(adapters('guarded-source-dedupe-sql.ts'), 'utf8');
    expect(shared).not.toContain('COMMERCE_OWN_RECEIPT_SOURCE_SQL');
    expect(shared.split('to_jsonb(receipt)::text source').length - 1).toBe(0);
    for (const file of ['manufacturing-initial-physical-stock-masters.ts', 'pos-startup-masters.ts']) {
      const text = await readFile(adapters(file), 'utf8');
      expect(text.split(nativeCall).length - 1, `${file} native call`).toBe(1);
      expect(text, `${file} native kind`).toContain('RD_EXPENSE_RECEIPT_IMAGE');
      expect(text, `${file} no TS SQL`).not.toContain('SELECT ');
      expect(text, `${file} no retired constant`).not.toContain('COMMERCE_OWN_RECEIPT_SOURCE_SQL');
      expect(text, `${file} no retired projection`).not.toContain('to_jsonb(receipt)::text source');
    }
  });

  it('reuses the posting mapping state in all four posting setups and drops the zero-importer adapter', async () => {
    expect(COMMERCE_POSTING_MAPPING_STATE_SQL).toContain('chart_id "chartId"');
    expect(COMMERCE_POSTING_MAPPING_STATE_SQL).toContain('FROM commerce_settings WHERE company_id=?');
    for (const file of [
      'posting-setup.ts',
      'sales-goods-posting-setup.ts',
      'manufacturing-posting-setup.ts',
      'pos-posting-setup.ts',
    ]) {
      const text = await readFile(adapters(file), 'utf8');
      expect(text, file).toContain('RD_POSTING_MAPPING_STATE');
      expect(text.split('COMMERCE_POSTING_MAPPING_STATE_SQL').length - 1, file).toBe(0);
      expect(text.split('SELECT ${fields.map(').length - 1, file).toBe(0);
    }
    await expect(readFile(adapters('finance-supplier-payment-source-facts.ts'), 'utf8')).rejects.toThrow();
  });
});

describe('commerce r33 stock lock plan cutover', () => {
  const lockLiteral = 'SELECT warehouse_id FROM (';

  it('keeps one byte-identical FOR UPDATE plan in the owner JSON contract', async () => {
    const plans = JSON.parse(readFileSync(adapters('commerce-lock-plans.json'), 'utf8')) as Record<string, string>;
    expect(plans.commerce_lock_stock_warehouse_update).toBe(
      `SELECT warehouse_id FROM (${commercialOwnerProjectionSources.commerce_stock}) commerce_stock WHERE warehouse_id=? AND product_id=? FOR UPDATE`,
    );
    expect(plans.commerce_lock_stock_warehouse_update).toContain('FOR UPDATE');
  });

  it('backs both lock call sites with the owner contract and no inline literal', async () => {
    const text = await readFile(adapters('production-command-sources.ts'), 'utf8');
    expect(text.split(lockLiteral).length - 1).toBe(0);
    expect(text.split('COMMERCE_LOCK_STOCK_WAREHOUSE_UPDATE').length - 1).toBe(3); // import + 2 calls
    expect(text).toContain('lockReserveStock');
    expect(text).toContain('lockIssueStock');
    expect(text).toContain('nativeCommerceLock(COMMERCE_LOCK_STOCK_WAREHOUSE_UPDATE,db,[warehouse_id,product_id])');
  });
});

describe('commerce read-tail r13 posting receipt native cutover', () => {
  const cases = [
    {
      name: 'RD_POSTING_RECEIPT',
      wire: 'commerce_rd_posting_receipt',
      literal: 'SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>\'companyId\'=?',
      binds: 4,
      files: ['posting-setup.ts', 'sales-goods-posting-setup.ts', 'pos-startup-masters.ts', 'manufacturing-initial-physical-stock-masters.ts'],
    },
    {
      name: 'RD_POSTING_RECEIPT_RECORD',
      wire: 'commerce_rd_posting_receipt_record',
      literal: 'SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>\'companyId\'=?',
      binds: 5,
      files: ['manufacturing-posting-setup.ts', 'pos-posting-setup.ts'],
    },
    {
      name: 'RD_MFG_INITIALIZED_RECEIPT',
      wire: 'commerce_rd_mfg_initialized_receipt',
      literal: 'SELECT 1 FROM command_receipts WHERE operation=\'commerce.manufacturing-posting-setup.initialize\' AND record_id=? AND authority_json::jsonb->>\'companyId\'=?',
      binds: 2,
      files: ['manufacturing-existing-posting-setup.ts'],
    },
    {
      name: 'RD_COMMAND_RECEIPT',
      wire: 'commerce_rd_command_receipt',
      literal: 'SELECT operation,record_id FROM command_receipts WHERE command_id=? AND actor_id=? AND authority_json::jsonb->>\'companyId\'=?',
      binds: 3,
      files: ['purchase-boundary.ts'],
    },
    {
      name: 'RD_FLOW_ASSIGN_RECEIPT',
      wire: 'commerce_rd_flow_assign_receipt',
      literal: 'SELECT 1 FROM command_receipts WHERE command_id=? AND operation=\'flow.assign\' AND record_id=? AND actor_id=? AND authority_json::jsonb->>\'companyId\'=?',
      binds: 4,
      files: ['workflow-purchases.ts'],
    },
  ] as const;

  it('registers byte-identical receipts and the posting-absence guard in Rust and the TS bridge', () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    const bridge = readFileSync(adapters('native-commerce-read.ts'), 'utf8');
    for (const { name, wire, literal, binds } of cases) {
      expect(plans).toContain(`pub const ${name}: &str = "${wire}";`);
      expect(plans).toContain(`"${literal}"`);
      expect(plans).toContain(`kind: ${name},`);
      expect(plans).toContain(`${binds}usize`);
      expect(bridge).toContain(`export const ${name} = '${wire}';`);
    }
    expect(plans).toContain("pub const RD_GUARD_POSTING_ABSENT: &str = \"commerce_rd_guard_posting_absent\";");
    expect(plans).toContain('"NOT EXISTS(SELECT 1 FROM commerce_settings WHERE company_id=?)"');
    expect(bridge).toContain("export const RD_GUARD_POSTING_ABSENT = 'commerce_rd_guard_posting_absent';");
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 237);');
    expect(plans).toContain("pub const RD_POSTING_HISTORY_STATE: &str = \"commerce_rd_posting_history_state\";");
    expect(bridge).toContain("export const RD_POSTING_HISTORY_STATE = 'commerce_rd_posting_history_state';");
  });

  it('rewires every call site and deletes the shared receipt literals', async () => {
    const shared = await readFile(adapters('guarded-source-dedupe-sql.ts'), 'utf8');
    expect(shared).not.toContain('SELECT 1 FROM command_receipts');
    for (const { name, literal, files } of cases) {
      for (const file of files) {
        const text = await readFile(adapters(file), 'utf8');
        expect(text, `${name} retired literal in ${file}`).not.toContain(literal);
        expect(text, `${name} native delegation in ${file}`).toContain(name);
      }
    }
    expect(await readFile(adapters('posting-setup.ts'), 'utf8')).toContain(
      'nativeCommerceReadFirst(RD_POSTING_RECEIPT,[key,operation,actor.userId,actor.companyId],database)',
    );
    expect(await readFile(adapters('sales-goods-posting-setup.ts'), 'utf8')).toContain(
      'nativeCommerceReadFirst(RD_POSTING_RECEIPT,[key,operation,actor.userId,actor.companyId],database)',
    );
    expect(await readFile(adapters('manufacturing-posting-setup.ts'), 'utf8')).toContain(
      'nativeCommerceReadFirst(RD_POSTING_RECEIPT_RECORD,[key,operation,actor.companyId,actor.userId,actor.companyId],database)',
    );
    expect(await readFile(adapters('pos-posting-setup.ts'), 'utf8')).toContain(
      'nativeCommerceReadFirst(RD_POSTING_RECEIPT_RECORD,[key,operation,actor.companyId,actor.userId,actor.companyId],database)',
    );
    expect(await readFile(adapters('manufacturing-existing-posting-setup.ts'), 'utf8')).toContain(
      'nativeCommerceReadFirst(RD_MFG_INITIALIZED_RECEIPT,[actor.companyId,actor.companyId],database)',
    );
    expect(await readFile(adapters('purchase-boundary.ts'), 'utf8')).toContain(
      'nativeCommerceReadFirst<{operation:string;record_id:string}>(RD_COMMAND_RECEIPT,[command.key,actor.userId,actor.companyId],database)',
    );
    expect(await readFile(adapters('workflow-purchases.ts'), 'utf8')).toContain(
      'nativeCommerceReadFirst(RD_FLOW_ASSIGN_RECEIPT,[command.key,id,actor.userId,actor.companyId],database)',
    );
    for (const file of ['posting-setup.ts', 'sales-goods-posting-setup.ts', 'manufacturing-posting-setup.ts', 'pos-posting-setup.ts']) {
      expect(await readFile(adapters(file), 'utf8'), `${file} absent guard`).toContain(
        'nativeCommerceGuard(database,',
      );
      expect(await readFile(adapters(file), 'utf8'), `${file} absent kind`).toContain('RD_GUARD_POSTING_ABSENT');
    }
  });
});

describe('commerce read-tail r14 projection guard / adapter pair dedupe', () => {
  const guards = [
    {
      name: 'COMMERCE_PURCHASE_ORDER_VERSION_GUARD_SQL',
      value: COMMERCE_PURCHASE_ORDER_VERSION_GUARD_SQL,
      literal: "EXISTS(SELECT 1 FROM commerce_orders WHERE id=? AND company_id=? AND version=? AND state=? AND kind='purchase' AND branch_id IS NOT DISTINCT FROM ? AND department_id IS NOT DISTINCT FROM ?)",
      file: 'records-employee-requests-owned-facts.ts',
      call: 'nativeCommerceGuard(database, key, value, RD_GUARD_PURCHASE_ORDER_VERSION',
      uses: 2,
    },
    {
      name: 'COMMERCE_RETURN_INVOICE_UNREJECTED_GUARD_SQL',
      value: COMMERCE_RETURN_INVOICE_UNREJECTED_GUARD_SQL,
      literal: "NOT EXISTS(SELECT 1 FROM commerce_returns WHERE invoice_id=? AND status!='rejected')",
      file: 'finance-close-source.ts',
      call: null,
      uses: 0,
    },
  ] as const;

  it('keeps one byte-identical literal per shared guard constant', async () => {
    const shared = await readFile(adapters('guarded-source-dedupe-sql.ts'), 'utf8');
    for (const { name, value, literal } of guards) {
      expect(value, name).toBe(literal);
      expect(shared.split(literal).length - 1, name).toBe(1);
    }
    expect(COMMERCE_FULFILLMENT_ORDER_ID_SQL).toBe('SELECT order_id FROM commerce_fulfillments WHERE id=?');
    const projection = await readFile(adapters('projection-source-dedupe-sql.ts'), 'utf8');
    expect(projection.split('SELECT order_id FROM commerce_fulfillments WHERE id=?').length - 1).toBe(1);
  });

  it('backs every call site with its constant and keeps prepares independent', async () => {
    for (const { name, literal, file, call, uses } of guards) {
      const text = await readFile(adapters(file), 'utf8');
      expect(text.split(literal).length - 1, `${name} inline in ${file}`).toBe(0);
      if (name === 'COMMERCE_PURCHASE_ORDER_VERSION_GUARD_SQL') expect(text, `${name} native kind in ${file}`).toContain('RD_GUARD_PURCHASE_ORDER_VERSION');
      else expect(text, `${name} native kind in ${file}`).toContain('RD_GUARD_RETURN_INVOICE_UNREJECTED');
      if (call) expect(text.split(call).length - 1, `${name} call sites`).toBe(uses);
    }
    const withholding = await readFile(adapters('finance-withholding-source.ts'), 'utf8');
    expect(withholding.split(guards[1].literal).length - 1).toBe(0);
    expect(withholding).toContain('RD_GUARD_RETURN_INVOICE_UNREJECTED');

    for (const file of ['commerce.ts', 'workflow-flow-routing-facts.ts']) {
      const text = await readFile(adapters(file), 'utf8');
      expect(text.split('SELECT order_id FROM commerce_fulfillments WHERE id=?').length - 1, file).toBe(0);
      expect(text).toContain('RD_FULFILLMENT_ORDER_ID');
    }
    const finance = await readFile(adapters('finance-record-sources.ts'), 'utf8');
    expect(finance.split('SELECT company_id,id FROM finance_payments WHERE FALSE').length - 1).toBe(1); // shared const only
    expect(finance.split('COMMERCE_PAYMENT_EMPTY_SOURCE_SQL').length - 1).toBe(3);

    const attachment = await readFile(adapters('attachment-read-sources.ts'), 'utf8');
    expect(attachment.split('EXISTS(SELECT 1 FROM commerce_fulfillments f WHERE f.id=child.fulfillment_id AND f.order_id=o.id)').length - 1).toBe(0); // both fragments now rendered by fulfillmentParentGuardSql
    expect(attachment.split('EXISTS(SELECT 1 FROM commerce_returns r WHERE r.id=child.return_id AND r.order_id=o.id AND r.company_id=o.company_id)').length - 1).toBe(0); // parent guards now owned by the native source-image kinds
    expect(attachment.split('FULFILLMENT_LINE_PARENT_GUARD').length - 1).toBe(0);
    expect(attachment.split('RETURN_LINE_PARENT_GUARD').length - 1).toBe(0);
    expect(attachment).toContain('RD_ATTACHMENT_SOURCE_IMAGE_PURCHASE');
    expect(attachment).toContain('nativeCommerceReadFirst<Native>(kind,[id,companyId],database)');
  });
});

describe('commerce read-tail r15 settlement / schema-ready dedupe', () => {
  const orderIds = `SELECT native.id FROM (${salesCommerceSettlementSources.orders}) native JOIN (${ecommerceNativeOrderRoots}) root ON root.order_id=native.id AND root.company_id=native.company_id`;

  it('renders byte-identical settlement by-order SQL for both columns', async () => {
    expect(COMMERCE_SETTLEMENT_BY_ORDER_SQL('SRC', 'IDS')).toBe(
      'SELECT native.* FROM (SRC) native WHERE native.order_id IN (IDS)',
    );
    expect(COMMERCE_SETTLEMENT_BY_ORDER_SQL('SRC', 'IDS', 'id')).toBe(
      'SELECT native.* FROM (SRC) native WHERE native.id IN (IDS)',
    );
    const s = salesCommerceSettlementSources;
    const e = ecommerceCommerceSettlementSources;
    expect(e.orders).toBe(COMMERCE_SETTLEMENT_BY_ORDER_SQL(s.orders, orderIds, 'id'));
    // The Sales lines fragment now resolves through the native
    // SOURCE_FRAGMENTS channel (async factory); the sync Ecommerce consumer
    // cutover is a separate lead claim, so e.lines is not asserted here.
    const baseUrl = await listen(() => ({
      status: 200,
      value: { data: { statements: [{ sql: "SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind IN ('quote','sales')", values: [] }] } },
    }));
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG = config(baseUrl);
    const resolved = await salesCommerceSettlementSourcesAsync();
    expect(resolved.lines).toBe("SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind IN ('quote','sales')");
    expect(resolved.orders).toBe(s.orders);
    expect(e.deliveries).toBe(COMMERCE_SETTLEMENT_BY_ORDER_SQL(s.deliveries, orderIds));
    expect(e.deliveryLines).toBe(COMMERCE_SETTLEMENT_BY_ORDER_SQL(s.deliveryLines, orderIds));
    expect(e.returns).toBe(COMMERCE_SETTLEMENT_BY_ORDER_SQL(s.returns, orderIds));
  });

  it('owns byte-identical schema-ready probes as native command-plan kinds', () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, sql] of [
      ['RD_BILLING_TEST_FINANCE_SCHEMA', 'commerce_rd_billing_test_finance_schema', "SELECT to_regclass('billing_test_finance_documents') IS NOT NULL ready"],
      ['RD_MFG_EXISTING_POSTING_SCHEMA', 'commerce_rd_mfg_existing_posting_schema', "SELECT to_regclass('commerce_mfg_existing_posting_confirmations') IS NOT NULL ready"],
    ]) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 237);');
    expect(plans).toContain('fn schema_ready_probes_keep_their_exact_literals()');
    expect(readFileSync(adapters('read-tail-r15-dedupe-sql.ts'), 'utf8')).not.toContain('to_regclass');
  });

  it('keeps one literal per shared helper and leaves no inline duplicates or locks changed', async () => {
    const shared = await readFile(adapters('read-tail-r15-dedupe-sql.ts'), 'utf8');
    expect(shared.split('SELECT').length - 1).toBe(1);

    const sources = await readFile(adapters('ecommerce-package-sources.ts'), 'utf8');
    // The four remaining literals are the distinct return/goods/invoice families.
    expect(sources.split('SELECT native.* FROM (${').length - 1).toBe(4);
    expect(sources.split('native.order_id IN (${orderIds})').length - 1).toBe(0);
    expect(sources.split('native.id IN (${orderIds})').length - 1).toBe(0);
    expect(sources.split('COMMERCE_SETTLEMENT_BY_ORDER_SQL').length - 1).toBe(6); // import + five call sites
    expect(sources).not.toContain('LOCK TABLE');

    const mfg = await readFile(adapters('manufacturing-existing-posting-setup.ts'), 'utf8');
    expect(mfg).not.toContain('to_regclass');
    expect(mfg.split('nativeCommerceReadFirst<boolean>(RD_MFG_EXISTING_POSTING_SCHEMA, [], database)').length - 1).toBe(1);
    expect(mfg.split('COMMERCE_LOCK_MFG_CONFIRMATION_WRITER').length - 1).toBe(2);

    const billing = await readFile(adapters('billing-test-finance-ready.ts'), 'utf8');
    expect(billing).not.toContain('to_regclass');
    expect(billing.split("nativeCommerceReadFirst<{ready:boolean}>(RD_BILLING_TEST_FINANCE_SCHEMA,[],registeredDatabases(env,'h003').write)").length - 1).toBe(1);
  });

  it('owns the legacy attachment scope read as a native kind with no TypeScript SQL', async () => {
    const sql =
      'SELECT company_id,branch_id branch_id,department_id department_id,version FROM commerce_orders WHERE id=?';
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain(
      'pub const RD_LEGACY_ATTACHMENT_SCOPE: &str = "commerce_rd_legacy_attachment_scope";',
    );
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('kind: RD_LEGACY_ATTACHMENT_SCOPE,');
    expect(plans).toContain('fn legacy_attachment_scope_keeps_its_exact_literal()');
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 237);');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_LEGACY_ATTACHMENT_SCOPE = 'commerce_rd_legacy_attachment_scope';",
    );
    const source = await readFile(adapters('attachment-migration-owner.ts'), 'utf8');
    expect(source).not.toContain('SELECT ');
    expect(source).not.toContain('descriptors');
    expect(source).toContain('"commerce_order_delivery":RD_LEGACY_ATTACHMENT_SCOPE');
    expect(source).toContain(
      'nativeCommerceReadFirst<{company_id:string;branch_id:string|null;department_id:string|null;version:number}>(ownerKind,[id],db)',
    );
    expect(source).toContain('if(!ownerKind)return Promise.resolve(null)');
  });

  it('owns the expense-posting prerequisite settings source as a native kind', async () => {
    const sql = 'SELECT to_jsonb(s)::text source FROM commerce_settings s WHERE s.company_id=?';
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('pub const RD_EXPENSE_PREREQUISITE_SETTINGS_SOURCE: &str =');
    expect(plans).toContain('"commerce_rd_expense_prerequisite_settings_source"');
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('kind: RD_EXPENSE_PREREQUISITE_SETTINGS_SOURCE,');
    expect(plans).toContain('fn expense_prerequisite_settings_source_keeps_its_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_EXPENSE_PREREQUISITE_SETTINGS_SOURCE = 'commerce_rd_expense_prerequisite_settings_source';",
    );
    const source = await readFile(adapters('expense-posting-prerequisite-sources.ts'), 'utf8');
    expect(source).not.toContain('SELECT ');
    expect(source).toContain(
      'nativeCommerceReadFirst<{source:string}>(RD_EXPENSE_PREREQUISITE_SETTINGS_SOURCE,[actor.companyId],database)',
    );
  });

  it('keeps Supplier Bill receipt IDs in the same-connection Rust reader only', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('fn supplier_bill_receipt_ids_have_no_http_plan()');
    expect(plans).toContain('pub async fn supplier_bill_receipt_ids(');
    expect(plans).toContain('sqlx::query_scalar(SUPPLIER_BILL_RECEIPT_IDS_SQL)');
    expect(plans).toContain('.fetch_all(connection)');
    const publicSource = await readFile(adapters('../public/native_commerce_read_sql.rs'), 'utf8');
    expect(publicSource).toContain('supplier_bill_receipt_ids');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).not.toContain('RD_SUPPLIER_BILL_RECEIPT_IDS');
    expect(existsSync(adapters('supplier-bill-attachment-sources.ts'))).toBe(false);
    expect(existsSync(adapters('../public/supplier-bill-attachment-sources.ts'))).toBe(false);
  });

  it('owns both POS private-image product reads as native kinds', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, sql] of [
      ['RD_POS_PRODUCT_VERSION', 'commerce_rd_pos_product_version', 'SELECT version FROM commerce_products WHERE id=? AND company_id=?'],
      ['RD_POS_PRODUCT_IMAGE', 'commerce_rd_pos_product_image', 'SELECT to_jsonb(product)::text image FROM commerce_products product WHERE product.id=? AND product.company_id=?'],
    ]) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn pos_image_product_reads_keep_their_exact_literals()');
    const source = await readFile(adapters('pos-images-facts.ts'), 'utf8');
    expect(source).not.toContain('SELECT ');
    expect(source).toContain(
      'nativeCommerceReadFirst<{version:number}>(RD_POS_PRODUCT_VERSION,[facts.productId,facts.companyId],db)',
    );
    expect(source).toContain(
      'nativeCommerceReadFirst<string>(RD_POS_PRODUCT_IMAGE,[productId,companyId],db)',
    );
    expect(source).toContain('COMMERCE_LOCK_PRODUCT_WRITER');
    expect(source).toContain('nativeCommerceLock(COMMERCE_LOCK_PRODUCT_WRITER,db)');
  });

  it('owns both landed-cost reads as native kinds with no inline SQL', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, sql] of [
      ['RD_LANDED_COST_RECEIPT_LINES', 'commerce_rd_landed_cost_receipt_lines', 'SELECT fl.*,ol.product_id,p.tracking_mode FROM commerce_fulfillment_lines fl JOIN commerce_order_lines ol ON ol.id=fl.order_line_id JOIN commerce_products p ON p.id=ol.product_id WHERE fl.fulfillment_id=? ORDER BY ol.ordinal'],
      ['RD_LANDED_COST_POSTING_CONFIG', 'commerce_rd_landed_cost_posting_config', 'SELECT chart_id,inventory_account_id FROM commerce_settings WHERE company_id=?'],
    ]) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn landed_cost_reads_keep_their_exact_literals()');
  });

  it('owns the transit EXISTS guards as native command-plan kinds', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, sql] of [
      ['RD_TRANSIT_ACTIVE_LOCATION', 'commerce_rd_transit_active_location', "EXISTS(SELECT 1 FROM commerce_warehouses WHERE id=? AND company_id=? AND branch_id=? AND status='active')"],
      ['RD_TRANSIT_PRODUCT_VERSION', 'commerce_rd_transit_product_version', "EXISTS(SELECT 1 FROM commerce_products WHERE id=? AND company_id=? AND status='active' AND version=?)"],
    ]) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn transit_guard_predicates_keep_their_exact_literals()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      'export async function nativeCommerceReadPlan(',
    );
    const source = await readFile(adapters('inventory-transit-sources.ts'), 'utf8');
    expect(source).not.toContain('EXISTS(SELECT');
    expect(source).not.toContain('SELECT ');
    expect(source).toContain('ownerGuard(db,key,value,RD_TRANSIT_ACTIVE_LOCATION,[value2,company_id,value3])');
    expect(source).toContain('ownerGuard(db,key,value,RD_TRANSIT_PRODUCT_VERSION,[product_id,companyId,product_version])');
    expect(source).toContain('return nativeCommerceGuard(db,key,value,kind,args);');
  });

  it('owns the POS full active-warehouses read as a native kind', async () => {
    const sql =
      "SELECT * FROM commerce_warehouses WHERE company_id=? AND status='active' AND (?::text IS NULL OR branch_id=?) ORDER BY name";
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('pub const RD_POS_WAREHOUSES_ALL: &str = "commerce_rd_pos_warehouses_all";');
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('kind: RD_POS_WAREHOUSES_ALL,');
    expect(plans).toContain('fn pos_warehouses_all_keeps_its_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_POS_WAREHOUSES_ALL = 'commerce_rd_pos_warehouses_all';",
    );
    const source = await readFile(adapters('pos-facts.ts'), 'utf8');
    expect(source).not.toContain(sql);
    expect(source).toContain(
      'nativeCommerceReadAll<SqlValueRow>(RD_POS_WAREHOUSES_ALL,[facts.company,facts.branch,facts.branch2],db)',
    );
    expect(source).toContain('COUNT(DISTINCT p.id)::int count');
  });

  it('owns the existing-posting confirmation image read as a native kind', async () => {
    const sql =
      'SELECT to_jsonb(s)::text image FROM commerce_mfg_existing_posting_confirmations s WHERE company_id=?';
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain(
      'pub const RD_MFG_EXISTING_POSTING_CONFIRMATION_IMAGE: &str =',
    );
    expect(plans).toContain('"commerce_rd_mfg_existing_posting_confirmation_image"');
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('kind: RD_MFG_EXISTING_POSTING_CONFIRMATION_IMAGE,');
    expect(plans).toContain('fn mfg_posting_confirmation_image_keeps_its_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_MFG_EXISTING_POSTING_CONFIRMATION_IMAGE = 'commerce_rd_mfg_existing_posting_confirmation_image';",
    );
    const source = await readFile(adapters('manufacturing-existing-posting-setup.ts'), 'utf8');
    expect(source).not.toContain(sql);
    expect(source).toContain(
      'nativeCommerceReadFirst<string>(RD_MFG_EXISTING_POSTING_CONFIRMATION_IMAGE,[companyId],database)',
    );
    expect(source).not.toContain('SELECT to_jsonb(r)::text image FROM command_receipts r WHERE');
    expect(source).toContain('RD_MFG_EXISTING_RECEIPT_IMAGE');
  });

  it('owns the sales delivery-notification line read as a native kind', async () => {
    const sql =
      'SELECT p.sku,fl.quantity_milli,p.unit FROM commerce_fulfillment_lines fl JOIN commerce_order_lines ol ON ol.id=fl.order_line_id JOIN commerce_products p ON p.id=ol.product_id WHERE fl.fulfillment_id=? ORDER BY ol.ordinal';
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('pub const RD_SALES_NOTIFICATION_LINES: &str = "commerce_rd_sales_notification_lines";');
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('kind: RD_SALES_NOTIFICATION_LINES,');
    expect(plans).toContain('fn sales_notification_lines_keep_their_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_SALES_NOTIFICATION_LINES = 'commerce_rd_sales_notification_lines';",
    );
    const source = await readFile(adapters('sales-order-sources.ts'), 'utf8');
    expect(source).not.toContain(sql);
    expect(source).toContain(
      'nativeCommerceReadAll<Row>(RD_SALES_NOTIFICATION_LINES,[fulfillmentId],write)',
    );
    expect(source).not.toContain('financeProjectionSources.finance_parties');
    expect(source).toContain('RD_SALES_DELIVERY_NOTIFICATION_FACTS');
    expect(source).toContain('RD_SALES_ORDER_WORK_ROWS');
  });

  it('owns the purchase-control source and return-line reads as native kinds', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, sql, binds] of [
      ['RD_PURCHASE_CONTROL_ORDER', 'commerce_rd_purchase_control_order', 'SELECT DISTINCT o.id,o.kind,o.company_id,o.branch_id,o.department_id FROM commerce_orders o WHERE o.id=?', 1],
      ['RD_PURCHASE_CONTROL_INVOICE', 'commerce_rd_purchase_control_invoice', 'SELECT DISTINCT o.id,o.kind,o.company_id,o.branch_id,o.department_id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id WHERE f.invoice_id=?', 1],
      ['RD_PURCHASE_CONTROL_RETURN_LINES', 'commerce_rd_purchase_control_return_lines', 'SELECT r.id,EXISTS(SELECT 1 FROM commerce_return_lines rl JOIN commerce_fulfillment_lines fl ON fl.id=rl.fulfillment_line_id JOIN commerce_order_lines ol ON ol.id=fl.order_line_id WHERE rl.return_id=r.id AND ol.item_type!=\'service\') has_stock FROM commerce_returns r JOIN commerce_orders o ON o.id=r.order_id WHERE o.id=? AND o.company_id=? AND (? IS NULL OR o.branch_id=?) AND (? IS NULL OR o.department_id=?)', 6],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(plans).toContain(`${binds}usize`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn purchase_control_reads_keep_their_exact_literals()');
    const source = await readFile(adapters('purchase-controls.ts'), 'utf8');
    expect(source).not.toContain('SELECT ');
    expect(source).toContain('target.type === "invoice" ? RD_PURCHASE_CONTROL_INVOICE : RD_PURCHASE_CONTROL_ORDER');
    expect(source).toContain('nativeCommerceReadAll<{id:string;has_stock:boolean|number}>(RD_PURCHASE_CONTROL_RETURN_LINES,[orderId,actor.companyId,actor.branchId,actor.branchId,actor.departmentId,actor.departmentId],database)');
  });

  it('owns the initial-count warehouse and stock-product master reads', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, sql] of [
      ['RD_INITIAL_COUNT_WAREHOUSES', 'commerce_rd_initial_count_warehouses', "SELECT id,name,branch_id FROM commerce_warehouses WHERE company_id=? AND status='active' AND (?::text IS NULL OR branch_id=?) ORDER BY name,id"],
      ['RD_INITIAL_COUNT_STOCK_PRODUCT', 'commerce_rd_initial_count_stock_product', "SELECT * FROM commerce_products WHERE id=? AND company_id=? AND status='active' AND item_type='stock'"],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn initial_count_master_reads_keep_their_exact_literals()');
    const source = await readFile(adapters('initial-physical-stock-count-sources.ts'), 'utf8');
    expect(source).not.toContain('SELECT id,name,branch_id FROM commerce_warehouses');
    expect(source).not.toContain("SELECT * FROM commerce_products WHERE id=? AND company_id=? AND status='active' AND item_type='stock'");
    expect(source).toContain('nativeCommerceReadAll<CountRow>(RD_INITIAL_COUNT_WAREHOUSES,[actor.companyId,actor.branchId,actor.branchId],database)');
    expect(source).toContain('nativeCommerceReadFirst<CountRow>(RD_INITIAL_COUNT_STOCK_PRODUCT,[productId,actor.companyId],database)');
    expect(source).toContain('return {warehouses,products};');
    expect(source).toContain('command_receipts');
  });

  it('owns the three PMS owner-local reads and the stock row-lock kind', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, sql] of [
      ['RD_PMS_PRODUCT_OPTIONS', 'commerce_rd_pms_product_options', "SELECT id,name FROM commerce_products WHERE company_id=? AND status='active'"],
      ['RD_PMS_WAREHOUSE_ID', 'commerce_rd_pms_warehouse_id', "SELECT id FROM commerce_warehouses WHERE id=? AND company_id=? AND branch_id=? AND status='active'"],
      ['RD_PMS_PRODUCT_WAREHOUSE_SCOPE', 'commerce_rd_pms_product_warehouse_scope', "SELECT 1 FROM commerce_products p JOIN commerce_warehouses w ON w.id=? WHERE p.id=? AND p.company_id=? AND w.company_id=p.company_id AND w.branch_id=? AND p.status='active' AND w.status='active'"],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn pms_owner_local_reads_keep_their_exact_literals()');
    const source = await readFile(adapters('pms-command-facts.ts'), 'utf8');
    for (const sql of [
      "SELECT id,name FROM commerce_products WHERE company_id=? AND status='active'",
      "SELECT id FROM commerce_warehouses WHERE id=? AND company_id=? AND branch_id=? AND status='active'",
      "SELECT 1 FROM commerce_products p JOIN commerce_warehouses w ON w.id=? WHERE p.id=? AND p.company_id=? AND w.company_id=p.company_id AND w.branch_id=? AND p.status='active' AND w.status='active'",
    ]) expect(source).not.toContain(sql);
    expect(source).toContain('nativeCommerceReadAll<{\n            id: string;\n            name: string;\n        }>(RD_PMS_PRODUCT_OPTIONS,[facts.companyId],db)');
    expect(source).toContain('nativeCommerceReadFirst<{id:string}>(RD_PMS_WAREHOUSE_ID,[facts.warehouseId,facts.companyId,facts.branchId],db)');
    expect(source).toContain("nativeCommerceReadFirst<{ '1': number }>(RD_PMS_PRODUCT_WAREHOUSE_SCOPE,[facts.warehouseId,facts.productId,facts.companyId,facts.branchId],db)");
    expect(source).toContain('COMMERCE_LOCK_STOCK_QUANTITY_UPDATE');
    expect(source).toContain('nativeCommerceLock(COMMERCE_LOCK_STOCK_QUANTITY_UPDATE,db,[facts.warehouseId,facts.productId])');
  });

  it('owns the attachment product source image as a native kind', async () => {
    const sql = 'SELECT to_jsonb(p)::text image FROM commerce_products p WHERE p.id=? AND p.company_id=?';
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('pub const RD_ATTACHMENT_PRODUCT_IMAGE: &str = "commerce_rd_attachment_product_image";');
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('kind: RD_ATTACHMENT_PRODUCT_IMAGE,');
    expect(plans).toContain('fn attachment_product_image_keeps_its_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_ATTACHMENT_PRODUCT_IMAGE = 'commerce_rd_attachment_product_image';",
    );
    const source = await readFile(adapters('attachment-read-sources.ts'), 'utf8');
    expect(source).not.toContain(sql);
    expect(source).toContain('nativeCommerceReadFirst<string>(RD_ATTACHMENT_PRODUCT_IMAGE,[id,companyId],database)');
    expect(source).toContain('commerceAttachmentPosSourceImage(database,companyId,id)');
  });

  it('owns all executive order-evidence variants as four native metric plans', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, marker, binds] of [
      ['RD_EXEC_SALES_ORDERS_EVIDENCE', 'commerce_rd_exec_sales_orders_evidence', "o.state IN ('confirmed','partially_fulfilled','fulfilled') AND o.order_date BETWEEN ? AND ? AND o.currency=?", 16],
      ['RD_EXEC_SALES_CANCELLATIONS_EVIDENCE', 'commerce_rd_exec_sales_cancellations_evidence', "o.state='cancelled' AND o.updated_at>=? AND o.updated_at<?", 15],
      ['RD_EXEC_SALES_CANCELLATION_VALUE_EVIDENCE', 'commerce_rd_exec_sales_cancellation_value_evidence', 'o.approved_by IS NOT NULL AND o.currency=?', 16],
      ['RD_EXEC_SALES_FULFILLMENT_EVIDENCE', 'commerce_rd_exec_sales_fulfillment_evidence', 'EXISTS(SELECT 1 FROM commerce_order_lines l WHERE l.order_id=o.id)', 15],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(marker);
      expect(plans).toContain(`kind: ${kind},`);
      expect(plans).toContain(`${binds}usize`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn executive_evidence_plans_cover_the_closed_metric_variants()');
    const source = await readFile(adapters('executive-main-evidence-sources.ts'), 'utf8');
    expect(source).not.toContain('SELECT ');
    expect(source).not.toContain('db.prepare(');
    expect(source).toContain('nativeCommerceReadAll<SalesOrderEvidenceRow>(orderEvidencePlan(metric)');
    expect(source).toContain('nativeCommerceReadAll<SalesFulfillmentEvidenceRow>(RD_EXEC_SALES_FULFILLMENT_EVIDENCE');
    expect(source).toContain('EVIDENCE_CURSOR_INVALID');
    expect(source).toContain('factsSearchSalesOrderEvidence');
    expect(source).toContain('factsReadSalesFulfillmentEvidence');
  });

  it('owns the inline executive projection fragments as native source authority', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, marker] of [
      ['RD_PROJECTION_ORDER_LINES', 'commerce_rd_projection_order_lines', '\\"discount_bps\\",\\"item_type\\" FROM commerce_order_lines'],
      ['RD_PROJECTION_PRODUCTS', 'commerce_rd_projection_products', '\\"tracking_mode\\",\\"item_type\\" FROM commerce_products'],
      ['RD_PROJECTION_RETURN_LINES', 'commerce_rd_projection_return_lines', '\\"expected_subtotal_minor\\" FROM commerce_return_lines'],
      ['RD_PROJECTION_RETURN_LOT_ALLOCATIONS', 'commerce_rd_projection_return_lot_allocations', '\\"snapshot_version\\" FROM commerce_return_lot_allocations'],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str =`);
      expect(plans).toContain(`"${wire}"`);
      expect(plans).toContain(marker);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn executive_projection_fragments_keep_their_exact_literals()');
    expect(plans).toContain('assert_eq!(SOURCE_FRAGMENTS.len(), 6);');
    // Deletion is blocked: the cross-owner consumers embed these strings.
    const source = await readFile(adapters('inventory-executive-owner-projections.ts'), 'utf8');
    expect(source).toContain('commerce_order_lines: "SELECT');
    expect(source).toContain('COMMERCE_FULFILLMENT_LINES_SQL');
  });

  it('owns the three attachment policy descriptor reads as native kinds', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, marker] of [
      ['RD_POLICY_PURCHASE_RECEIPT', 'commerce_rd_policy_purchase_receipt', "o.kind='purchase'"],
      ['RD_POLICY_FULFILLMENT', 'commerce_rd_policy_fulfillment', 'NULL::text department_id,o.kind,f.version'],
      ['RD_POLICY_PRODUCT', 'commerce_rd_policy_product', 'NULL::text branch_id,NULL::text department_id,version'],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(marker);
      expect(plans).toContain(`kind: ${kind},`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn policy_descriptor_reads_keep_their_exact_literals()');
    const source = await readFile(adapters('attachments-policy-facts.ts'), 'utf8');
    for (const sql of [
      "SELECT o.company_id,o.branch_id,o.department_id,o.version FROM commerce_orders o WHERE o.id=? AND o.company_id=? AND o.kind='purchase'",
      'SELECT o.company_id,o.branch_id,NULL::text department_id,o.kind,f.version FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE f.id=? AND o.company_id=?',
      'SELECT company_id,NULL::text branch_id,NULL::text department_id,version FROM commerce_products WHERE id=? AND company_id=?',
    ]) expect(source).not.toContain(sql);
    expect(source).toContain('nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(RD_POLICY_PURCHASE_RECEIPT');
    expect(source).toContain('(RD_POLICY_FULFILLMENT,[facts.targetId,facts.companyId],db)');
    expect(source).toContain('(RD_POLICY_PRODUCT,[facts.targetId,facts.companyId],db)');
    expect(source).toContain('(RD_POLICY_SALES_DELIVERY,[facts.targetId,facts.companyId],db)');
    expect(source).toContain('(RD_POLICY_PURCHASE_ORDER,[facts.targetId,facts.companyId],db)');
    expect(source).not.toContain('commerceOrdersReadSql');
  });

  it('owns the Commerce posting-prerequisite state witness as a native kind', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('pub const RD_POSTING_PREREQUISITE_STATE: &str = "commerce_rd_posting_prerequisite_state";');
    expect(plans).toContain('kind: RD_POSTING_PREREQUISITE_STATE,');
    expect(plans).toContain('5usize');
    expect(plans).toContain('fn posting_prerequisite_state_keeps_its_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_POSTING_PREREQUISITE_STATE = 'commerce_rd_posting_prerequisite_state';",
    );
    const source = await readFile(adapters('posting-prerequisite-sources.ts'), 'utf8');
    expect(source).not.toContain('SELECT ');
    expect(source).toContain('nativeCommerceReadFirst<{configured:boolean;history:boolean}>(RD_POSTING_PREREQUISITE_STATE,[companyId,companyId,companyId,companyId,companyId],database)');
    expect(source).toContain('Commerce initial posting state is unavailable.');
  });

  it('owns all inventory attachment image reads as native kinds', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    for (const [kind, wire, marker, binds] of [
      ['RD_INVENTORY_ATTACHMENT_WAREHOUSES', 'commerce_rd_inventory_attachment_warehouses', 'jsonb_agg(to_jsonb(w) ORDER BY w.id)::text image', 2],
      ['RD_INVENTORY_ATTACHMENT_PRODUCTS', 'commerce_rd_inventory_attachment_products', 'jsonb_agg(to_jsonb(p) ORDER BY p.id)::text image', 2],
      ['RD_INVENTORY_ATTACHMENT_STOCK', 'commerce_rd_inventory_attachment_stock', 'jsonb_agg(to_jsonb(s) ORDER BY s.warehouse_id,s.product_id)::text image', 3],
      ['RD_INVENTORY_ATTACHMENT_RECEIPT', 'commerce_rd_inventory_attachment_receipt', "jsonb_build_object('receipt',to_jsonb(f)", 2],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(marker);
      expect(plans).toContain(`kind: ${kind},`);
      expect(plans).toContain(`${binds}usize`);
      expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
        `export const ${kind} = '${wire}';`,
      );
    }
    expect(plans).toContain('fn inventory_attachment_images_keep_their_exact_literals()');
    const source = await readFile(adapters('inventory-attachment-sources.ts'), 'utf8');
    expect(source).not.toContain('SELECT ');
    expect(source).toContain('(RD_INVENTORY_ATTACHMENT_WAREHOUSES,[input.companyId,JSON.stringify(input.warehouseIds)],database)');
    expect(source).toContain('(RD_INVENTORY_ATTACHMENT_PRODUCTS,[input.companyId,JSON.stringify(input.productIds)],database)');
    expect(source).toContain('(RD_INVENTORY_ATTACHMENT_STOCK,[input.companyId,JSON.stringify(input.warehouseIds),JSON.stringify(input.productIds)],database)');
    expect(source).toContain('(RD_INVENTORY_ATTACHMENT_RECEIPT,[input.companyId,input.receiptId],database)');
    expect(source).toContain('COMMERCE_LOCK_INVENTORY_ATTACHMENT_SOURCES');
    expect(source).toContain('nativeCommerceLock(COMMERCE_LOCK_INVENTORY_ATTACHMENT_SOURCES,database)');
  });

  it('owns the workspace order-existence probe as a native kind', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('pub const RD_WORKSPACE_ORDER_EXISTS: &str = "commerce_rd_workspace_order_exists";');
    expect(plans).toContain('"SELECT 1 FROM commerce_orders WHERE id=?"');
    expect(plans).toContain('kind: RD_WORKSPACE_ORDER_EXISTS,');
    expect(plans).toContain('fn workspace_order_exists_keeps_its_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_WORKSPACE_ORDER_EXISTS = 'commerce_rd_workspace_order_exists';",
    );
    const source = await readFile(adapters('record-purchases.ts'), 'utf8');
    expect(source).not.toContain('SELECT 1 FROM commerce_orders WHERE id=?');
    expect(source).toContain('nativeCommerceReadFirst<{ \'1\': number }>(RD_WORKSPACE_ORDER_EXISTS,[id],database)');
    // Cross-owner predicate builders stay; they are not executable reads here.
    expect(source).toContain('assignmentReadSql');
    expect(source).toContain('purchasedCapabilityPredicate');
  });

  it('owns the order source-id lookup as a native kind', async () => {
    const plans = readFileSync(adapters('native_commerce_read_sql.rs'), 'utf8');
    expect(plans).toContain('pub const RD_ORDER_BY_SOURCE_ID: &str = "commerce_rd_order_by_source_id";');
    expect(plans).toContain('"SELECT id,number FROM commerce_orders WHERE source_id=?"');
    expect(plans).toContain('kind: RD_ORDER_BY_SOURCE_ID,');
    expect(plans).toContain('fn order_by_source_id_keeps_its_exact_literal()');
    expect(readFileSync(adapters('native-commerce-read.ts'), 'utf8')).toContain(
      "export const RD_ORDER_BY_SOURCE_ID = 'commerce_rd_order_by_source_id';",
    );
    const source = await readFile(adapters('commerce-order-read.ts'), 'utf8');
    expect(source).not.toContain('SELECT id,number FROM commerce_orders WHERE source_id=?');
    expect(source).toContain('nativeCommerceReadAll<Row>(RD_ORDER_BY_SOURCE_ID,[facts.id],db)');
    expect(source).not.toContain('people_payrollProjectionSources');
    expect(source).not.toMatch(/db\.prepare\(/);
    for (const name of ['RD_ORDER_READ_HISTORY','RD_ORDER_READ_FULFILLMENT_EVIDENCE','RD_ORDER_READ_CUSTOMER_NOTIFICATIONS','RD_ORDER_READ_NOTIFICATION_SETTINGS']) {
      expect(source).toContain(name);
      expect(plans).toContain(`pub const ${name}: &str`);
    }
    expect(plans).toContain('commerce_rd_order_read_history');
    expect(plans).toContain('commerce_rd_order_read_fulfillment_evidence');
    expect(plans).toContain('commerce_rd_order_read_customer_notifications');
    expect(plans).toContain('commerce_rd_order_read_notification_settings');
  });
});

/** r30: fixed owner-local Commerce guards move behind native command-plan
 * kinds and the deferred assertion descriptor; no guard SQL stays in TS. */
const nativeGuardCases = [
  ['RD_GUARD_WAREHOUSE_PRODUCT_ACTIVE', 'commerce_rd_guard_warehouse_product_active', "EXISTS(SELECT 1 FROM commerce_warehouses w JOIN commerce_products p ON p.company_id=w.company_id WHERE w.id=? AND p.id=? AND w.company_id=? AND w.status='active' AND p.status='active')"],
  ['RD_GUARD_RETURN_LINE_REMAINING', 'commerce_rd_guard_return_line_remaining', "(SELECT quantity_milli-COALESCE((SELECT SUM(rl.quantity_milli) FROM commerce_return_lines rl JOIN commerce_returns r ON r.id=rl.return_id WHERE rl.fulfillment_line_id=? AND r.status!='rejected'),0)>=? FROM commerce_fulfillment_lines WHERE id=? AND fulfillment_id=?)"],
  ['RD_GUARD_ORDER_LINE_FULFILLABLE', 'commerce_rd_guard_order_line_fulfillable', 'EXISTS(SELECT 1 FROM commerce_order_lines WHERE id=? AND fulfilled_milli=? AND quantity_milli-fulfilled_milli>=?)'],
  ['RD_GUARD_FULFILLMENT_INVOICE_ABSENT', 'commerce_rd_guard_fulfillment_invoice_absent', 'EXISTS(SELECT 1 FROM commerce_fulfillments WHERE id=? AND version=? AND invoice_id IS NULL)'],
  ['RD_GUARD_RETURN_REQUESTED_VERSION', 'commerce_rd_guard_return_requested_version', "EXISTS(SELECT 1 FROM commerce_returns WHERE id=? AND company_id=? AND status='requested' AND version=?)"],
  ['RD_GUARD_PRODUCT_ACTIVE_VERSION', 'commerce_rd_guard_product_active_version', "EXISTS(SELECT 1 FROM commerce_products WHERE id=? AND version=? AND status='active')"],
  ['RD_GUARD_PRODUCT_COMPANY_ACTIVE', 'commerce_rd_guard_product_company_active', "EXISTS(SELECT 1 FROM commerce_products WHERE id=? AND company_id=? AND status='active')"],
  ['RD_GUARD_WAREHOUSE_VERSION_ACTIVE', 'commerce_rd_guard_warehouse_version_active', "EXISTS(SELECT 1 FROM commerce_warehouses WHERE id=? AND version=? AND status='active')"],
  ['RD_GUARD_WAREHOUSE_COMPANY_ACTIVE', 'commerce_rd_guard_warehouse_company_active', "EXISTS(SELECT 1 FROM commerce_warehouses WHERE id=? AND company_id=? AND status='active')"],
  ['RD_GUARD_WAREHOUSE_BRANCH_VERSION_ACTIVE', 'commerce_rd_guard_warehouse_branch_version_active', "EXISTS(SELECT 1 FROM commerce_warehouses WHERE id=? AND company_id=? AND branch_id=? AND version=? AND status='active')"],
  ['RD_GUARD_PRODUCT_COMPANY_VERSION', 'commerce_rd_guard_product_company_version', 'EXISTS(SELECT 1 FROM commerce_products WHERE id=? AND company_id=? AND version=?)'],
  ['RD_GUARD_WAREHOUSE_COMPANY_BRANCH_VERSION', 'commerce_rd_guard_warehouse_company_branch_version', 'EXISTS(SELECT 1 FROM commerce_warehouses WHERE id=? AND company_id=? AND branch_id=? AND version=?)'],
  ["RD_GUARD_STOCK_ABSENT", "commerce_rd_guard_stock_absent", "NOT EXISTS(SELECT 1 FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND product_id=?)"],
  ["RD_GUARD_STOCK_VERSION", "commerce_rd_guard_stock_version", "EXISTS(SELECT 1 FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND product_id=? AND version=?)"],
  ["RD_GUARD_STOCK_SNAPSHOT", "commerce_rd_guard_stock_snapshot", "EXISTS(SELECT 1 FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND product_id=? AND version=? AND quantity_milli=? AND value_minor=?)"],
  ["RD_GUARD_STOCK_ISSUE", "commerce_rd_guard_stock_issue", "EXISTS(SELECT 1 FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND product_id=? AND version=? AND quantity_milli>=? AND value_minor>=?)"],
  ["RD_GUARD_STOCK_RESERVE_AVAILABILITY", "commerce_rd_guard_stock_reserve_availability", "COALESCE((SELECT quantity_milli FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND product_id=?),0)-COALESCE((SELECT sum(quantity_milli) FROM inventory_active_reservations WHERE warehouse_id=? AND product_id=?),0)>=?"],
  ["RD_GUARD_STOCK_WAREHOUSE_EMPTY", "commerce_rd_guard_stock_warehouse_empty", "NOT EXISTS(SELECT 1 FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND quantity_milli>0)"],
  ["RD_GUARD_REFUND_CASH_ACCOUNT", "commerce_rd_guard_refund_cash_account", "EXISTS(SELECT 1 FROM (SELECT \"id\",\"chart_id\",\"company_id\",\"code\",\"name\",\"category\",\"parent_id\",\"currency\",\"is_control\",\"status\",\"version\",\"created_at\",\"updated_at\",\"control_kind\" FROM finance_accounts) finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND category='asset' AND status='active' AND id<>? AND (id=(SELECT cash_account_id FROM commerce_settings WHERE company_id=finance_accounts.company_id) OR (?::text IS NOT NULL AND control_kind='bank')))"],
  ["RD_GUARD_REFUND_FOREIGN_CREDIT", "commerce_rd_guard_refund_foreign_credit", "EXISTS(SELECT 1 FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"return_id\",\"invoice_id\",\"party_id\",\"direction\",\"currency\",\"chart_id\",\"balance_account_id\",\"amount_minor\",\"outstanding_minor\",\"status\",\"beneficiary_name\",\"beneficiary_account\",\"approval_reason\",\"created_by\",\"approved_by\",\"approved_at\",\"version\",\"created_at\",\"updated_at\",\"base_amount_minor\",\"base_outstanding_minor\",\"source_credit_journal_id\",\"billing_correction_id\" FROM finance_refund_obligations) o JOIN commerce_returns r ON r.id=o.return_id JOIN (SELECT \"id\",\"company_id\",\"chart_id\",\"period_id\",\"journal_number\",\"entry_date\",\"currency\",\"fx_rate_micros\",\"source_type\",\"source_id\",\"memo\",\"status\",\"is_opening\",\"version\",\"created_by\",\"posted_by\",\"posted_at\",\"reversed_by\",\"reversed_at\",\"created_at\",\"updated_at\" FROM finance_journals) j ON j.id=o.source_credit_journal_id AND j.id=r.credit_journal_id AND j.company_id=o.company_id AND j.chart_id=o.chart_id WHERE o.id=? AND o.base_outstanding_minor=? AND j.status IN ('posted','reversed'))"],
] as const;

describe('Commerce guards and probes are native command-plan kinds', () => {
  const source = (file: string) => readFileSync(adapters(file), 'utf8');

  it('registers every exact guard literal in Rust and the TS bridge', () => {
    const plans = source('native_commerce_read_sql.rs');
    const bridge = source('native-commerce-read.ts');
    for (const [kind, wire, sql] of nativeGuardCases) {
      expect(plans).toContain(`pub const ${kind}: &str =`);
      expect(plans).toContain(`"${wire}"`);
      expect(plans).toContain(`"${sql.replaceAll('\\', '\\\\').replaceAll('"', '\\"').replaceAll('\n', '\\n')}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(bridge).toContain(`export const ${kind} = '${wire}';`);
    }
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 237);');
    expect(plans).not.toContain('assert_eq!(STATEMENTS.len(), 83);');
    expect(bridge).toContain('export function nativeCommerceGuard(');
    expect(bridge).toContain('assertionPlan(context?.db ?? db, context?.key ?? key, step, { sql: statement.sql, values: statement.values })');
  });

  it('owns the billing-correction open-return probe as a native read kind', () => {
    const plans = source('native_commerce_read_sql.rs');
    const bridge = source('native-commerce-read.ts');
    const sql = "SELECT 1 FROM commerce_returns WHERE invoice_id=? AND status IN ('requested','approved','posted')";
    expect(plans).toContain('pub const RD_BILLING_CORRECTION_EXTERNAL_CREDIT: &str =');
    expect(plans).toContain('"commerce_rd_billing_correction_external_credit"');
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('kind: RD_BILLING_CORRECTION_EXTERNAL_CREDIT,');
    expect(bridge).toContain(
      "export const RD_BILLING_CORRECTION_EXTERNAL_CREDIT = 'commerce_rd_billing_correction_external_credit';",
    );
    const refund = source('finance-refund-source.ts');
    expect(refund).not.toContain(sql);
    expect(refund).toContain(
      'nativeCommerceReadFirst<Record<string, unknown>>(RD_BILLING_CORRECTION_EXTERNAL_CREDIT, [invoiceId], db)',
    );
  });

  it('rewires every caller to the native guard and deletes the TS literals', () => {
    const commerce = source('commerce.ts');
    for (const kind of [
      'RD_GUARD_WAREHOUSE_PRODUCT_ACTIVE',
      'RD_GUARD_RETURN_LINE_REMAINING',
      'RD_GUARD_ORDER_LINE_FULFILLABLE',
      'RD_GUARD_FULFILLMENT_INVOICE_ABSENT',
      'RD_GUARD_RETURN_REQUESTED_VERSION',
      'RD_GUARD_PRODUCT_ACTIVE_VERSION',
      'RD_GUARD_PRODUCT_COMPANY_VERSION',
      'RD_GUARD_WAREHOUSE_COMPANY_BRANCH_VERSION',
    ]) {
      expect(commerce).toContain(`nativeCommerceGuard(db, facts.key, facts.guardId, ${kind}`);
    }
    const counts = source('inventory-counts-sources.ts');
    for (const kind of [
      'RD_GUARD_PRODUCT_ACTIVE_VERSION',
      'RD_GUARD_WAREHOUSE_VERSION_ACTIVE',
      'RD_GUARD_WAREHOUSE_COMPANY_ACTIVE',
    ]) {
      expect(counts).toContain(`nativeCommerceGuard(db, key, value, ${kind}`);
    }
    const transfers = source('inventory-transfers-sources.ts');
    for (const kind of ['RD_GUARD_WAREHOUSE_BRANCH_VERSION_ACTIVE', 'RD_GUARD_PRODUCT_ACTIVE_VERSION']) {
      expect(transfers).toContain(`nativeCommerceGuard(db, key, value, ${kind}`);
    }
    const production = source('production-command-sources.ts');
    expect(production.split('nativeCommerceGuard(db, key, value, RD_GUARD_PRODUCT_COMPANY_ACTIVE').length - 1).toBe(2);

    for (const text of [commerce, counts, transfers, production]) {
      expect(text).not.toContain('EXISTS(SELECT 1 FROM commerce_warehouses');
      expect(text).not.toContain('EXISTS(SELECT 1 FROM commerce_products');
      expect(text).not.toContain('EXISTS(SELECT 1 FROM commerce_order_lines');
      expect(text).not.toContain('EXISTS(SELECT 1 FROM commerce_fulfillments');
      expect(text).not.toContain('EXISTS(SELECT 1 FROM commerce_returns');
    }
    const shared = source('guarded-source-dedupe-sql.ts');
    expect(shared).not.toContain('COMMERCE_PRODUCT_ACTIVE_VERSION_GUARD_SQL');
    expect(shared).not.toContain('COMMERCE_RETURN_REQUESTED_VERSION_GUARD_SQL');
    // Retained byte-parity authority for public/native_read.rs only; the
    // executable guard call sites no longer use this constant.
    expect(shared.split('COMMERCE_PRODUCT_COMPANY_ACTIVE_GUARD_SQL').length - 1).toBe(1);
  });

  it('keeps cross-owner projections but moves fixed stock locks and rowsets native', () => {
    expect(source('commerce.ts')).toContain('COMMERCE_LOCK_RETURN_UPDATE');
    expect(source('commerce.ts')).toContain('RD_STOCK_BY_WAREHOUSE_PRODUCT');
    expect(source('commerce.ts')).not.toContain('COMMERCE_STOCK_VERSION_GUARD_SQL');
    expect(source('inventory-counts-sources.ts')).toContain('RD_COUNT_STOCK_OPTIONS');
    expect(source('inventory-counts-sources.ts')).toContain('RD_STOCK_BY_WAREHOUSE_PRODUCT');
    expect(source('inventory-transfers-sources.ts')).toContain('RD_TRANSFER_STOCK_AVAILABLE');
    expect(source('inventory-transfers-sources.ts')).toContain('RD_STOCK_BY_WAREHOUSE_PRODUCT');
    expect(source('production-command-sources.ts')).toContain('RD_PRODUCTION_STOCK_AVAILABLE');
    expect(source('production-command-sources.ts')).toContain('COMMERCE_LOCK_STOCK_WAREHOUSE_UPDATE');
  });

  it('owns the refund and flow probes as native read kinds', () => {
    const plans = source('native_commerce_read_sql.rs');
    const bridge = source('native-commerce-read.ts');
    for (const [kind, wire, sql] of [
      ['RD_SERVICE_REFUND_CASH_OWNER_SHAPE', 'commerce_rd_service_refund_cash_owner_shape', "SELECT 1 FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"return_id\",\"invoice_id\",\"party_id\",\"direction\",\"currency\",\"chart_id\",\"balance_account_id\",\"amount_minor\",\"outstanding_minor\",\"status\",\"beneficiary_name\",\"beneficiary_account\",\"approval_reason\",\"created_by\",\"approved_by\",\"approved_at\",\"version\",\"created_at\",\"updated_at\",\"base_amount_minor\",\"base_outstanding_minor\",\"source_credit_journal_id\",\"billing_correction_id\" FROM finance_refund_obligations) refund\n JOIN commerce_returns returned ON returned.id=refund.return_id AND returned.company_id=refund.company_id\n JOIN commerce_orders sale ON sale.id=returned.order_id AND sale.company_id=refund.company_id AND sale.kind='sales'\n JOIN commerce_fulfillments fulfilled ON fulfilled.id=returned.fulfillment_id AND fulfilled.order_id=sale.id\n WHERE refund.id=? AND refund.company_id=? AND refund.billing_correction_id IS NULL AND refund.direction='outgoing' AND refund.branch_id IS NULL AND refund.department_id IS NULL\n AND returned.kind='customer_return' AND returned.branch_id IS NULL AND sale.branch_id IS NULL AND sale.department_id IS NULL AND sale.warehouse_id IS NULL AND fulfilled.completion_kind='service' AND fulfilled.journal_id IS NULL\n AND NOT EXISTS(SELECT 1 FROM commerce_settings configured WHERE configured.company_id=refund.company_id)"],
      ['RD_FLOW_DEFINITIONS_READY', 'commerce_rd_flow_definitions_ready', "SELECT 1 FROM commerce_fulfillments f WHERE f.order_id=? AND f.invoice_id IS NULL AND (NOT EXISTS(SELECT 1 FROM (SELECT \"id\",\"match_id\",\"fulfillment_id\",\"captured_version\",\"active\" FROM procurement_bill_match_receipts) br WHERE br.fulfillment_id=f.id AND br.active=TRUE) OR EXISTS(SELECT 1 FROM (SELECT \"id\",\"match_id\",\"fulfillment_id\",\"captured_version\",\"active\" FROM procurement_bill_match_receipts) br JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"order_id\",\"fulfillment_id\",\"supplier_id\",\"currency\",\"chart_id\",\"clearing_account_id\",\"payable_account_id\",\"tax_account_id\",\"reference\",\"invoice_date\",\"due_date\",\"evidence\",\"expected_subtotal_minor\",\"subtotal_minor\",\"tax_minor\",\"quantity_matches\",\"variance_account_id\",\"reviewed_by\",\"review_reason\",\"invoice_id\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\" FROM procurement_bill_matches) m ON m.id=br.match_id WHERE br.fulfillment_id=f.id AND br.active=TRUE AND m.status='approved')) LIMIT 1"],
      ['RD_FLOW_DEFINITIONS_STOCK_GL', 'commerce_rd_flow_definitions_stock_gl', "SELECT 1 FROM commerce_fulfillments f JOIN (SELECT \"id\",\"company_id\",\"chart_id\",\"period_id\",\"journal_number\",\"entry_date\",\"currency\",\"fx_rate_micros\",\"source_type\",\"source_id\",\"memo\",\"status\",\"is_opening\",\"version\",\"created_by\",\"posted_by\",\"posted_at\",\"reversed_by\",\"reversed_at\",\"created_at\",\"updated_at\" FROM finance_journals) j ON j.id=f.journal_id WHERE f.order_id=? AND j.status IN ('draft','in_review') LIMIT 1"],
      ['RD_FLOW_PARENT', 'commerce_rd_flow_parent', "SELECT f.order_id FROM commerce_fulfillments f JOIN (SELECT \"id\",\"company_id\",\"chart_id\",\"period_id\",\"journal_number\",\"entry_date\",\"currency\",\"fx_rate_micros\",\"source_type\",\"source_id\",\"memo\",\"status\",\"is_opening\",\"version\",\"created_by\",\"posted_by\",\"posted_at\",\"reversed_by\",\"reversed_at\",\"created_at\",\"updated_at\" FROM finance_journals) j ON j.id=f.journal_id WHERE j.id=? AND j.company_id=?"],
    ] as const) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql.replaceAll('\\', '\\\\').replaceAll('"', '\\"').replaceAll('\n', '\\n')}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(bridge).toContain(`export const ${kind} = '${wire}';`);
    }
    expect(source('workflow-flow-routing-facts.ts')).toContain('RD_FLOW_PARENT');
  });
});

/** r32: fixed owner-local order/return/Sales-service source witnesses move
 * behind native command-plan reads and guards; every exact literal, bind order
 * and transaction shape stays byte-identical. */
const nativeSourceCases = [
  ['RD_ORDER_ATTACHMENT_PURCHASE', 'commerce_rd_order_attachment_purchase', "SELECT company_id,branch_id,department_id,version,state FROM commerce_orders WHERE id=? AND company_id=? AND kind='purchase'", 2],
  ['RD_ORDER_ATTACHMENT_QUOTE_SALES', 'commerce_rd_order_attachment_quote_sales', "SELECT company_id,branch_id,department_id,version FROM commerce_orders WHERE id=? AND company_id=? AND kind IN ('quote','sales')", 2],
  ['RD_POLICY_SALES_DELIVERY', 'commerce_rd_policy_sales_delivery', "SELECT company_id,branch_id,department_id,version FROM commerce_orders WHERE id=? AND company_id=? AND kind='sales'", 2],
  ['RD_POLICY_PURCHASE_ORDER', 'commerce_rd_policy_purchase_order', "SELECT company_id,branch_id,department_id,version FROM commerce_orders WHERE id=? AND company_id=? AND kind='purchase'", 2],
  ['RD_FULFILLMENT_CURRENT', 'commerce_rd_fulfillment_current', 'SELECT 1 FROM commerce_fulfillments WHERE id=? AND order_id=? AND version=?', 3],
  ['RD_RETURN_STOCK_LINES', 'commerce_rd_return_stock_lines', "SELECT 1 FROM commerce_return_lines r JOIN commerce_fulfillment_lines f ON f.id=r.fulfillment_line_id JOIN commerce_order_lines l ON l.id=f.order_line_id WHERE r.return_id=? AND l.item_type!='service' LIMIT 1", 1],
  ['RD_RETURN_VERSION_BY_COMPANY', 'commerce_rd_return_version_by_company', 'SELECT version FROM commerce_returns WHERE id=? AND company_id=?', 2],
  ['RD_ORDER_STATE_VERSION', 'commerce_rd_order_state_version', 'SELECT state,version FROM commerce_orders WHERE company_id=? AND id=?', 2],
  ['RD_PRODUCT_SOURCE_IMAGE', 'commerce_rd_product_source_image', 'SELECT to_jsonb(p)::text source FROM commerce_products p WHERE id=? AND company_id=?', 2],
  ['RD_PRODUCT_CREATE_RECEIPT', 'commerce_rd_product_create_receipt', "SELECT to_jsonb(r)::text source FROM command_receipts r WHERE command_id=? AND operation='commerce.products.create' AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?", 4],
  ['RD_SERVICE_PRODUCTS', 'commerce_rd_service_products', "SELECT id,sku,name,unit,price_minor, tax_bps,status,version FROM commerce_products WHERE company_id=? AND item_type='service' AND tracking_mode='none' ORDER BY sku,id", 1],
  ['RD_GUARD_FULFILLMENT_ORDER_VERSION', 'commerce_rd_guard_fulfillment_order_version', 'EXISTS(SELECT 1 FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE f.id=? AND o.company_id=? AND f.version=?)', 3],
  ['RD_GUARD_ORDER_CONFIRMED_VERSION', 'commerce_rd_guard_order_confirmed_version', "EXISTS(SELECT 1 FROM commerce_orders WHERE id=? AND company_id=? AND version=? AND state IN ('confirmed','partially_fulfilled'))", 3],
  ['RD_GUARD_SALES_SOURCE_ORDER', 'commerce_rd_guard_sales_source_order', "EXISTS(SELECT 1 FROM commerce_orders WHERE id=? AND company_id=? AND source_id=? AND kind='sales')", 3],
  ['RD_GUARD_RETURN_CREDIT_CAPACITY', 'commerce_rd_guard_return_credit_capacity', "COALESCE((SELECT SUM(r.total_minor) FROM commerce_returns r WHERE r.invoice_id=? AND r.id<>? AND r.status IN ('approved','posted')),0)=?", 3],
  ['RD_GUARD_RETURN_VERSION', 'commerce_rd_guard_return_version', 'EXISTS(SELECT 1 FROM commerce_returns WHERE id=? AND company_id=? AND version=?)', 3],
] as const;

describe('Commerce r32 source witnesses are native command-plan kinds', () => {
  const source = (file: string) => readFileSync(adapters(file), 'utf8');

  it('registers every exact literal and bind count in Rust and the TS bridge', () => {
    const plans = source('native_commerce_read_sql.rs');
    const bridge = source('native-commerce-read.ts');
    for (const [kind, wire, sql, binds] of nativeSourceCases) {
      expect(plans).toContain(`pub const ${kind}: &str = "${wire}";`);
      expect(plans).toContain(`"${sql}"`);
      expect(plans).toContain(`kind: ${kind},`);
      expect(plans).toContain(`${binds}usize`);
      expect(bridge).toContain(`export const ${kind} = '${wire}';`);
    }
    expect(plans).toContain('fn order_attachment_return_and_service_sources_keep_their_exact_literals()');
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 237);');
  });

  it('rewires every caller and deletes the owner SQL literal', () => {
    const af = source('attachments-operational-facts.ts');
    expect(af).toContain('nativeCommerceReadFirst<TargetRow & { state: string }>(RD_ORDER_ATTACHMENT_PURCHASE,[facts.targetId,facts.companyId],db)');
    expect(af).toContain('nativeCommerceReadFirst<TargetRow>(RD_ORDER_ATTACHMENT_QUOTE_SALES,[facts.targetId,facts.companyId],db)');
    expect(af).not.toContain('commerceOrdersReadSql');

    const ap = source('attachments-policy-facts.ts');
    expect(ap).toContain('(RD_POLICY_SALES_DELIVERY,[facts.targetId,facts.companyId],db)');
    expect(ap).toContain('(RD_POLICY_PURCHASE_ORDER,[facts.targetId,facts.companyId],db)');
    expect(ap).not.toContain('commerceOrdersReadSql');

    expect(source('attachments-service-facts.ts')).toContain(
      'RD_GUARD_FULFILLMENT_ORDER_VERSION,[targetId,companyId,version]',
    );
    expect(source('ecommerce-sources.ts')).toContain(
      'nativeCommerceReadFirst<unknown>(RD_FULFILLMENT_CURRENT, [id, orderId, version], db)',
    );
    expect(source('planning-resource-sources.ts')).toContain(
      'nativeCommerceGuard(db, key, value, RD_GUARD_ORDER_CONFIRMED_VERSION, [id, companyId, version])',
    );
    expect(source('purchase-boundary.ts')).toContain(
      'nativeCommerceReadFirst<unknown>(RD_RETURN_STOCK_LINES,[command.target.id],database)',
    );
    expect(source('purchase-boundary.ts')).toContain(
      'nativeCommerceGuard(database,key,"commerce-conversion-source",RD_GUARD_SALES_SOURCE_ORDER',
    );
    expect(source('commerce-return-accounting.ts')).toContain(
      'nativeCommerceGuard(db, facts.key, facts.guardId, RD_GUARD_RETURN_CREDIT_CAPACITY, facts.values)',
    );
    expect(source('finance-tax-source-version.ts')).toContain(
      'nativeCommerceReadFirst<{version:number}>(RD_RETURN_VERSION_BY_COMPANY,[id,companyId],db)',
    );
    expect(source('finance-tax-source-version.ts')).toContain(
      'nativeCommerceGuard(db,key,label,RD_GUARD_RETURN_VERSION,[id,companyId,version])',
    );
    expect(source('workflow-purchases.ts')).toContain(
      'nativeCommerceReadFirst<{state:string;version:number}>(RD_ORDER_STATE_VERSION,[actor.companyId,id],database)',
    );
    const sales = source('sales-service-products.ts');
    expect(sales).toContain('nativeCommerceReadFirst<string>(RD_PRODUCT_SOURCE_IMAGE,[id,actor.companyId],database)');
    expect(sales).toContain('nativeCommerceReadFirst<string>(RD_PRODUCT_CREATE_RECEIPT,[key,id,actor.userId,actor.companyId],database)');
    expect(sales).toContain('nativeCommerceReadAll<{id:string;sku:string;name:string;unit:string;price_minor:number;tax_bps:number;status:\'active\'|\'archived\';version:number}>(RD_SERVICE_PRODUCTS,[actor.companyId],database)');
    for (const [kind, , sql] of nativeSourceCases) {
      for (const file of ['attachments-operational-facts.ts','attachments-policy-facts.ts','attachments-service-facts.ts','ecommerce-sources.ts','planning-resource-sources.ts','purchase-boundary.ts','commerce-return-accounting.ts','finance-tax-source-version.ts','sales-service-products.ts']) {
        expect(source(file), `${kind} literal in ${file}`).not.toContain(sql);
      }
    }
    // The workflow read is gone; only its retained FOR SHARE lock contains the
    // same column list.
    expect(source('workflow-purchases.ts')).not.toContain(
      'database.prepare("SELECT state,version FROM commerce_orders WHERE company_id=? AND id=?")',
    );
  });

  it('moves fixed caller locks native and leaves true dynamic projections', () => {
    expect(source('workflow-purchases.ts')).toContain('COMMERCE_LOCK_ORDER_STATE_SHARE');
    expect(source('planning-resource-sources.ts')).toContain('COMMERCE_LOCK_ORDER_SOURCE_SHARE');
    expect(source('commerce-goods-accounting.ts')).toContain('COMMERCE_LOCK_FULFILLMENT_UPDATE');
    expect(source('finance-refund-source.ts')).not.toContain('financeProjectionSources');
    expect(source('inventory-counts-sources.ts')).toContain('RD_COUNT_STOCK_OPTIONS');
    expect(source('production-command-sources.ts')).toContain('COMMERCE_LOCK_STOCK_WAREHOUSE_UPDATE');
    expect(source('inventory-transfers-sources.ts')).toContain('RD_TRANSFER_STOCK_AVAILABLE');
    expect(source('workflow-flow-routing-facts.ts')).toContain('RD_WORK_FULFILLMENTS_ROWS');
    expect(source('purchase-boundary.ts')).toContain('RD_PURCHASE_STOCK_LINES');
    expect(source('records-source-facts.ts')).toContain('RD_RECORD_SOURCE_ORDER');
    expect(source('attachment-purchases.ts')).toContain('RD_ATTACHMENT_WITNESS_ORDER');
  });
});

describe('native Commerce lock-plan contract', () => {
  const lockJson = readFileSync(adapters('commerce-lock-plans.json'), 'utf8');
  const lockPlans = JSON.parse(lockJson) as Record<string, string>;

  it('is a closed owner contract with the Rust-bound digest', () => {
    expect(Object.keys(lockPlans)).toHaveLength(48);
    expect(createHash('sha256').update(lockJson).digest('hex')).toBe(
      '2fec45fac606f306ec762c9433d443effaafcdcaf0d1e937ade0c5e0f7038393',
    );
    expect(readFileSync(adapters('native_commerce_lock_sql.rs'), 'utf8')).toContain(
      'pub const COMMERCE_LOCK_PLANS_JSON: &str = include_str!("commerce-lock-plans.json");',
    );
    for (const [kind, sql] of Object.entries(lockPlans)) {
      expect(kind, kind).toMatch(/^commerce_lock_[a-z0-9_]{1,100}$/);
      expect(
        sql.startsWith('LOCK TABLE ') ||
          (sql.startsWith('SELECT ') &&
            (sql.endsWith(' FOR UPDATE') || sql.endsWith(' FOR SHARE'))),
        kind,
      ).toBe(true);
      expect(sql, kind).not.toMatch(/;|INSERT |DELETE |UPDATE /);
      if (sql.startsWith('LOCK TABLE ')) expect(sql, kind).not.toContain('?');
    }
  });

  it('keeps the retired fixed statements byte-exact', () => {
    expect(lockPlans[COMMERCE_LOCK_ORDERS_WRITER]).toBe(
      'LOCK TABLE commerce_orders IN SHARE ROW EXCLUSIVE MODE',
    );
    expect(lockPlans[COMMERCE_LOCK_OWNER_SOURCES]).toBe(
      'LOCK TABLE commerce_orders,commerce_order_lines,commerce_fulfillments,commerce_fulfillment_lines,commerce_fulfillment_evidence,commerce_returns,commerce_return_lines,commerce_return_lot_allocations,commerce_return_stock_moves,commerce_goods_valuations,commerce_invoice_goods_carrying,commerce_stock,commerce_stock_moves IN SHARE ROW EXCLUSIVE MODE',
    );
    expect(lockPlans[COMMERCE_LOCK_SERVICE_REFUND_SOURCES]).toBe(
      'LOCK TABLE commerce_settings,commerce_order_lines,commerce_fulfillment_lines IN SHARE MODE',
    );
    expect(lockPlans[COMMERCE_LOCK_RETURN_UPDATE]).toBe(
      'SELECT id FROM commerce_returns WHERE id=? FOR UPDATE',
    );
    expect(lockPlans[COMMERCE_LOCK_STOCK_PRODUCT_UPDATE]).toBe(
      'SELECT product_id FROM (SELECT "warehouse_id","product_id","quantity_milli","value_minor","version" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND product_id=? FOR UPDATE',
    );
  });

  it('has one TypeScript kind constant per owner contract key', () => {
    const bridge = readFileSync(adapters('native-commerce-lock.ts'), 'utf8');
    const declared = [...bridge.matchAll(/export const COMMERCE_LOCK_[A-Z0-9_]+ = "([a-z0-9_]+)"/g)]
      .map(match => match[1])
      .sort();
    expect(declared).toEqual(Object.keys(lockPlans).sort());
    expect(new Set(declared).size).toBe(declared.length);
  });

  it('prepares the exact statement and positional binds synchronously', () => {
    const calls: Call[] = [];
    const db = database(calls);
    nativeCommerceLock(COMMERCE_LOCK_RETURN_UPDATE, db, ['return-1']);
    expect(calls).toEqual([
      { sql: 'SELECT id FROM commerce_returns WHERE id=? FOR UPDATE', values: ['return-1'], first: false },
    ]);
    const batch = nativeCommerceLockContract(COMMERCE_LOCK_ORDERS_WRITER, db);
    expect(batch).toHaveLength(1);
    expect(calls[1]).toEqual({
      sql: 'LOCK TABLE commerce_orders IN SHARE ROW EXCLUSIVE MODE',
      values: [],
      first: false,
    });
  });

  it('fails closed on unknown kinds and wrong bind counts', () => {
    const db = database([]);
    expect(() => nativeCommerceLock('SELECT 1', db)).toThrowError(/native Commerce lock plan is unavailable/);
    expect(() => nativeCommerceLock('commerce_lock_unknown', db)).toThrowError(
      /native Commerce lock plan is unavailable/,
    );
    expect(() => nativeCommerceLock(COMMERCE_LOCK_RETURN_UPDATE, db, [])).toThrowError(
      /native Commerce lock plan is unavailable/,
    );
    expect(() => nativeCommerceLock(COMMERCE_LOCK_ORDERS_WRITER, db, ['company-1'])).toThrowError(
      /native Commerce lock plan is unavailable/,
    );
  });

  it('mounts the owner lock-plan route beside the command-plan resolver', () => {
    const http = readFileSync(adapters('order_http.rs'), 'utf8');
    expect(http).toContain(
      '"/api/v1/holdings/{holding_slug}/commerce/lock-plan",\n            post(lock_plan_handler),',
    );
    expect(http).toContain('native_commerce_lock_sql::lock_plan(kind)');
    expect(http).toContain('native_commerce_lock_sql::lock_plan_bind_count(kind)');
  });

  it('has no dynamic row-lock SQL left in the TypeScript tail', () => {
    for (const file of ['attachment-purchases.ts', 'records-source-facts.ts']) {
      const text = readFileSync(adapters(file), 'utf8');
      expect(text).not.toMatch(/FOR (?:UPDATE|SHARE)/);
    }
    expect(readFileSync(adapters('attachment-purchases.ts'), 'utf8')).toContain('COMMERCE_LOCK_FULFILLMENT_SHARE');
    expect(readFileSync(adapters('records-source-facts.ts'), 'utf8')).toContain('COMMERCE_LOCK_ORDER_SHARE');
  });
});
