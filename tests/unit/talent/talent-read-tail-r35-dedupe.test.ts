import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const file = new URL('../../../modules/talent/server/src/adapters/talent.ts', import.meta.url);
const registry = new URL('../../../modules/talent/server/src/adapters/native_talent_read_sql.rs', import.meta.url);
const srcDir = new URL('../../../modules/talent/server/src/', import.meta.url);

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}

describe('talent read-tail r35 application-projection head family dedupe', () => {
  it('registers both application reads with the owner-eligibility projection', async () => {
    const native = await readFile(registry, 'utf8');
    for (const kind of ['talent_rd_workspace_applications', 'talent_rd_work_applications']) {
      expect(native).toContain(`pub const ${kind.replace('talent_rd_', 'RD_').toUpperCase()}: &str = "${kind}"`);
    }
    expect(native).toContain('a.*,r.job_title,c.legal_name candidate_name,CASE WHEN EXISTS(SELECT 1 FROM (SELECT \\"id\\", \\"user_id\\"');
    expect(native).toContain("'ownerEligible'");
  });

  it('routes workspace and work reads through the native transport', async () => {
    const text = await readFile(file, 'utf8');
    expect(text).toContain('nativeTalentReadAll<Row>("talent_rd_workspace_applications"');
    expect(text).toContain('nativeTalentReadAll<Row>("talent_rd_work_applications"');
    expect(text).not.toContain('applicationProjection');
    expect(text).not.toContain('ownedApps');
    expect(text).not.toContain('eligibleOwner');
    expect(text).not.toMatch(/LOCK TABLE|FOR\s+UPDATE|FOR\s+SHARE|INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|pg_advisory/i);
  });

  it('keeps native requisition and candidate reads unchanged', async () => {
    const text = await readFile(file, 'utf8');
    expect(text).toContain('nativeTalentReadAll<Row>(\'talent_rd_workspace_requisitions\'');
    expect(text).toContain('nativeTalentReadAll<Row>(\'talent_rd_workspace_candidates\'');
    expect(text).toContain('talent_rd_recruiter_references');
  });

  it('lowers the talent owner SELECT KPI strictly below BEFORE=46 to 5', async () => {
    let count = 0;
    for (const f of await tsFiles(srcDir)) count += (await readFile(f, 'utf8')).split('SELECT ').length - 1;
    expect(count).toBe(5);
    expect(count).toBeLessThan(40);
  });
});
