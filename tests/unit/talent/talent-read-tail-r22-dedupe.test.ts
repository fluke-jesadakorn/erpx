import { existsSync } from 'node:fs';
import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const file = new URL('../../../modules/records/server/src/adapters/records.ts', import.meta.url);
const util = new URL('../../../modules/talent/server/src/adapters/talent-read-tail-r32-sources.ts', import.meta.url);
const rust = new URL('../../../modules/talent/server/src/adapters/native_talent_read_sql.rs', import.meta.url);
const recordsRust = new URL('../../../modules/records/server/src/adapters/talent_record_scope.rs', import.meta.url);
const srcDir = new URL('../../../modules/talent/server/src/', import.meta.url);

// Exact pre-dedupe emitted SQL (r21 baseline). The five Recruitment owner
// source rows are all owner-local literals, so the pinned string is stable.
// The TS `sources` template is deleted: the union is now owned byte-identical
// by the Records native fragment (`TALENT_SOURCES_SQL`) and wrapped by the
// Talent-native `RD_WORKSPACE_RECORD_SOURCE` point read.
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
// The TS `sources` template and its `evaluate` rendering are deleted:
// no TS fragment remains to render (see r28 precedent).

describe('talent read-tail r22 source-row family dedupe', () => {
  it('retires the r32 helper and the TS sources template; native kinds own all five rows', async () => {
    const t = await readFile(file, 'utf8');
    // talentSourceRows and the TS sources template retired: the native
    // RD_WORKSPACE_RECORD_SOURCE statement and the Records native fragment
    // own the same five-row union.
    expect(existsSync(util)).toBe(false);
    expect(t.split('talentSourceRows').length - 1).toBe(0);
    expect(t.split('${selectProjection(').length - 1).toBe(0);
    expect(t).not.toContain("from './talent-read-tail-r37-sources'");
    expect(t).not.toContain('const sources=');
    expect(t).not.toContain('FROM talent_requisitions');
    const rustText = await readFile(rust, 'utf8');
    for (const line of EXPECTED_SOURCES.split('\n')) expect(rustText).toContain(line.trim());
    expect(rustText).toContain('sql: SQL_RD_WORKSPACE_RECORD_SOURCE,');
    expect(rustText).toContain('bind_count: 1,');
  });

  it('keeps the five-row union byte-identical in the Records native fragment', async () => {
    const t = await readFile(file, 'utf8');
    expect(t.split('const sources=').length - 1).toBe(0);
    const recordsText = await readFile(recordsRust, 'utf8');
    expect(recordsText).toContain(`const TALENT_SOURCES_SQL: &str = r#"${EXPECTED_SOURCES}"#;`);
    const rustText = await readFile(rust, 'utf8');
    for (const line of EXPECTED_SOURCES.split('\n')) expect(rustText).toContain(line.trim());
  });

  it('keeps source consumers and locks unchanged', async () => {
    const text = await readFile(file, 'utf8');
    for (const ref of [
      'nativeRecordsReadFirst<{ capability: string; company_id: string }>(RECORDS_RD_TALENT_WORKSPACE_RECORD_SOURCE, [id], actor.companyId, database)',
      'async function requireTalentWorkspaceRecordRead(database: SqlDatabase, actor: WorkContext, moduleId: string, id: string)',
      'await requireTalentWorkspaceRecordRead(database,actor,moduleId,id);',
    ]) expect(text, ref).toContain(ref);
    expect(existsSync(new URL('../../../modules/talent/server/src/adapters/record-purchases.ts', import.meta.url))).toBe(false);
    // The list-scope export and its TS SQL fragments are deleted; the
    // Records/Collaboration consumers resolve the native fragment kinds.
    expect(text.split('talentSourceReadScope').length - 1).toBe(0);
    expect(text).not.toContain('export async function talentSourceReadScope');
    expect(text).not.toContain('SELECT 1 FROM (${sources}) talent_source CROSS JOIN ${talentActorScopeCte} talent_viewer');
    expect(text).not.toContain('SELECT 1 FROM (${sources}) actual_talent_source WHERE actual_talent_source.id=');
    expect(text).not.toContain('talent_source CROSS JOIN ${talentActorScopeCte} talent_viewer');
    expect(text).not.toContain('actual_talent_source WHERE actual_talent_source.id=');
    expect(text).not.toContain('currentSource');
    expect(text).not.toContain('talentSourceSubqueryExists');
    expect(text).not.toContain('talent-read-tail-r41-sources');
    expect(text).not.toMatch(/LOCK TABLE|FOR\s+UPDATE|FOR\s+SHARE|INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|pg_advisory/i);
  });

  it('re-pins the talent owner SELECT KPI to the current count 0', async () => {
    let count = 0;
    for (const f of await tsFiles(srcDir)) count += (await readFile(f, 'utf8')).split('SELECT ').length - 1;
    expect(count).toBe(0);
    expect(count).toBeLessThan(40);
  });
});
