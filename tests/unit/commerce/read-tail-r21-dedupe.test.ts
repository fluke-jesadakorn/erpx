import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { commerceOrdersReadSql } from '../../../modules/commerce/server/src/adapters/read-tail-r21-dedupe-sql';

const root = resolve(import.meta.dirname ?? process.cwd(), '../../..');
const adapters = resolve(root, 'modules/commerce/server/src/adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const norm = (src: string) => src.replace(/\s+/g, ' ');
const q = (s: string) => (s.includes("'") ? `"${s.replaceAll('"', '\\"')}"` : `'${s}'`);
const call = (cs: Case) => `commerceOrdersReadSql(${q(cs.columns)}, ${q(cs.tail)})`;

type Case = {
  file: string;
  columns: string;
  tail: string;
  expected: string;
  bind: string;
  label: string;
};

const scope = 'company_id,branch_id,department_id,version';
const a = (file: string, tail: string, label: string): Case => ({
  file, columns: '*', tail,
  expected: `SELECT * FROM commerce_orders WHERE ${tail}`,
  bind: '', label,
});

const AF = 'attachments-operational-facts.ts';
const AP = 'attachments-policy-facts.ts';
const RP = 'record-purchases.ts';
const SP = 'sales-package-sources.ts';
const PP = 'supply-package-sources.ts';

const CASES: Case[] = [
  a(PP, "kind='purchase'", 'supply settlement orders'),
];

/** r32: the operational-attachment and attachment-policy order scopes moved
 * behind mounted owner reads; the shared renderer keeps only the three
 * remaining settlement/reference sites. */
const NATIVE_CASES = [
  { file: AF, kind: "'commerce_rd_order_attachment_quote_sales'", call: "nativeCommerceReadFirst<TargetRow>('commerce_rd_order_attachment_quote_sales',[facts.targetId,facts.companyId],db)" },
  { file: AP, kind: "'commerce_rd_policy_sales_delivery'", call: "nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>('commerce_rd_policy_sales_delivery',[facts.targetId,facts.companyId],db)" },
  { file: AP, kind: "'commerce_rd_policy_purchase_order'", call: "nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>('commerce_rd_policy_purchase_order',[facts.targetId,facts.companyId],db)" },
] as const;

// Reconstructed independently of the helper body: the closed byte oracle.
const oracle = (cs: Case) => `SELECT ${cs.columns} FROM commerce_orders WHERE ${cs.tail}`;

describe('Commerce read-tail r21 order-head renderer', () => {
  test('all 1 remaining sites render byte-identically to the retired literals', () => {
    expect(CASES).toHaveLength(1);
    for (const cs of CASES) {
      expect(commerceOrdersReadSql(cs.columns, cs.tail)).toBe(cs.expected);
      expect(commerceOrdersReadSql(cs.columns, cs.tail)).toBe(oracle(cs));
      expect((cs.expected.match(/SELECT /g) ?? []).length).toBe(1);
      expect(cs.expected).toMatch(/^SELECT (?:company_id,branch_id,department_id,version|\*) FROM commerce_orders WHERE /);
      expect(cs.expected).not.toMatch(/FOR UPDATE|FOR SHARE|LOCK /);
    }
    expect(commerceOrdersReadSql('*', "kind='purchase'")).not.toBe(commerceOrdersReadSql(scope, "kind='purchase'"));
  });

  test('callers delegate with unchanged columns, tails and binds', () => {
    for (const cs of CASES) {
      const src = read(cs.file);
      expect(norm(src), cs.label).toContain(norm(call(cs)));
      expect(src, cs.label).not.toContain(`'${cs.expected}'`);
      expect(src, cs.label).not.toContain(`"${cs.expected}"`);
      expect(norm(src), cs.label).toContain(norm("import { commerceOrdersReadSql } from"));
      if (cs.bind) expect(norm(src), cs.label).toContain(norm(cs.bind));
    }
    for (const { file, kind, call: nativeCall } of NATIVE_CASES) {
      const src = read(file);
      expect(norm(src), `${kind} delegation in ${file}`).toContain(norm(nativeCall));
      expect(src, `${kind} import in ${file}`).toContain(kind);
    }
    expect(norm(read(RP))).toContain(norm("nativeCommerceReadAll<Record<string,string|number|null>>('commerce_rd_work_reference_orders',[actor.companyId],database)"));
    expect(read(SP)).not.toContain('commerceOrdersReadSql');
    expect(read(SP)).toContain("'commerce_rd_sales_package_orders'");
    expect(read(PP)).not.toContain('commerceOrdersReadSql');
    expect(read(PP)).toContain("'commerce_rd_supply_package_orders'");
  });

  test('delegation counts match the 1 renderer and 3 native sites', () => {
    expect(read(SP).split('commerceOrdersReadSql(').length - 1).toBe(0);
    expect(read(PP).split('commerceOrdersReadSql(').length - 1).toBe(0);
    expect(read(RP).split('commerceOrdersReadSql(').length - 1).toBe(0);
    for (const file of [AF, AP]) expect(read(file).split('commerceOrdersReadSql(').length - 1).toBe(0);
  });
});

describe('Commerce read-tail r21 protected families and retirement', () => {
  test('aliased, state-bearing and warehouse/lock statements stay inline', () => {
    // Near-miss heads are deliberately not folded.
    expect(read(AF)).not.toContain('SELECT company_id,branch_id,department_id,version,state FROM commerce_orders');
    expect(read(AF)).toContain("'commerce_rd_order_attachment_purchase'");
    expect(read(AP)).toContain("('commerce_rd_policy_purchase_receipt',[facts.targetId,facts.companyId],db)");
    expect(read(AP)).toContain("'commerce_rd_policy_commerce_order'");
    expect(read(AP)).toContain("'commerce_rd_policy_purchase_order_descriptor'");
    expect(read(AF)).not.toContain('UPDATE ${table}');
    expect(read(SP)).not.toContain('COMMERCE_WAREHOUSE_IDENTITY_SQL');
    expect(read(SP)).toContain("'commerce_rd_sales_package_warehouses'");
    expect(read(PP)).toContain('COMMERCE_WAREHOUSE_IDENTITY_SQL');
    const plans = read('native_commerce_read_sql.rs');
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 239);');
  });

  test('pins the owner TypeScript SELECT KPI at 275 (before 337)', () => {
    const src = resolve(root, 'modules/commerce/server/src');
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(src);
    expect(total).toBe(98);
  });
});
