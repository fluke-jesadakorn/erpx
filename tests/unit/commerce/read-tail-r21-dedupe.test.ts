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
  a(RP, 'company_id=? ORDER BY updated_at DESC', 'purchases reference rows'),
  a(SP, "kind IN ('quote','sales')", 'sales settlement orders'),
  a(PP, "kind='purchase'", 'supply settlement orders'),
];

/** r32: the operational-attachment and attachment-policy order scopes moved
 * behind mounted owner reads; the shared renderer keeps only the three
 * remaining settlement/reference sites. */
const NATIVE_CASES = [
  { file: AF, kind: 'RD_ORDER_ATTACHMENT_QUOTE_SALES', call: 'nativeCommerceReadFirst<TargetRow>(RD_ORDER_ATTACHMENT_QUOTE_SALES,[facts.targetId,facts.companyId],db)' },
  { file: AP, kind: 'RD_POLICY_SALES_DELIVERY', call: 'nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(RD_POLICY_SALES_DELIVERY,[facts.targetId,facts.companyId],db)' },
  { file: AP, kind: 'RD_POLICY_PURCHASE_ORDER', call: 'nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(RD_POLICY_PURCHASE_ORDER,[facts.targetId,facts.companyId],db)' },
] as const;

// Reconstructed independently of the helper body: the closed byte oracle.
const oracle = (cs: Case) => `SELECT ${cs.columns} FROM commerce_orders WHERE ${cs.tail}`;

describe('Commerce read-tail r21 order-head renderer', () => {
  test('all 3 remaining sites render byte-identically to the retired literals', () => {
    expect(CASES).toHaveLength(3);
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
    // The distinct source witnesses keep their own binds; no bind was hoisted.
    expect(norm(read(RP))).toContain(norm('.bind(actor.companyId)'));
    expect(read(SP)).toContain('orders:commerceOrdersReadSql');
    expect(read(PP)).toContain('orders:commerceOrdersReadSql');
  });

  test('delegation counts match the 1 + 1 + 1 renderer and 3 native sites', () => {
    for (const file of [RP, SP, PP]) expect(read(file).split('commerceOrdersReadSql(').length - 1).toBe(1);
    for (const file of [AF, AP]) expect(read(file).split('commerceOrdersReadSql(').length - 1).toBe(0);
  });
});

describe('Commerce read-tail r21 protected families and retirement', () => {
  test('aliased, state-bearing and warehouse/lock statements stay inline', () => {
    // Near-miss heads are deliberately not folded.
    expect(read(AF)).not.toContain('SELECT company_id,branch_id,department_id,version,state FROM commerce_orders');
    expect(read(AF)).toContain('RD_ORDER_ATTACHMENT_PURCHASE');
    expect(read(AP)).toContain('(RD_POLICY_PURCHASE_RECEIPT,[facts.targetId,facts.companyId],db)');
    expect(read(AP)).toContain('FROM ${descriptor.table} WHERE id=? AND company_id=?${extra}');
    expect(read(SP)).toContain('COMMERCE_WAREHOUSE_IDENTITY_SQL');
    expect(read(PP)).toContain('COMMERCE_WAREHOUSE_IDENTITY_SQL');
    const plans = read('native_commerce_read_sql.rs');
    expect(plans).toContain('assert_eq!(STATEMENTS.len(), 112);');
  });

  test('pins the owner TypeScript SELECT KPI at 298 (before 337)', () => {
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
    expect(total).toBe(298);
  });
});
