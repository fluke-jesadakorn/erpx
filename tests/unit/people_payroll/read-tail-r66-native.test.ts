import { describe, expect, test, vi, beforeEach, afterEach } from 'vitest';
vi.mock('server-only', () => ({}));
const { nativeRequest } = vi.hoisted(() => ({ nativeRequest: vi.fn() }));
vi.mock('@erpx/platform-runtime-server/public/native-http', () => ({ nativeRequest }));
import { readFileSync } from 'node:fs';
import {
  PEOPLE_PAYROLL_RD_EXPENSE_DECISIONS,
  PEOPLE_PAYROLL_RD_EXPENSE_PEOPLE_OPTIONS,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSALS,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_EXISTING,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSAL_ROW,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_LEASE,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_QUEUED,
  PEOPLE_PAYROLL_RD_TECH_APPLICATIONS,
  PEOPLE_PAYROLL_RD_TECH_ACTIVE_APPLICATIONS,
  PEOPLE_PAYROLL_RD_TECH_ENGAGEMENT,
  PEOPLE_PAYROLL_RD_TECH_RESTORATION_PLACEMENT,
  PEOPLE_PAYROLL_RD_TECH_POSITION_PACKAGE,
  PEOPLE_PAYROLL_RD_TECH_PACKAGE_REVISION,
  PEOPLE_PAYROLL_RD_TECH_PERSON_IN_PROGRESS,
  PEOPLE_PAYROLL_RD_TECH_REVIEWER_IS_PERSON,
  PEOPLE_PAYROLL_RD_TECH_GRANT_USER_IS_PERSON,
  PEOPLE_PAYROLL_RD_TECH_DUE_OPERATIONS,
  PEOPLE_PAYROLL_RD_TECH_RESTORED_PLACEMENT,
  PEOPLE_PAYROLL_RD_LIFECYCLE_JOB_SAVED,
  PEOPLE_PAYROLL_RD_LIFECYCLE_COMPENSATION_EXISTS,
  PEOPLE_PAYROLL_RD_LIFECYCLE_PRIOR_POLICY,
  PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_ACTIVE,
} from '../../../modules/people-payroll/server/src/adapters/native-people-payroll-read';
import {
  expenseDecisions,
  expensePeopleOptions,
  expenseAiProposals,
  expenseAiExisting,
  expenseAiProposalRow,
  expenseAiLease,
  expenseAiQueued,
  techApplications,
  techActiveApplications,
  techEngagement,
  techRestorationPlacement,
  techPositionPackage,
  techPackageRevision,
  techPersonInProgress,
  techReviewerIsPerson,
  techGrantUserIsPerson,
  techDueOperations,
  techRestoredPlacement,
  lifecycleJobSaved,
  lifecycleCompensationExists,
  lifecyclePriorPolicy,
  lifecycleCaseActive,
} from '../../../modules/people-payroll/server/src/adapters/pp-read-tail-r66-native';

const src = (name: string) => readFileSync(
  new URL(`../../../modules/people-payroll/server/src/adapters/${name}`, import.meta.url), 'utf8',
);
const rustReads = () => src('native_read_sql.rs');
const rustGuards = () => src('native_guard_sql.rs');

// Verbatim retired literals from expenses.ts, expense-ai.ts,
// technology-provisioning-facts.ts and people-lifecycle-jobs.ts. `$n` binds
// became positional `?` binds. Byte-identity oracles only.
const DECISIONS = "SELECT d.*,COALESCE(p.legal_name,d.actor_id) actor_name FROM expense_decisions d LEFT JOIN hr_people p ON p.user_id=d.actor_id AND p.company_id=? AND p.merged_into_id IS NULL WHERE d.expense_id=? ORDER BY d.created_at DESC";
const PEOPLE = "SELECT p.id,p.legal_name,p.user_id,e.branch_id FROM hr_people p JOIN hr_engagements e ON e.id=(SELECT id FROM hr_engagements WHERE person_id=p.id AND status='active' ORDER BY start_date DESC LIMIT 1) WHERE p.company_id=? AND p.status='active' AND p.merged_into_id IS NULL AND (p.user_id=? OR ((?::text IS NULL OR e.branch_id=?) AND (?::text IS NULL OR e.department_id=?) AND ?=1)) ORDER BY p.legal_name";
const AI_PROPOSALS = "SELECT * FROM expense_ai_proposals WHERE expense_id=? AND company_id=? AND payment_draft_id IS NOT DISTINCT FROM ? ORDER BY created_at DESC LIMIT 5";
const AI_EXISTING = "SELECT id,state FROM expense_ai_proposals WHERE company_id=? AND expense_id=? AND payment_draft_id IS NOT DISTINCT FROM ? AND stage=? AND source_version=? AND evidence_digest=? AND provider_json=? AND actor_json=? ORDER BY created_at DESC LIMIT 1";
const AI_ROW = "SELECT * FROM expense_ai_proposals WHERE id=?";
const AI_LEASE = "SELECT 1 FROM expense_ai_proposals WHERE id=? AND state='running' AND lease_token=?";
const AI_QUEUED = "SELECT id FROM expense_ai_proposals WHERE (state='queued' OR (state='running' AND claim_until<?)) AND (?::text IS NULL OR expense_id=?) ORDER BY created_at LIMIT 2";
const TECH_APPLICATIONS = "SELECT ap.*,people_application_active(ap.id,?) active FROM people_applied_packages ap WHERE company_id=? ORDER BY created_at DESC";
const TECH_ACTIVE = "SELECT ap.* FROM people_applied_packages ap WHERE company_id=? AND ended_at IS NULL ORDER BY id";
const TECH_ENGAGEMENT = "SELECT e.*,p.legal_name,p.user_id,p.status person_status FROM hr_engagements e JOIN hr_people p ON p.id=e.person_id AND p.company_id=e.company_id WHERE e.id=? AND e.company_id=? AND p.merged_into_id IS NULL";
const TECH_RESTORATION = "SELECT 1 FROM people_lifecycle_cases c WHERE c.company_id=? AND c.engagement_id=? AND c.status='completed' AND c.workflow='placement' AND c.kind IN ('onboarding','transfer') AND c.effective_at>(SELECT max(effective_at) FROM people_access_cutoffs WHERE company_id=? AND person_id=? AND cancelled_at IS NULL AND restored_at IS NULL)";
const TECH_POSITION = "SELECT package_id,revision FROM people_position_packages WHERE company_id=? AND position_id=?";
const TECH_REVISION = "SELECT r.definition FROM people_package_revisions r WHERE r.company_id=? AND r.package_id=? AND r.revision=?";
const TECH_IN_PROGRESS = "SELECT 1 FROM people_provision_operations op, jsonb_array_elements(op.evidence->'plans') p WHERE op.company_id=? AND op.status IN ('queued','running','retry','pending_review') AND p->>'personId'=?";
const TECH_REVIEWER = "SELECT people_person_user(?,?,?) same";
const TECH_GRANT_USER = "SELECT people_person_user(?,?,?) ok";
const TECH_DUE = "SELECT id FROM people_provision_operations WHERE status IN ('queued','running','retry') ORDER BY created_at LIMIT 30";
const TECH_RESTORED = "SELECT 1 FROM people_lifecycle_cases WHERE company_id=? AND engagement_id=? AND status='completed' AND workflow='placement' AND kind IN ('onboarding','transfer') AND effective_at>?";
const JOB_SAVED = "SELECT review_snapshot FROM people_lifecycle_cases WHERE id=?";
const JOB_COMPENSATION = "SELECT 1 FROM hr_compensation_revisions WHERE engagement_id=? LIMIT 1";
const JOB_POLICY = "SELECT a.id,a.effective_from,a.effective_to,p.policy_key FROM leave_policy_assignments a JOIN leave_policy_versions p ON p.id=a.policy_version_id WHERE a.company_id=? AND a.engagement_id=? AND (a.effective_to IS NULL OR a.effective_to>=?) ORDER BY a.effective_from DESC LIMIT 1";
const JOB_ACTIVE = "SELECT people_case_active(?,?) ok";

const cases = [
  { name: 'expense-decisions', kind: PEOPLE_PAYROLL_RD_EXPENSE_DECISIONS, sql: DECISIONS, values: ['company', 'expense-1'], rs: 'EXPENSE_DECISIONS', run: (db: never) => expenseDecisions(db, 'company', 'expense-1') },
  { name: 'expense-people', kind: PEOPLE_PAYROLL_RD_EXPENSE_PEOPLE_OPTIONS, sql: PEOPLE, values: ['company', 'user-1', 'branch-1', 'branch-1', 'dep-1', 'dep-1', 1], rs: 'EXPENSE_PEOPLE_OPTIONS', run: (db: never) => expensePeopleOptions(db, 'company', 'user-1', 'branch-1', 'dep-1', 1) },
  { name: 'ai-proposals', kind: PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSALS, sql: AI_PROPOSALS, values: ['expense-1', 'company', 'draft-1'], rs: 'EXPENSE_AI_PROPOSALS', run: (db: never) => expenseAiProposals(db, 'expense-1', 'company', 'draft-1') },
  { name: 'ai-existing', kind: PEOPLE_PAYROLL_RD_EXPENSE_AI_EXISTING, sql: AI_EXISTING, values: ['company', 'expense-1', null, 'draft', 3, 'digest', '{}', '{}'], rs: 'EXPENSE_AI_EXISTING', run: (db: never) => expenseAiExisting(db, 'company', 'expense-1', null, 'draft', 3, 'digest', '{}', '{}') },
  { name: 'ai-row', kind: PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSAL_ROW, sql: AI_ROW, values: ['proposal-1'], rs: 'EXPENSE_AI_PROPOSAL_ROW', run: (db: never) => expenseAiProposalRow(db, 'proposal-1') },
  { name: 'ai-lease', kind: PEOPLE_PAYROLL_RD_EXPENSE_AI_LEASE, sql: AI_LEASE, values: ['proposal-1', 'lease-1'], rs: 'EXPENSE_AI_LEASE', run: (db: never) => expenseAiLease(db, 'proposal-1', 'lease-1') },
  { name: 'ai-queued', kind: PEOPLE_PAYROLL_RD_EXPENSE_AI_QUEUED, sql: AI_QUEUED, values: [1000, null, null], rs: 'EXPENSE_AI_QUEUED', run: (db: never) => expenseAiQueued(db, 1000, null) },
  { name: 'tech-applications', kind: PEOPLE_PAYROLL_RD_TECH_APPLICATIONS, sql: TECH_APPLICATIONS, values: [1000, 'company'], rs: 'TECH_APPLICATIONS', run: (db: never) => techApplications(db, 'company', 1000) },
  { name: 'tech-active-applications', kind: PEOPLE_PAYROLL_RD_TECH_ACTIVE_APPLICATIONS, sql: TECH_ACTIVE, values: ['company'], rs: 'TECH_ACTIVE_APPLICATIONS', run: (db: never) => techActiveApplications(db, 'company') },
  { name: 'tech-engagement', kind: PEOPLE_PAYROLL_RD_TECH_ENGAGEMENT, sql: TECH_ENGAGEMENT, values: ['eng-1', 'company'], rs: 'TECH_ENGAGEMENT', run: (db: never) => techEngagement(db, 'eng-1', 'company') },
  { name: 'tech-restoration', kind: PEOPLE_PAYROLL_RD_TECH_RESTORATION_PLACEMENT, sql: TECH_RESTORATION, values: ['company', 'eng-1', 'company', 'person-1'], rs: 'TECH_RESTORATION_PLACEMENT', run: (db: never) => techRestorationPlacement(db, 'company', 'eng-1', 'person-1') },
  { name: 'tech-position', kind: PEOPLE_PAYROLL_RD_TECH_POSITION_PACKAGE, sql: TECH_POSITION, values: ['company', 'position-1'], rs: 'TECH_POSITION_PACKAGE', run: (db: never) => techPositionPackage(db, 'company', 'position-1') },
  { name: 'tech-revision', kind: PEOPLE_PAYROLL_RD_TECH_PACKAGE_REVISION, sql: TECH_REVISION, values: ['company', 'package-1', 2], rs: 'TECH_PACKAGE_REVISION', run: (db: never) => techPackageRevision(db, 'company', 'package-1', 2) },
  { name: 'tech-in-progress', kind: PEOPLE_PAYROLL_RD_TECH_PERSON_IN_PROGRESS, sql: TECH_IN_PROGRESS, values: ['company', 'person-1'], rs: 'TECH_PERSON_IN_PROGRESS', run: (db: never) => techPersonInProgress(db, 'company', 'person-1') },
  { name: 'tech-reviewer', kind: PEOPLE_PAYROLL_RD_TECH_REVIEWER_IS_PERSON, sql: TECH_REVIEWER, values: ['company', 'person-1', 'user-1'], rs: 'TECH_REVIEWER_IS_PERSON', run: (db: never) => techReviewerIsPerson(db, 'company', 'person-1', 'user-1') },
  { name: 'tech-grant-user', kind: PEOPLE_PAYROLL_RD_TECH_GRANT_USER_IS_PERSON, sql: TECH_GRANT_USER, values: ['company', 'person-1', 'user-1'], rs: 'TECH_GRANT_USER_IS_PERSON', run: (db: never) => techGrantUserIsPerson(db, 'company', 'person-1', 'user-1') },
  { name: 'tech-due', kind: PEOPLE_PAYROLL_RD_TECH_DUE_OPERATIONS, sql: TECH_DUE, values: [], rs: 'TECH_DUE_OPERATIONS', run: (db: never) => techDueOperations(db) },
  { name: 'tech-restored', kind: PEOPLE_PAYROLL_RD_TECH_RESTORED_PLACEMENT, sql: TECH_RESTORED, values: ['company', 'eng-1', 500], rs: 'TECH_RESTORED_PLACEMENT', run: (db: never) => techRestoredPlacement(db, 'company', 'eng-1', 500) },
  { name: 'job-saved', kind: PEOPLE_PAYROLL_RD_LIFECYCLE_JOB_SAVED, sql: JOB_SAVED, values: ['case-1'], rs: 'LIFECYCLE_JOB_SAVED', run: (db: never) => lifecycleJobSaved(db, 'case-1') },
  { name: 'job-compensation', kind: PEOPLE_PAYROLL_RD_LIFECYCLE_COMPENSATION_EXISTS, sql: JOB_COMPENSATION, values: ['eng-1'], rs: 'LIFECYCLE_COMPENSATION_EXISTS', run: (db: never) => lifecycleCompensationExists(db, 'eng-1') },
  { name: 'job-policy', kind: PEOPLE_PAYROLL_RD_LIFECYCLE_PRIOR_POLICY, sql: JOB_POLICY, values: ['company', 'eng-1', '2026-01-01'], rs: 'LIFECYCLE_PRIOR_POLICY', run: (db: never) => lifecyclePriorPolicy(db, 'company', 'eng-1', '2026-01-01') },
  { name: 'job-active', kind: PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_ACTIVE, sql: JOB_ACTIVE, values: ['case-1', 1000], rs: 'LIFECYCLE_CASE_ACTIVE', run: (db: never) => lifecycleCaseActive(db, 'case-1', 1000) },
];

const guards = [
  { kind: 'pp_guard_expense_independent_claimant', rs: 'EXPENSE_INDEPENDENT_CLAIMANT', condition: "EXISTS(SELECT 1 FROM finance_expenses x JOIN hr_people p ON p.id=x.employee_id WHERE x.id=? AND p.user_id IS DISTINCT FROM ?)", binds: 2 },
  { kind: 'pp_guard_expense_required_inputs', rs: 'EXPENSE_REQUIRED_INPUTS', condition: "EXISTS(SELECT 1 FROM finance_expenses WHERE id=? AND length(business_purpose)>=5 AND length(receipt_reference)>=2)", binds: 1 },
  { kind: 'pp_guard_expense_unclaimed', rs: 'EXPENSE_UNCLAIMED', condition: "NOT EXISTS(SELECT 1 FROM hr_payment_batches WHERE source_type='expense' AND source_id=? AND status!='cancelled')", binds: 1 },
];

const envKey = 'ERPX_NATIVE_PEOPLE_PAYROLL_CONFIG';
const original = process.env[envKey];
beforeEach(() => {
  process.env[envKey] = JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:44993', timeoutMs: 1000,
    holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
  });
});
afterEach(() => {
  if (original === undefined) delete process.env[envKey];
  else process.env[envKey] = original;
  nativeRequest.mockReset();
});

const fakeDb = () => {
  const prepared: string[] = [];
  const bound: unknown[][] = [];
  const db = {
    prepare(sql: string) {
      prepared.push(sql);
      return {
        bind(...values: unknown[]) { bound.push(values); return this; },
        async all() { return { results: [{ ok: true }], success: true, meta: { changes: 0, duration: 0 } }; },
      };
    },
  };
  return { db, prepared, bound };
};

describe('People Payroll r66 native point reads and guards', () => {
  test('every bridge constant is an allow-listed kind, never SQL', () => {
    for (const c of cases) {
      expect(c.kind, c.name).toBe(`people_payroll_rd_${c.rs.toLowerCase()}`);
      expect(c.kind, c.name).not.toMatch(/SELECT|INSERT|UPDATE|DELETE|FOR\s+UPDATE|FOR\s+SHARE/);
    }
  });

  test('the Rust read registry plans each retired literal byte-for-byte with exact binds', () => {
    const registry = rustReads();
    for (const c of cases) {
      expect(c.sql.match(/\?/g) ?? [], c.name).toHaveLength(c.values.length);
      expect(registry, c.name + ' kind').toContain(`"${c.kind}"`);
      expect(registry, c.name + ' literal').toContain(`const SQL_${c.rs}: &str = ${JSON.stringify(c.sql)};`);
      const start = registry.indexOf(`const READ_${c.rs}: NativeReadStatement`);
      expect(start, c.name + ' statement').toBeGreaterThan(-1);
      expect(registry.slice(start, start + 420), c.name + ' bind count').toContain(`bind_count: ${c.values.length},`);
      expect(registry, c.name + ' registry entry').toContain(`READ_${c.rs},`);
    }
    expect(registry).toContain('assert_eq!(READS.len(), 207);');
  });

  test('the Rust guard registry owns each retired condition and bind arity', () => {
    const registry = rustGuards();
    for (const g of guards) {
      expect(registry, g.rs).toContain(`const PP_GUARD_${g.rs}: &str = "${g.kind}";`);
      expect(registry, g.rs).toContain(`condition: ${JSON.stringify(g.condition)}`);
      const start = registry.indexOf(`kind: PP_GUARD_${g.rs}`);
      expect(start, g.rs).toBeGreaterThan(-1);
      expect(registry.slice(start, start + 500), g.rs).toContain(`bind_count: ${g.binds},`);
    }
    expect(registry).toContain('assert_eq!(GUARDS.len(), 87);');
    expect(registry).toContain('NativeGuardStatement');
  });

  test('each wrapper sends its exact kind and binds and runs the planned statement on the caller unit', async () => {
    for (const c of cases) {
      const bodies: { kind: string; values: unknown[] }[] = [];
      nativeRequest.mockImplementationOnce(async (_url: URL, init: RequestInit) => {
        const body = JSON.parse(String(init.body)) as { kind: string; values: unknown[] };
        bodies.push({ kind: body.kind, values: body.values });
        return new Response(JSON.stringify({
          data: { statements: [{ sql: c.sql, values: body.values }] },
        }), { status: 200, headers: { 'content-type': 'application/json' } });
      });
      const { db, prepared, bound } = fakeDb();
      await c.run(db as never);

      expect(bodies, c.name).toEqual([{ kind: c.kind, values: c.values }]);
      expect(bound, c.name + ' caller binds').toEqual([c.values]);
      expect(prepared, c.name + ' planned literal').toEqual([c.sql]);
      const [url, init] = nativeRequest.mock.calls.at(-1) as unknown as [URL, { headers: Record<string, string> }];
      expect(url.toString()).toBe('http://127.0.0.1:44993/api/v1/holdings/acme/people-payroll/command-plan');
      expect(init.headers.origin).toBe('https://acme.example.com');
      expect(init.headers['x-erpx-context-company']).toBe('company');
    }
  });

  test('the expense callers keep no retired SQL and route their fixed guards natively', () => {
    const expenses = src('expenses.ts');
    for (const literal of [DECISIONS, PEOPLE]) expect(expenses, literal.slice(0, 40)).not.toContain(literal);
    expect(expenses).toContain("import { expenseDecisions, expensePeopleOptions } from './pp-read-tail-r66-native';");
    expect(expenses).toContain('expenseDecisions<ExpenseRow>(write, actor.companyId, id)');
    expect(expenses).toContain('expensePeopleOptions<ExpenseRow>(write, actor.companyId, actor.userId');
    expect(expenses).toContain('pp_guard_expense_independent_claimant');
    expect(expenses).toContain('pp_guard_expense_required_inputs');
    expect(expenses).toContain('"pp_guard_expense_unclaimed"');
    expect(expenses).not.toContain('PP_RD24_UNCLAIMED_EXPENSE_GUARD');
    expect(expenses).toContain('nativePpGuard(');

    const ai = src('expense-ai.ts');
    for (const literal of [AI_PROPOSALS, AI_EXISTING, AI_ROW, AI_LEASE, AI_QUEUED]) expect(ai).not.toContain(literal);
    expect(ai).toContain("import { expenseAiProposals, expenseAiExisting, expenseAiProposalRow, expenseAiLease, expenseAiQueued } from './pp-read-tail-r66-native';");
    expect(ai).toContain('expenseAiProposals<Proposal>(db, id, actor.companyId, paymentId)');
    expect(ai).toContain('expenseAiExisting<{ id: string; state: string }>(');
    expect(ai).toContain('expenseAiProposalRow<Proposal>(db, id)');
    expect(ai).toContain('expenseAiLease<Record<string, unknown>>(db, id, lease)');
    expect(ai).toContain('expenseAiQueued<{ id: string }>(db, Date.now(), id ?? null)');
  });

  test('the technology and lifecycle callers keep no retired SQL while locks and projections stay', () => {
    const tech = src('technology-provisioning-facts.ts');
    for (const literal of [TECH_APPLICATIONS, TECH_ACTIVE, TECH_ENGAGEMENT, TECH_RESTORATION, TECH_REVISION, TECH_IN_PROGRESS, TECH_REVIEWER, TECH_GRANT_USER, TECH_DUE, TECH_RESTORED]) {
      expect(tech, literal.slice(0, 40)).not.toContain(literal);
    }
    expect(tech).not.toContain('ppRd36NumberedTwoPred');
    expect(tech).not.toContain('PP_RD24_PEOPLE_PERSON_USER');
    expect(tech).toContain('transactionDatabase(c)');
    expect(tech).toContain('FOR UPDATE OF g');
    expect(tech).toContain('FOR UPDATE SKIP LOCKED');
    expect(tech).toContain('FOR UPDATE OF e');
    expect(tech).toContain('technologyPendingReviewProjection()');
    expect(tech).toContain('ppRd43EffectiveCutoffProjection');

    const jobs = src('people-lifecycle-jobs.ts');
    for (const literal of [JOB_SAVED, JOB_COMPENSATION, JOB_POLICY, JOB_ACTIVE]) expect(jobs).not.toContain(literal);
    expect(jobs).toContain("import { lifecycleJobSaved, lifecycleCompensationExists, lifecyclePriorPolicy, lifecycleCaseActive } from './pp-read-tail-r66-native';");
    expect(jobs).toContain('lifecycleJobSaved<{ review_snapshot: unknown }>(database, id)');
    expect(jobs).toContain('lifecycleCompensationExists<Record<string, unknown>>(database, engagement_id)');
    expect(jobs).toContain('lifecyclePriorPolicy<{');
    expect(jobs).toContain('lifecycleCaseActive<{ ok: boolean }>(database, id, now)');
    expect(jobs).toContain('pg_try_advisory_xact_lock(821039320)');
    expect(jobs).toContain('FOR UPDATE SKIP LOCKED');
    expect(jobs).toContain("BEGIN ISOLATION LEVEL SERIALIZABLE");
  });
});
