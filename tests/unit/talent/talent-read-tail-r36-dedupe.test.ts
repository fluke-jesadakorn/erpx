import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const util = new URL('../../../modules/talent/server/src/adapters/talent-read-tail-r36-sources.ts', import.meta.url);
const purchases = new URL('../../../modules/talent/server/src/adapters/purchases.ts', import.meta.url);
const records = new URL('../../../modules/talent/server/src/adapters/record-purchases.ts', import.meta.url);
const srcDir = new URL('../../../modules/talent/server/src/', import.meta.url);

// Exact pre-dedupe emitted SQL (r35 baseline, BEFORE=45). Only the row source
// and predicate are parameterized; the shared `SELECT 1 FROM ... WHERE ...`
// head keeps both emitted reads byte-identical to the former inline copies.
const COMMAND_RECEIPT = `SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?`;
const SCOPE = '__SCOPE__';
const WORKSPACE_RECORD = `SELECT 1 FROM workspace_records WHERE module_id='talent' AND id=? AND ${SCOPE}`;

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}
function evaluate(text: string): (source: string, predicate: string) => string {
  const helper = text.match(/export const talentExistsSelect = [\s\S]*?;\n/)![0]
    .replace('export const', 'const').replace(/:\s*string/g, '');
  return new Function(`${helper}\nreturn talentExistsSelect;`)();
}

describe('talent read-tail r36 standalone existence-read head family dedupe', () => {
  it('retains the shared head once while the last workspace-record guard is native', async () => {
    const [u, p, r] = await Promise.all([util, purchases, records].map(f => readFile(f, 'utf8')));
    expect(u.split('export const talentExistsSelect =').length - 1).toBe(1);
    expect(u.split('SELECT 1 FROM').length - 1).toBe(1);
    expect(p.split('talentExistsSelect(').length - 1).toBe(0);
    expect(r.split('talentExistsSelect').length - 1).toBe(0);
    expect(r).toContain("'talent_rd_workspace_record_read'");
    expect(r).toContain("'talent_rd_workspace_record_read_unpermitted'");
    expect(r).toContain('[id,...sourceArgs(actor)]');
    expect(p).not.toContain('"SELECT 1 FROM command_receipts');
    expect(r).not.toContain('`SELECT 1 FROM workspace_records');
  });

  it('emits byte-identical SQL for both former inline reads', async () => {
    const emit = evaluate(await readFile(util, 'utf8'));
    expect(emit('command_receipts', "command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?")).toBe(COMMAND_RECEIPT);
    expect(emit('workspace_records', `module_id='talent' AND id=? AND ${SCOPE}`)).toBe(WORKSPACE_RECORD);
  });

  it('keeps native reads, binds, locks and owner-local boundary unchanged', async () => {
    const [p, r] = await Promise.all([purchases, records].map(f => readFile(f, 'utf8')));
    expect(p).toContain('"talent_rd_command_receipt",[command.key,command.operation,actor.userId,actor.companyId],database');
    expect(p).toContain('nativeClearCommandAssertions(database, actor.companyId, key)');
    expect(r).toContain("nativeTalentReadFirst<{capability:string;company_id:string}>('talent_rd_workspace_record_source',[id],database)");
    expect(r).toContain("nativeTalentReadFirst(permitted?'talent_rd_workspace_record_read':'talent_rd_workspace_record_read_unpermitted',[id,...sourceArgs(actor)],database)");
    // The owner source table lock is a native kind on async paths; the
    // synchronous People Payroll lease returns the same kind as a deferred
    // descriptor (sync signature and lock order unchanged).
    expect(p).toContain('"talent_rd_owner_source_locks"');
    expect(p).not.toContain('database.prepare("LOCK TABLE talent_requisitions');
    expect(p).toContain('nativeTalentStatement(database,"talent_rd_owner_source_locks",[])');
    expect(r).not.toContain('LOCK TABLE');
    for (const text of [p, r]) expect(text).not.toMatch(/FOR\s+UPDATE|FOR\s+SHARE|INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|pg_advisory/i);
  });

  it('lowers the talent owner SELECT KPI strictly below BEFORE=45', async () => {
    let count = 0;
    for (const f of await tsFiles(srcDir)) count += (await readFile(f, 'utf8')).split('SELECT ').length - 1;
    expect(count).toBe(5);
    expect(count).toBeLessThan(40);
  });
});
