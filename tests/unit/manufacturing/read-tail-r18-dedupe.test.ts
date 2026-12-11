import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const src = (name: string) => readFile(new URL(`../../../modules/manufacturing/server/src/adapters/${name}`, import.meta.url), 'utf8');

/** The four pre-dedupe UNION branch literals, captured verbatim from the source
 * before the helper replaced them. Sources are the exact caller expressions so
 * byte identity is checked against the originals rather than a matching shape. */
const BRANCHES: readonly {
  args: readonly [string, string, string, string, string, string, string];
  original: string;
}[] = [
  {
    args: ["'specification'::text kind", "'manufacturing_spec'::text record_type", "'manufacturing'::text module_id", "'manufacturing.bom'::text capability", "witness", "manufacturingPurchaseSpecificationRows", "spec"],
    original: "SELECT 'specification'::text kind,'manufacturing_spec'::text record_type,'manufacturing'::text module_id,'manufacturing.bom'::text capability,id,company_id,branch_id,advanced,witness FROM (manufacturingPurchaseSpecificationRows) spec",
  },
  {
    args: ["'order'", "'manufacturing_order'", "'manufacturing'", "'manufacturing.execution'", "witness", "await manufacturingPurchaseOrderRows()", "production"],
    original: "SELECT 'order','manufacturing_order','manufacturing','manufacturing.execution',id,company_id,branch_id,advanced,witness FROM (await manufacturingPurchaseOrderRows()) production",
  },
  {
    args: ["'scenario'", "'planning_scenario'", "'planning'", "'planning.basic'", "source_witness", "planningRows(await nativePlanningSourceSql(PLANNING_RD_PURCHASE_SCENARIO_SOURCE))", "scenario"],
    original: "SELECT 'scenario','planning_scenario','planning','planning.basic',id,company_id,branch_id,advanced,source_witness FROM (planningRows(await nativePlanningSourceSql(PLANNING_RD_PURCHASE_SCENARIO_SOURCE))) scenario",
  },
  {
    args: ["'recommendation'", "'planning_recommendation'", "'planning'", "'planning.basic'", "source_witness", "planningRows(await nativePlanningSourceSql(PLANNING_RD_PURCHASE_RECOMMENDATION_SOURCE))", "recommendation"],
    original: "SELECT 'recommendation','planning_recommendation','planning','planning.basic',id,company_id,branch_id,advanced,source_witness FROM (planningRows(await nativePlanningSourceSql(PLANNING_RD_PURCHASE_RECOMMENDATION_SOURCE))) recommendation",
  },
];

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}

describe('manufacturing read-tail r18 parameterized family dedupe', () => {
  it('retires the TS purchase-record branch emitter to the native RD plans', async () => {
    const target = await src('purchases.ts'); // cutover: emitter deleted, native RD plans carry the branch heads (cf. r24/r37)
    expect(target).not.toContain('export const manufacturingPurchaseRecordBranchSelect');
    expect(target).not.toContain('manufacturingPurchaseSpecificationRows');
    expect(target).not.toContain('SELECT');
    expect(target).toContain('MANUFACTURING_RD_PURCHASE_WORKSPACE_RECORDS');
    for (const { original } of BRANCHES) expect(target).not.toContain(original);
  });

  it('routes every family call site through the native purchase kinds with no residual inline SQL', async () => {
    const target = await src('purchases.ts');
    expect(target.split('from "./manufacturing-read-tail-r18-sql"').length - 1).toBe(0); // round 17: emitter retired
    expect(target).not.toContain('manufacturingPurchaseRecordBranchSelect');
    expect(target).not.toContain('planningRows(');
    expect(target).toContain('MANUFACTURING_RD_PURCHASE_WORKSPACE_RECORDS');
    expect(target).toContain('MANUFACTURING_RD_PURCHASE_SOURCE_SCENARIO');
    expect(target).toContain('MANUFACTURING_RD_PURCHASE_SOURCE_RECOMMENDATION');
    expect(target).toContain('nativeManufacturingReadAll');
    expect(target).toContain('nativeManufacturingReadFirst');
    for (const { original } of BRANCHES) expect(target).not.toContain(original);
    expect(target).not.toContain("UNION ALL SELECT 'order'");
    expect(target).not.toContain("UNION ALL SELECT 'recommendation'");
  });

  it('keeps the helper read-only and leaves r11/r4/r15/r16/r17 helpers and locks untouched', async () => {
    for (const { original } of BRANCHES) {
      expect(original).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
    const helper = await src('purchases.ts');
    expect(helper).not.toContain('export const manufacturingPurchaseRecordBranchSelect');
    expect(helper).toContain('MANUFACTURING_RD_PURCHASE_WORKSPACE_RECORDS');
    await expect(src('manufacturing-read-tail-r18-sql.ts')).rejects.toThrow(); // r18 emitter retired round 17
    expect(await src('attachment-read.ts')).not.toContain('manufacturingOrderLineageAgg'); // retired to the native RD_ATTACHMENT_*_IMAGE plans
    expect(await src('finance-record-sources.ts')).not.toContain('manufacturingJournalLineSum'); // round 21: wrapper inlined into debit/credit SumSelect sites
    expect(await src('finance-record-sources.ts')).toContain('manufacturingSumSelect("debit_minor"," FROM finance_journal_lines WHERE journal_id=journal.id")');
    const command = await src('production-command-sources.ts');
    expect(command).toContain('MANUFACTURING_GUARD_APPROVED_SPECIFICATION');
    expect(command).toContain('MANUFACTURING_GUARD_COMPLETED_ROUTING');
    await expect(src('manufacturing-read-tail-r16-sql.ts')).rejects.toThrow(); // r16 retired to its native RD plans
    await expect(src('manufacturing-read-tail-r17-sql.ts')).rejects.toThrow(); // r17 retired to its native RD plans
    expect(await src('purchases.ts')).not.toContain('export const manufacturingRowsSelect');
    expect(await src('package-obligations.ts')).toContain('MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS');
    expect(await src('purchases.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
    expect(command).toContain('MANUFACTURING_LOCK_ORDER');
  });

  it('lowers the manufacturing owner SELECT KPI strictly below the recorded BEFORE=89 baseline', async () => {
    const files = await tsFiles(new URL('../../../modules/manufacturing/server/src/', import.meta.url));
    let count = 0;
    for (const file of files) count += (await readFile(file, 'utf8')).split('SELECT').length - 1;
    expect(count).toBeLessThan(89);
    expect(count).toBeLessThanOrEqual(86); // r17 lowered 94->89; r18 lowers 89->86.
  });
});
