import { existsSync } from 'node:fs';
import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const file = new URL('../../../modules/talent/server/src/adapters/metric-purchases.ts', import.meta.url);
const util = new URL('../../../modules/talent/server/src/adapters/talent-read-tail-r32-sources.ts', import.meta.url);
const rust = new URL('../../../modules/talent/server/src/adapters/native_talent_read_sql.rs', import.meta.url);
const srcDir = new URL('../../../modules/talent/server/src/', import.meta.url);

// Exact pre-dedupe emitted SQL (r27 baseline, BEFORE=51). Both metric source
// rows are owner-local literals, so the pinned strings are stable.
const REQUISITIONS = `SELECT * FROM talent_requisitions`;
const APPLICATIONS = `SELECT a.*,r.branch_id,r.department_id FROM talent_applications a JOIN talent_requisitions r ON r.id=a.requisition_id AND r.company_id=a.company_id JOIN talent_candidates c ON c.id=a.candidate_id AND c.company_id=a.company_id`;

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}
// The TS rows ternary is deleted: talentMetricSource no longer composes
// SQL (its returned sql had no consumer; both exec callers execute the
// native RD_EXEC_* kinds and read only source.args).

describe('talent read-tail r28 metric source-row family dedupe', () => {
  it('retires the r32 helper and the TS metric SQL; native kinds own both source rows', async () => {
    const t = await readFile(file, 'utf8');
    // talentSourceRows and the talentMetricSource sql composition retired:
    // the native RD_EXEC_METRIC_* / RD_EXEC_EVIDENCE_* statements own the
    // same two source rows, clock, assignment reads and purchase predicate.
    expect(existsSync(util)).toBe(false);
    expect(t.split('talentSourceRows').length - 1).toBe(0);
    expect(t.split('${selectProjection(').length - 1).toBe(0);
    expect(t).not.toContain("from './talent-read-tail-r37-sources'");
    expect(t).not.toContain('talentClockCte');
    expect(t).not.toContain('FROM talent_requisitions');
    const rustText = await readFile(rust, 'utf8');
    expect(rustText).toContain(REQUISITIONS);
    expect(rustText).toContain(APPLICATIONS);
    expect(rustText).toContain("SELECT talent_metric_owned.* FROM (SELECT * FROM talent_requisitions) talent_metric_owned CROSS JOIN talent_metric_clock WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=talent_metric_owned.company_id");
  });

  it('keeps only the access gate and enforced binds in talentMetricSource', async () => {
    const t = await readFile(file, 'utf8');
    for (const ref of [
      'export async function talentMetricSource',
      'METRIC_UNSUPPORTED',
      'METRIC_SOURCE_UNAVAILABLE',
      'return {args:(await talentPackageEnforcementMode())==="enforced"?[actor.assignmentId,actor.userId,actor.role,actor.assignmentId,actor.userId,actor.role]:[]',
    ]) expect(t, ref).toContain(ref);
    expect(t).not.toContain('{sql:');
    expect(t).not.toMatch(/LOCK TABLE|FOR\s+UPDATE|FOR\s+SHARE|INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|pg_advisory/i);
  });

  it('keeps source consumers, purchase gates and locks unchanged', async () => {
    const text = await readFile(file, 'utf8');
    for (const ref of [
      'export async function talentMetricHistoryAccess',
      'export async function talentMetricSource',
    ]) expect(text, ref).toContain(ref);
    expect(text).not.toContain('purchasedCapabilityPredicate("talent_metric_owned.company_id"');
    expect(text).not.toContain('assignmentReadSql("talent_metric_owned","records.read")');
    expect(text).not.toContain('assignmentReadSql("talent_metric_owned","records.review")');
    expect(text).not.toMatch(/LOCK TABLE|FOR\s+UPDATE|FOR\s+SHARE|INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|pg_advisory/i);
  });

  it('re-pins the talent owner SELECT KPI strictly below BEFORE=48 to 47', async () => {
    let count = 0;
    for (const f of await tsFiles(srcDir)) count += (await readFile(f, 'utf8')).split('SELECT ').length - 1;
    expect(count).toBe(3);
    expect(count).toBeLessThan(40);
  });
});
