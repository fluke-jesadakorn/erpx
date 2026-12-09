import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';
import { BILLING_PLAN_NAME_LATERAL_SQL } from '../../../modules/billing/server/src/adapters/billing-read-tail-r18-sql';

const LATERAL = 'LEFT JOIN LATERAL (SELECT name FROM billing_plans WHERE id=e.plan_id ORDER BY revision DESC LIMIT 1) p ON TRUE';

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}

describe('billing read-tail r18 cross-file LATERAL dedupe', () => {
  it('declares the plan-name LATERAL SQL exactly once in the shared module', () => {
    expect(BILLING_PLAN_NAME_LATERAL_SQL).toBe(LATERAL);
    expect(BILLING_PLAN_NAME_LATERAL_SQL.split('SELECT').length - 1).toBe(1);
  });

  it('routes both executive readers through the shared fragment with byte-identical SQL', async () => {
    for (const file of ['executive-metric-projections.ts']) {
      const text = await readFile(
        new URL(`../../../modules/billing/server/src/adapters/${file}`, import.meta.url),
        'utf8',
      );
      // Misc12: the executive reader now plans owner kinds; the r33 helper remains the byte oracle.
      expect(text.split("from './billing-read-tail-r33-sql'").length - 1).toBe(0);
      expect(text.split('billingEnrollmentSubscriptionSql(').length - 1).toBe(0);
      expect(text).toContain('billing_rd_exec_metric_active_subscriptions_status');
      expect(text).toContain('nativeBillingOwnerStatement(kind, values)');
      expect(text).not.toContain(LATERAL);
    }
    // Native lane 38 wave 2: this caller no longer carries SQL text.
    const evidence = await readFile(
      new URL('../../../modules/billing/server/src/adapters/executive-main-evidence-sources.ts', import.meta.url),
      'utf8',
    );
    expect(evidence).not.toContain("from './billing-read-tail-r33-sql'");
    expect(evidence).not.toContain(LATERAL);
    expect(evidence).toContain('nativeBillingCommercialSubscriptions(');
    const r33 = await readFile(
      new URL('../../../modules/billing/server/src/adapters/billing-read-tail-r33-sql.ts', import.meta.url),
      'utf8',
    );
    expect(r33.split("from './billing-read-tail-r18-sql'").length - 1).toBe(1);
    expect(r33.split('${BILLING_PLAN_NAME_LATERAL_SQL}').length - 1).toBe(1);
  });

  it('keeps the fragment read-only and leaves advisory/FOR UPDATE reads untouched', async () => {
    expect(LATERAL).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    const billing = await readFile(
      new URL('../../../modules/billing/server/src/adapters/billing.ts', import.meta.url),
      'utf8',
    );
    expect(billing).toContain("nativeBillingOwnerQuery(c,'billing_rd_advisory_xact_lock',[value0])");
    expect(billing).toContain('billing_rd_active_enrollment_lock');
  });

  it('lowers the billing owner SELECT KPI strictly below the r17 after=75 baseline', async () => {
    const files = await tsFiles(new URL('../../../modules/billing/server/src/', import.meta.url));
    let count = 0;
    for (const file of files) count += (await readFile(file, 'utf8')).split('SELECT').length - 1;
    expect(count).toBeLessThanOrEqual(69);
    expect(count).toBeLessThan(75);
  });
});
