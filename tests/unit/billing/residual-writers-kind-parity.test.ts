import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

const src = (rs: string) => readFile(new URL(`../../../modules/billing/server/src/${rs}`, import.meta.url), 'utf8');

async function tsFiles(): Promise<string[]> {
  const found: string[] = [];
  const walk = async (path: string) => {
    for (const entry of await readdir(new URL(`../../../modules/billing/server/src/${path}`, import.meta.url), { withFileTypes: true })) {
      const child = `${path}${entry.name}`;
      if (entry.isDirectory()) await walk(`${child}/`);
      else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(child);
    }
  };
  await walk('');
  return found;
}

/** Top-level element count of a TS array literal body (strings stripped first). */
function countValues(body: string): number {
  const stripped = body
    .replace(/'(?:\\.|[^'\\])*'/g, "''")
    .replace(/"(?:\\.|[^"\\])*"/g, '""')
    .replace(/`(?:\\.|[^`\\])*`/g, '``');
  if (!stripped.trim()) return 0;
  let depth = 0;
  let commas = 0;
  for (const ch of stripped) {
    if (ch === '(' || ch === '[' || ch === '{') depth++;
    else if (ch === ')' || ch === ']' || ch === '}') depth--;
    else if (ch === ',' && depth === 0) commas++;
  }
  return commas + 1;
}

function placeholders(sql: string): number {
  const dollars = [...sql.matchAll(/\$(\d+)/g)].map((m) => Number(m[1]));
  if (dollars.length) return Math.max(...dollars);
  return (sql.match(/\?/g) ?? []).length;
}

/** Owner kind -> SQL text, from the domain const registry + adapter arms. */
async function ownerSql(): Promise<{ kinds: Set<string>; sqlByKind: Map<string, string> }> {
  const domain = await src('domain/billing_owner_write.rs');
  const adapter = await src('adapters/billing_owner_write.rs');
  const nameByKind = new Map<string, string>();
  for (const m of domain.matchAll(/pub const ([A-Z_]+): &str = "([^"]+)"/g)) nameByKind.set(m[2], m[1]);
  const listed = new Set<string>();
  const listBlock = domain.match(/OWNER_WRITE_KINDS: &\[&str\] = &\[([\s\S]*?)\];/)?.[1] ?? '';
  for (const name of listBlock.matchAll(/([A-Z_]+),/g)) {
    const kind = [...nameByKind].find(([, n]) => n === name[1])?.[0];
    if (kind) listed.add(kind);
  }
  const constSql = new Map<string, string>();
  for (const m of adapter.matchAll(/const ([A-Z_]+): &str = r####"([\s\S]*?)"####;/g)) constSql.set(m[1], m[2]);
  const sqlByKind = new Map<string, string>();
  for (const m of adapter.matchAll(/([A-Z_]+) => r####"([\s\S]*?)"####/g)) {
    const kind = [...nameByKind].find(([, n]) => n === m[1])?.[0];
    if (kind) sqlByKind.set(kind, m[2]);
  }
  for (const m of adapter.matchAll(/([A-Z_]+) => ([A-Z_]+_SQL),/g)) {
    const kind = [...nameByKind].find(([, n]) => n === m[1])?.[0];
    const sql = constSql.get(m[2]);
    if (kind && sql) sqlByKind.set(kind, sql);
  }
  return { kinds: listed, sqlByKind };
}

describe('billing residual writers: TS owner kinds parity with the Rust allow-list', () => {
  it('routes every nativeBillingOwnerQuery/Bind kind through a registered Rust kind with matching arity', async () => {
    const { kinds, sqlByKind } = await ownerSql();
    expect(kinds.size).toBeGreaterThan(0);
    const calls: { kind: string; arity: number; file: string }[] = [];
    for (const file of await tsFiles()) {
      const text = await src(file);
      for (const m of text.matchAll(/nativeBillingOwner(?:Query|Bind)\([^,]+,\s*(?:'([^']+)'|"([^"]+)")\s*,\s*\[([\s\S]*?)\]\s*[,)]/g)) {
        calls.push({ kind: m[1] ?? m[2]!, arity: countValues(m[3]!), file });
      }
    }
    expect(calls.length).toBeGreaterThan(100);
    for (const call of calls) {
      expect(kinds.has(call.kind), `${call.kind} in ${call.file}`).toBe(true);
      const sql = sqlByKind.get(call.kind);
      expect(sql, `${call.kind} has owner SQL`).toBeDefined();
      expect(placeholders(sql!), `${call.kind} arity in ${call.file}`).toBe(call.arity);
    }
  });

  it('binds the executive metric kinds with the retired value order', async () => {
    const { kinds, sqlByKind } = await ownerSql();
    const projections = await src('adapters/executive-metric-projections.ts');
    const metricKinds = [...projections.matchAll(/'(billing_rd_exec_metric_[a-z_]+)'/g)].map((m) => m[1]!);
    expect(new Set(metricKinds).size).toBe(6);
    for (const kind of new Set(metricKinds)) {
      expect(kinds.has(kind), kind).toBe(true);
      const sql = sqlByKind.get(kind);
      expect(sql, `${kind} has owner SQL`).toBeDefined();
    }
    expect(projections).toContain('nativeBillingOwnerStatement(kind, values)');
    // Per-branch bind arity must match the SQL placeholder count, parsed from
    // the actual `values = [...]` assignments (not derived from the kind name):
    // active-subscriptions binds [holdingId, now, now, holdingId, now] (5);
    // overdue-invoices binds [holdingId, from, to+1d, now] (4).
    const binds = [...projections.matchAll(/values = \[([\s\S]*?)\];/g)].map((m) => countValues(m[1]!));
    expect(binds).toEqual([5, 4]);
    // Every breakdown branch of each metric shares its metric's bind arity.
    for (const suffix of ['status', 'plan', 'default']) {
      expect(placeholders(sqlByKind.get(`billing_rd_exec_metric_active_subscriptions_${suffix}`)!), suffix).toBe(binds[0]);
    }
    for (const suffix of ['month', 'status', 'default']) {
      expect(placeholders(sqlByKind.get(`billing_rd_exec_metric_overdue_invoices_${suffix}`)!), suffix).toBe(binds[1]);
    }
  });

  it('binds the beta-billing first() kinds with matching arity', async () => {
    const { kinds, sqlByKind } = await ownerSql();
    const beta = await src('adapters/beta-billing.ts');
    // `first(kind, values)` forwards to nativeBillingOwnerBind(db, kind, values),
    // so its literal kinds must satisfy the same registry + arity contract.
    const calls = [...beta.matchAll(/first(?:<[\s\S]*?>)?\('([^']+)',\s*\[([\s\S]*?)\]\s*\)/g)]
      .map((m) => ({ kind: m[1]!, arity: countValues(m[2]!) }));
    expect(calls.map((c) => c.kind).sort()).toEqual(['beta_customer', 'beta_inbox_state', 'beta_legacy_customer']);
    for (const call of calls) {
      expect(kinds.has(call.kind), call.kind).toBe(true);
      const sql = sqlByKind.get(call.kind);
      expect(sql, `${call.kind} has owner SQL`).toBeDefined();
      expect(placeholders(sql!), `${call.kind} arity`).toBe(call.arity);
    }
  });

  it('pins the approved-target-period read to its lowercase Rust kind', async () => {
    const billing = await src('adapters/billing.ts');
    expect(billing).toContain("approvedTargetPeriod:(value0,value1)=>nativeBillingOwnerQuery(c, 'approved_rated_period', [value0,value1])");
    expect(billing).not.toContain("'APPROVED_RATED_PERIOD'");
    const { sqlByKind } = await ownerSql();
    expect(sqlByKind.get('approved_rated_period')).toBe(
      "SELECT 1 FROM billing_target_rated_periods WHERE holding_id=$1 AND month=$2 AND state='approved'",
    );
  });

  // The TS writers for these kinds were already cut to native owner commands
  // (target provider/evidence commands, retry job, forecast read); the
  // owner-write kind duplicates were dead registry entries with no TS or
  // Rust transport caller. Retirement removes them fail-closed.
  const retiredKinds: [string, string][] = [
    ['available_evidence', 'AVAILABLE_EVIDENCE'],
    ['billing_rd_successful_platform_meter', 'BILLING_RD_SUCCESSFUL_PLATFORM_METER'],
    ['forecast_current_price', 'FORECAST_CURRENT_PRICE'],
    ['forecast_future_price', 'FORECAST_FUTURE_PRICE'],
    ['forecast_retained_storage_totals', 'FORECAST_RETAINED_STORAGE_TOTALS'],
    ['record_capacity_review', 'RECORD_CAPACITY_REVIEW'],
    ['record_operating_cost', 'RECORD_OPERATING_COST'],
    ['record_provider_cost', 'RECORD_PROVIDER_COST'],
    ['record_provider_statement', 'RECORD_PROVIDER_STATEMENT'],
    ['record_rollout_approval', 'RECORD_ROLLOUT_APPROVAL'],
    ['record_target_extra', 'RECORD_TARGET_EXTRA'],
    ['retry_job', 'RETRY_JOB'],
    ['retry_legacy_event', 'RETRY_LEGACY_EVENT'],
  ];

  it('registers no dead owner kind: every allow-listed kind is TS-called', async () => {
    const { kinds, sqlByKind } = await ownerSql();
    for (const kind of kinds) expect(sqlByKind.get(kind), `${kind} has owner SQL`).toBeDefined();
    const called = new Set<string>();
    for (const file of await tsFiles()) {
      const text = await src(file);
      for (const m of text.matchAll(/nativeBillingOwner(?:Query|Bind)\([^,]+,\s*(?:'([^']+)'|"([^"]+)")/g)) {
        called.add(m[1] ?? m[2]!);
      }
    }
    // Variable dispatch: executive metrics pass `kind` through
    // nativeBillingOwnerStatement; beta-billing passes it through first().
    const projections = await src('adapters/executive-metric-projections.ts');
    for (const m of projections.matchAll(/'(billing_rd_exec_metric_[a-z_]+)'/g)) called.add(m[1]!);
    const beta = await src('adapters/beta-billing.ts');
    for (const m of beta.matchAll(/first(?:<[\s\S]*?>)?\('([^']+)'/g)) called.add(m[1]!);
    // Pass-2: the TS app-finance wrapper was retired (no prod importer); the
    // kind and SQL stay Rust-owned and are pinned in the finance read-tail test.
    // The scan kinds likewise stay Rust-owned: the native scan backend owns
    // the drain since the TypeScript drain retired.
    const rustOnlyKinds = new Set(['app_finance_projection', 'scan_claim', 'scan_clean_attempt', 'scan_clean_event', 'scan_clean_evidence', 'scan_error_attempt', 'scan_error_event', 'scan_error_evidence', 'scan_infected_attempt', 'scan_infected_event', 'scan_infected_evidence', 'scan_mark_scanning', 'scan_retry_attempt', 'scan_source']);
    expect([...kinds].filter((kind) => !rustOnlyKinds.has(kind)).sort(), 'registered but never TS-called').toEqual([...called].sort());
  });

  it('retires the native-command-owned kinds from the owner registry', async () => {
    const domain = await src('domain/billing_owner_write.rs');
    const adapter = await src('adapters/billing_owner_write.rs');
    for (const [kind, constant] of retiredKinds) {
      expect(domain, kind).not.toContain(`"${kind}"`);
      // Exact definitions, not substring: live JOBS_RETRY_LEGACY_EVENT
      // contains the retired RETRY_LEGACY_EVENT name.
      expect(domain, constant).not.toContain(`pub const ${constant}:`);
      expect(adapter, constant).not.toContain(`        ${constant} =>`);
    }
    // No TS caller may resurrect a retired kind. Exact-quoted: the live
    // 'jobs_retry_legacy_event' contains the retired 'retry_legacy_event'.
    for (const file of await tsFiles()) {
      const text = await src(file);
      for (const [kind] of retiredKinds) {
        expect(text, `${kind} in ${file}`).not.toContain(`'${kind}'`);
        expect(text, `${kind} in ${file}`).not.toContain(`"${kind}"`);
      }
    }
    // The native owner commands that superseded the dead kinds still own
    // the same tables and predicates.
    const provider = await src('adapters/target_provider_command.rs');
    expect(provider).toContain('INSERT INTO billing_target_provider_costs');
    expect(provider).toContain('INSERT INTO billing_target_statements');
    expect(provider).toContain("request_status='succeeded'");
    expect(provider).toContain("source_state='available'");
    const evidence = await src('adapters/target_evidence_command.rs');
    expect(evidence).toContain('INSERT INTO billing_target_operating_costs');
    expect(evidence).toContain('INSERT INTO billing_target_capacity_reviews');
    expect(evidence).toContain('INSERT INTO billing_target_extras');
    expect(evidence).toContain('INSERT INTO billing_target_rollout_approvals');
    const retry = await src('adapters/retry_job.rs');
    expect(retry).toContain("UPDATE billing_jobs SET state='pending',next_at=$2 WHERE id=$1");
    expect(retry).toContain('UPDATE stripe_inbox SET next_at=$2 WHERE id=$1');
    const forecast = await src('adapters/forecast_read.rs');
    expect(forecast).toContain('effective_month<=$1 ORDER BY effective_month DESC,id DESC LIMIT 1');
    expect(forecast).toContain('effective_month>$1 ORDER BY effective_month ASC,id ASC LIMIT 1');
    expect(forecast).toContain('active_original_bytes');
  });

  // The adapter-level mirrorInvoice / recordBillingEvidenceReconciliation
  // writers had zero prod consumers (only integration tests imported them);
  // the application methods and their repository owner kinds stay, reached
  // through drainBilling. The TypeScript evidence scan drain is retired:
  // the jobs sweep calls the native drain route per Holding. The two native
  // page helpers likewise had zero consumers anywhere.
  it('retires the zero-consumer adapter mirror and reconciliation writers', async () => {
    const jobsAdapter = await src('adapters/billing-jobs.ts');
    const jobsBarrel = await src('public/billing-jobs.ts');
    const attachmentsAdapter = await src('adapters/billing-attachments.ts');
    const attachmentsBarrel = await src('public/billing-attachments.ts');
    expect(jobsAdapter).not.toContain('export const mirrorInvoice=');
    expect(jobsBarrel).not.toContain('mirrorInvoice');
    expect(attachmentsAdapter).not.toContain('export const recordBillingEvidenceReconciliation=');
    expect(attachmentsBarrel).not.toContain('recordBillingEvidenceReconciliation');
    const applicationJobs = await src('application/jobs.ts');
    expect(applicationJobs).toContain('async function mirrorInvoice(');
    expect(jobsAdapter).toContain("'mirror_invoice_state'");
    expect(attachmentsAdapter).toContain("'reconciliation_run'");
    expect(attachmentsAdapter).not.toContain('export const drainBillingEvidenceScans');
    expect(attachmentsAdapter).toContain('nativeDrainBillingEvidenceScans');
    const evidenceApplication = await src('application/evidence.ts');
    expect(evidenceApplication).not.toContain('drainBillingEvidenceScans');
    const nativePage = await src('public/native-billing-page.ts');
    expect(nativePage).not.toContain('nativeBillingHoldingId');
    expect(nativePage).not.toContain('nativeBillingOwnedFailure');
  });
});
