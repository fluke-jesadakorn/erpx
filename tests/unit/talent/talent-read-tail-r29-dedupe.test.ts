import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const file = new URL('../../../modules/talent/server/src/adapters/people-hire-handoff-facts.ts', import.meta.url);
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

describe('talent read-tail r29 assertion EXISTS guard family dedupe', () => {
  it('registers the hire-source and not-consumed guards natively', async () => {
    const native = await readFile(registry, 'utf8');
    expect(native).toContain('pub const GD_HIRE_SOURCE: &str = "talent_gd_hire_source"');
    expect(native).toContain('pub const GD_HIRE_NOT_CONSUMED: &str = "talent_gd_hire_not_consumed"');
    expect(native).toContain('condition: "EXISTS(SELECT 1 FROM talent_hire_handoffs h JOIN talent_offers o ON o.id=h.offer_id JOIN talent_candidates c ON c.id=h.candidate_id WHERE h.id=? AND h.company_id=?');
    expect(native).toContain('condition: "NOT EXISTS(SELECT 1 FROM talent_hire_consumption_receipts WHERE handoff_id=?)"');
    expect(native).toContain('bind_count: 5,');
  });

  it('routes both guards and the candidate row fence through the native transport', async () => {
    const text = await readFile(file, 'utf8');
    expect(text.split('nativeTalentGuard(').length - 1).toBe(2);
    expect(text).toContain('"talent_gd_hire_source"');
    expect(text).toContain('"talent_gd_hire_not_consumed"');
    expect(text).toContain('nativeTalentStatement(database,"talent_rd_consume_hire_candidate_lock",[candidate_id])');
    expect(text).not.toContain('existsAssertion');
    expect(text).not.toMatch(/FOR\s+SHARE|FOR\s+UPDATE|LOCK TABLE|pg_advisory/i);
  });

  it('keeps source consumers and binds unchanged', async () => {
    const text = await readFile(file, 'utf8');
    for (const ref of [
      '[id,companyId,expectedOfferVersion,expectedCandidateVersion,today]',
      'guard9(key:string,value:"hire-source"',
      'guard10(key:string,value:"hire-not-consumed"',
      '[id,companyId]',
      'nativeTalentReadFirst<Source>(\'talent_rd_hire_source_row\'',
    ]) expect(text, ref).toContain(ref);
  });

  it('lowers the talent owner SELECT KPI strictly below the recorded 50 r28 baseline to 5', async () => {
    let count = 0;
    for (const f of await tsFiles(srcDir)) count += (await readFile(f, 'utf8')).split('SELECT ').length - 1;
    expect(count).toBe(5);
    expect(count).toBeLessThan(40);
  });
});
