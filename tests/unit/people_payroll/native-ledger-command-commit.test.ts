import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const src = (relative: string): string =>
  readFileSync(new URL(relative, import.meta.url), 'utf8');

const adapter = (name: string): string =>
  src(`../../../modules/people-payroll/server/src/adapters/${name}.ts`);

const commit = adapter('native-people-payroll-commit');
const transport = adapter('native-people-payroll-command');
const sql = src('../../../modules/people-payroll/server/src/adapters/native_command_sql.rs');
const domain = src('../../../modules/people-payroll/server/src/domain/native_command.rs');
const composition = src('../../../platform/composition/src/people_payroll_axum_wave4.rs');
const ingress = src('../../../modules/people-payroll/server/src/adapters/native_command_http.rs');

/** The nine reachable adapters that invoked executeCommand at the base SHA. */
const writers = [
  'spending-templates',
  'final-pay-cancellation',
  'payroll-statutory',
  'expense-command-port',
  'payroll-payslips',
  'payroll-remittance',
  'project-worker-startup-binding',
  'people-placement-batch',
  'people-handoffs',
];

const index = (source: string, pattern: RegExp): number => {
  const at = source.search(pattern);
  if (at < 0) throw new Error(`missing ${pattern}`);
  return at;
};

describe('native people-payroll caller ledger commit', () => {
  it('removes every reachable TypeScript executeCommand writer', () => {
    for (const name of writers) {
      const source = adapter(name);
      expect(source, name).not.toMatch(/\bexecuteCommand\s*\(/);
      expect(source, name).toMatch(/nativePpLedgerCommit\(/);
      expect(source, name).toMatch(/native-people-payroll-commit/);
    }
    // This site was already native at the base SHA; only its stale doc
    // comment referenced executeCommand, and that reference is now gone.
    expect(adapter('payroll-readiness')).not.toMatch(/executeCommand/);
    expect(adapter('payroll-readiness')).toContain('nativeCommit(database, ...args)');
    expect(commit).not.toMatch(/\bexecuteCommand\s*\(/);
    expect(commit).toMatch(/import \{ replayCommand \} from '@erpx\/workflow-server\/public\/commands'/);
  });

  it('keeps replay, caller guards and effect order ahead of the native ledger write', () => {
    const ledger = commit.slice(index(commit, /export async function nativePpLedgerCommit/));
    expect(ledger).toContain('replayCommand<Result>(database, actor, key, operation, recordId, input)');
    for (const field of [
      'actor: actor.userId',
      'assignment: actor.assignmentId',
      'role: actor.role',
      'authority: actor.authority',
      'company: actor.companyId',
      'branch: actor.branchId',
      'department: actor.departmentId',
      'operation,',
      'recordId,',
      'input,',
    ]) expect(ledger).toContain(field);

    const guards = index(ledger, /workContextGuards\(database, actor, key\)/);
    const iam = index(ledger, /iamMutationGuards\(database, actor, key\)/);
    const assignment = index(ledger, /workflowAssignmentGuard\(database, actor, key\)/);
    const effects = index(ledger, /\.\.\.prepared/);
    const boundary = index(ledger, /\.\.\.\(boundary\?\.after \?\? \[\]\)/);
    const post = index(ledger, /nativePpLedger\(/);
    const clear = index(ledger, /clearWorkflowCommandAssertions\(database, key\)\.run\(\)/);
    expect(guards).toBeLessThan(iam);
    expect(iam).toBeLessThan(assignment);
    expect(assignment).toBeLessThan(effects);
    expect(effects).toBeLessThan(boundary);
    expect(boundary).toBeLessThan(post);
    expect(post).toBeLessThan(clear);
    expect(ledger).toMatch(/boundary\?\.observe\?\.\(results\)/);
  });

  it('runs native writes, SQL-less statements and batched SQL in order', () => {
    // `b1073fd7f` replaced the Workflow `resolveNativeEffects` pass with the
    // owner-local `__nativeWrite` descriptor, so the ordering oracle now pins
    // that descriptor instead of the removed helper.
    expect(commit).toContain('async function runPpEffects');
    expect(commit).toMatch(/candidate\.__nativeWrite === true && typeof candidate\.withContext === 'function'/);
    expect(commit).toMatch(/companyId: actor\.companyId/);
    expect(commit).toMatch(/await candidate\.withContext\(\{ now: Date\.now\(\), db: database, companyId: actor\.companyId \}\)\.run\(\)/);
    expect(commit).toMatch(/typeof candidate\.run === 'function' && typeof candidate\.sql !== 'string'/);
    expect(commit).toMatch(/const batch = pending\.splice\(0\);/);
    expect(commit).toMatch(/await database\.batch\(batch\)/);
    expect(commit).not.toMatch(/Promise\.all/);
  });

  it('posts only the bounded caller envelope and fails closed without config', () => {
    const ledger = commit.slice(index(commit, /export async function nativePpLedgerCommit/));
    // The receipt kind moved onto the ledger transport; the commit only names
    // the caller-scoped envelope.
    expect(transport).toMatch(/kind: 'pp_command_receipt'/);
    const envelope = ledger.slice(index(ledger, /nativePpLedger\(/));
    for (const field of [
      '{ operation, recordId, requestHash, result, authority }',
      'operation, recordId, requestHash,',
      'JSON.stringify(result)',
      'JSON.stringify(authority)',
      'String(version)',
    ]) expect(envelope).toContain(field);
    expect(transport).toMatch(/\^\[0-9a-f\]\{64\}\$/);
    expect(ledger).toMatch(/\^\[a-zA-Z0-9:_.\-\]\{8,180\}\$/);
    expect(ledger).toMatch(/new ApiError\(error\.status, error\.code, error\.message\)/);
    expect(transport).toMatch(/ERPX_NATIVE_PEOPLE_PAYROLL_CONFIG/);
    expect(transport).toMatch(/NATIVE_PEOPLE_PAYROLL_UNAVAILABLE/);
    expect(transport).toMatch(/pp-native:/);
    expect(ledger).toMatch(/\b40001\b.*\b40P01\b/);
  });

  it('admits one ledger-only kind with harmless no-op SQL', () => {
    expect(sql).toMatch(/kind: "pp_command_receipt"/);
    expect(sql).toMatch(/SELECT 1 WHERE \$1\|\|\$2\|\|\$3\|\|\$4\|\|\$5\|\|\$6\|\|\$7\|\|\$8<>''/);
    expect(sql).toMatch(/bind_count: 8/);
    // `93fac74a6` admitted one further owner command kind; the Rust lock test
    // in the same file owns the current count.
    expect(sql).toMatch(/assert_eq!\(statement_count\(\), 290\)/);
    expect(sql).toMatch(/ledger_only_receipt_kind_is_admitted_without_business_sql/);
    // The existing ingress already routes this kind; no new mount is required.
    expect(ingress).toContain('/people-payroll/native-command');
    expect(ingress).toMatch(/statement\(&command\.kind\)\.is_none\(\)/);
  });

  it('writes the caller receipt, audit and outbox in the composition ledger', () => {
    for (const table of ['command_receipts', 'audit_events', 'outbox_events'])
      expect(composition).toContain(`INSERT INTO ${table}`);
    expect(composition).toMatch(/Receipt::from_command/);
    for (const field of [
      'pub operation: Option<String>',
      'pub record_id: Option<String>',
      'pub request_hash: Option<String>',
      'pub result: Option<Value>',
      'pub authority: Option<Value>',
    ]) expect(domain).toContain(field);
    expect(composition).toMatch(/ON CONFLICT\(command_id\) DO UPDATE SET command_id=excluded\.command_id RETURNING request_hash/);
    expect(composition).toMatch(/stored != receipt\.request_hash/);
    expect(composition).toMatch(/IDEMPOTENCY_CONFLICT/);
    expect(composition).toMatch(/PeoplePayrollNativeBackend/);
    expect(composition).toMatch(/people_payroll_native_router_for_targets/);
  });
});
