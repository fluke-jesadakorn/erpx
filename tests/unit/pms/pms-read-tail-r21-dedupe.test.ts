import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const dir = new URL('../../../modules/pms/server/src/', import.meta.url);
const src = (name: string) => readFile(new URL(name, dir), 'utf8');
const SHARED = 'adapters/pms-read-tail-r21-sql.ts';
const REGISTRY = 'adapters/native_read_sql.rs';
const CALL_SITES = [
  'adapters/collaboration-home-sources.ts',
  'adapters/operations-handover-facts.ts',
  'adapters/pms/home.ts',
];
const RECIPIENT = 'CROSS JOIN (SELECT ?::text user_id) recipient';

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}

describe('pms read-tail r21 parameterized recipient cross-join dedupe', () => {
  it('declares the shared SQL fragment exactly once', async () => {
    const shared = await src(SHARED);
    expect(shared.split(RECIPIENT).length - 1).toBe(1);
  });

  it('routes every source reader through the shared fragment with no inline literal', async () => {
    const home = await src('adapters/pms/home.ts');
    expect(home.split('PMS_RECIPIENT_CROSS_JOIN_SQL').length - 1).toBe(3); // import + 2 direct uses
    expect(home).not.toContain(RECIPIENT);
    // r35 inlined the two byte-identical point-reader probes behind one helper.
    const r35 = await src('adapters/pms-read-tail-r35-sql.ts');
    expect(r35.split('PMS_RECIPIENT_CROSS_JOIN_SQL').length - 1).toBe(2); // import + 1 use
    for (const file of CALL_SITES.slice(0, 2)) {
      const text = await src(file);
      expect(text.split('PMS_RECIPIENT_CROSS_JOIN_SQL').length - 1).toBe(0);
      expect(text).not.toContain(RECIPIENT);
    }
    // the probe readers retired to native guard/read kinds; the fragment stays preserved in REGISTRY
    const collab = await src('adapters/collaboration-home-sources.ts');
    expect(collab).toContain('nativePmsGuard(PMS_GUARD_COLLABORATION_SOURCE');
    const handover = await src('adapters/operations-handover-facts.ts');
    expect(handover).toContain('nativePmsReadFirst(PMS_RD_HANDOVER_SOURCE');
    expect((await src(REGISTRY)).split(RECIPIENT).length - 1).toBe(2);
  });

  it('keeps the fragment read-only and leaves distinct locking reads in the Rust lock registry', async () => {
    expect(RECIPIENT).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    const stripe = await src('adapters/pms-stripe.ts');
    expect(stripe).toContain('nativePmsLockFirst<Payment>(PMS_LOCK_STRIPE_PAYMENT_BY_ID');
    expect(stripe).not.toContain('FOR UPDATE');
    const rollout = await src('adapters/feature-availability.ts');
    expect(rollout).toContain('nativePmsLockStatement(PMS_LOCK_FEATURE_ROLLOUT');
    expect(rollout).not.toContain('FOR SHARE');
    const registry = await src(REGISTRY);
    expect(registry).toContain('SELECT * FROM pms_stripe_payments WHERE id=? FOR UPDATE');
    expect(registry).toContain('SELECT module_id FROM company_feature_rollouts WHERE company_id=? AND module_id=? FOR SHARE');
  });

  it('lowers the pms owner SELECT KPI strictly below the r20 after=477 baseline', async () => {
    let count = 0;
    for (const file of await tsFiles(dir)) count += (await readFile(file, 'utf8')).split('SELECT ').length - 1;
    expect(count).toBe(116);
    expect(count).toBeLessThan(477);
  });
});
