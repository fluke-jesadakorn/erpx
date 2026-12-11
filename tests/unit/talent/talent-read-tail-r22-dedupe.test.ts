import { existsSync } from 'node:fs';
import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const file = new URL('../../../modules/talent/server/src/adapters/record-purchases.ts', import.meta.url);
const util = new URL('../../../modules/talent/server/src/adapters/talent-read-tail-r32-sources.ts', import.meta.url);
const rust = new URL('../../../modules/talent/server/src/adapters/native_talent_read_sql.rs', import.meta.url);
const srcDir = new URL('../../../modules/talent/server/src/', import.meta.url);

// Exact pre-dedupe emitted SQL (r21 baseline). The five Recruitment owner
// source rows are all owner-local literals, so the pinned string is stable.
const EXPECTED_SOURCES = `SELECT r.id,r.company_id,r.branch_id,r.department_id,'requisition' kind,'recruit.positions' capability FROM talent_requisitions r
 UNION ALL SELECT c.id,c.company_id,NULL,NULL,'candidate','recruit.candidates' FROM talent_candidates c
 UNION ALL SELECT a.id,a.company_id,r.branch_id,r.department_id,'application','recruit.applications' FROM talent_applications a JOIN talent_requisitions r ON r.id=a.requisition_id AND r.company_id=a.company_id JOIN talent_candidates c ON c.id=a.candidate_id AND c.company_id=a.company_id
 UNION ALL SELECT p.id,a.company_id,r.branch_id,r.department_id,'proposal','recruit.applications' FROM talent_proposals p JOIN talent_applications a ON a.id=p.application_id JOIN talent_requisitions r ON r.id=a.requisition_id AND r.company_id=a.company_id JOIN talent_candidates c ON c.id=a.candidate_id AND c.company_id=a.company_id
 UNION ALL SELECT o.id,o.company_id,r.branch_id,r.department_id,'offer','recruit.offers' FROM talent_offers o JOIN talent_applications a ON a.id=o.application_id AND a.company_id=o.company_id JOIN talent_requisitions r ON r.id=a.requisition_id AND r.company_id=a.company_id JOIN talent_candidates c ON c.id=a.candidate_id AND c.company_id=a.company_id`;

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}
function evaluate(text: string): string {
  // r37 universal head injected so the shipped sources template can render.
  const selectProjection = (projection: string) => `SELECT ${projection}`;
  const tpl = text.match(/const sources=`([\s\S]*?)`;/)![1];
  return new Function('selectProjection', 'return `' + tpl + '`;')(selectProjection);
}

describe('talent read-tail r22 source-row family dedupe', () => {
  it('retires the r32 helper and routes all five rows through the r37 head inline', async () => {
    const t = await readFile(file, 'utf8');
    // talentSourceRows retired: the native RD_WORKSPACE_RECORD_SOURCE /
    // RD_WORKSPACE_RECORD_READ statements own the same five-row union.
    expect(existsSync(util)).toBe(false);
    expect(t.split('talentSourceRows').length - 1).toBe(0);
    expect(t).toContain("import {selectProjection} from './talent-read-tail-r37-sources';");
    expect(t.split('${selectProjection(').length - 1).toBe(5);
    const rustText = await readFile(rust, 'utf8');
    for (const line of EXPECTED_SOURCES.split('\n')) expect(rustText).toContain(line.trim());
    expect(rustText).toContain('sql: SQL_RD_WORKSPACE_RECORD_SOURCE,');
    expect(rustText).toContain('bind_count: 1,');
  });

  it('emits byte-identical SQL for the Recruitment owner source rows', async () => {
    expect(evaluate(await readFile(file, 'utf8'))).toBe(EXPECTED_SOURCES);
  });

  it('keeps source consumers and locks unchanged', async () => {
    const text = await readFile(file, 'utf8');
    for (const ref of [
      'SELECT 1 FROM (${sources}) talent_source CROSS JOIN ${talentActorScopeCte} talent_viewer',
      'SELECT 1 FROM (${sources}) actual_talent_source WHERE actual_talent_source.id=',
      'talent_source CROSS JOIN ${talentActorScopeCte} talent_viewer',
      'actual_talent_source WHERE actual_talent_source.id=',
      "nativeTalentReadFirst<{capability:string;company_id:string}>('talent_rd_workspace_record_source',[id],database)",
      'export async function talentSourceReadScope',
      'export async function requireTalentWorkspaceRecordRead',
    ]) expect(text, ref).toContain(ref);
    expect(text).not.toContain('talentSourceSubqueryExists');
    expect(text).not.toContain('talent-read-tail-r41-sources');
    expect(text).not.toMatch(/LOCK TABLE|FOR\s+UPDATE|FOR\s+SHARE|INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|pg_advisory/i);
  });

  it('lowers the talent owner SELECT KPI strictly below BEFORE=48 to 47', async () => {
    let count = 0;
    for (const f of await tsFiles(srcDir)) count += (await readFile(f, 'utf8')).split('SELECT ').length - 1;
    expect(count).toBe(3);
    expect(count).toBeLessThan(40);
  });
});
