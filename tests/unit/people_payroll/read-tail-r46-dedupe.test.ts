import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import {
  ppRd46NamedJoinSource,
} from '../../../modules/people-payroll/server/src/adapters/pp-read-tail-r46-sources';

const src = (name: string) => readFileSync(new URL(`../../../modules/people-payroll/server/src/adapters/${name}`, import.meta.url), 'utf8');
const readOnly = (literal: string) => {
  expect(literal).toContain('SELECT ');
  expect(literal).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
};
const uses = (name: string, symbol: string) => (src(name).match(new RegExp(symbol + '\\(', 'g')) ?? []).length;

const render = {
  ppRd46NamedJoinSource: (a: string[]) => ppRd46NamedJoinSource(a[0], a[1], a[2]),
};
type Sym = keyof typeof render;
type Row = { file: string; sym: Sym; args: string[]; literal: string; call: string };

const engagementCols = 'id,version,person_id,worker_type,employment_type,start_date,end_date,job_title,branch_id,department_id';
const runCols = '"id","company_id","pay_group_id","country_pack_id","period_start","period_end","pay_date","currency","mode","status","revision","totals_json","input_digest","error_message","version","created_by","approved_by","posted_by","created_at","updated_at","scope_engagement_id","submitted_by","submitted_digest","submitted_at","adjustment_of_run_id"';
const revisionCols = '"company_id", "package_id", "revision", "definition", "created_by", "created_at"';

// Each literal is copied verbatim from the pre-r46 inline head. Byte-identity
// oracles only; they are never live query sources. Bind arrays stay unchanged.
// Retired owner-file-probe literals (builder deleted, zero prod consumers).
// Byte-identity oracles only; TS-adapter absence is pinned in the first test.
const probeLiterals = [
  'EXISTS(SELECT 1 FROM finance_expenses e WHERE e.id=a.owner_id AND e.company_id=?)',
  'EXISTS(SELECT 1 FROM expense_payment_drafts e WHERE e.id=a.owner_id AND e.company_id=?)',
  'EXISTS(SELECT 1 FROM leave_requests l WHERE l.id=a.owner_id AND l.company_id=?)',
];

const oracles: Row[] = [
  // Family 3 — named JOIN source fragment (2 -> 1, -1)
  {
    file: 'finance-owned-snapshot-sources.ts',
    sym: 'ppRd46NamedJoinSource',
    args: [runCols, 'hr_payroll_runs', 'r'],
    literal: `JOIN (SELECT ${runCols} FROM hr_payroll_runs) r`,
    call: `ppRd46NamedJoinSource('${runCols}','hr_payroll_runs','r')`,
  },
  {
    file: 'identity-snapshot-sources.ts',
    sym: 'ppRd46NamedJoinSource',
    args: [revisionCols, 'people_package_revisions', 'r'],
    literal: `JOIN (SELECT ${revisionCols} FROM people_package_revisions) r`,
    call: `ppRd46NamedJoinSource('${revisionCols}','people_package_revisions','r')`,
  },
];

// Callers that moved onto native read-plan kinds; the delegate column is '' when the
// caller names the kind directly, otherwise the module that reaches it on its behalf.
const migrated: Array<[string, string, string, string, string, string]> = [
  ['payroll-adjustments.ts', `ppRd46ByIdCompanyStatusIn('${engagementCols}','hr_engagements',"'active','ended'")`, `SELECT ${engagementCols} FROM hr_engagements`, 'people_payroll_rd_adj_inputs_engagement', '', '[engagement_id, company_id]'],
];

describe('People Payroll read-tail r46 three-family dedupe', () => {
  test('the surviving shared builder owns byte-identical, read-only literals', () => {
    expect(src('pp-read-tail-r46-sources.ts')).not.toContain('ppRd46OwnerFileProbe');
    for (const literal of probeLiterals) {
      readOnly(literal);
      expect((literal.match(/\?/g) ?? []).length).toBe(1);
    }
    expect(ppRd46NamedJoinSource('"a"', 'hr_payroll_runs', 'r')).toBe('JOIN (SELECT "a" FROM hr_payroll_runs) r');
    for (const o of oracles) {
      expect(render[o.sym](o.args), o.file + ' ' + o.sym).toBe(o.literal);
      readOnly(o.literal);
    }
    expect(oracles.length).toBe(2);
  });

  test('each caller uses its builder, keeps no inline head and keeps its binds', () => {
    expect((src('pp-read-tail-r46-sources.ts').match(/export const ppRd46/g) ?? []).length).toBe(1);
    expect(src('pp-read-tail-r46-sources.ts')).not.toContain('ppRd46ByIdCompanyStatusIn');
    const expectedCounts: Record<string, [Sym, number][]> = {
      'finance-owned-snapshot-sources.ts': [['ppRd46NamedJoinSource', 1]],
      'identity-snapshot-sources.ts': [['ppRd46NamedJoinSource', 1]],
    };
    for (const o of oracles) expect(src(o.file), o.file + ' builder call').toContain(o.call);
    for (const name of Object.keys(expectedCounts)) {
      expect(src(name), name + ' imports r46 builders').toContain("from './pp-read-tail-r46-sources'");
    }
    expect(src('payroll-adjustments.ts')).not.toContain(`SELECT ${engagementCols} FROM hr_engagements`);
    expect(src('payroll-payslips.ts')).not.toContain(`SELECT * FROM hr_payroll_runs WHERE id=? AND company_id=? AND status IN ('approved','posted')`);
    expect(src('finance-owned-snapshot-sources.ts')).not.toContain('JOIN (SELECT \\"id\\",\\"company_id\\",\\"pay_group_id\\"');
    expect(src('identity-snapshot-sources.ts')).not.toMatch(/"people_lifecycle_worker_effects_people_package_revisions_r_join": "JOIN \(SELECT/);
    // payroll-payslips.ts issuable-run read is native-lane-8 delegated.
    expect(src('payroll-payslips.ts')).toContain('readIssuableRun');
    expect(uses('payroll-payslips.ts', 'ppRd46ByIdCompanyStatusIn')).toBe(0);
    for (const [name, pairs] of Object.entries(expectedCounts)) {
      for (const [sym, count] of pairs) expect(uses(name, sym), name + ' ' + sym).toBe(count);
    }
  });

  test('the migrated adjustments caller names a native read-plan kind instead of the builder', () => {
    // native_read_sql.rs owns the retired literal; the caller names the kind directly and
    // keeps its original bind order.
    const reads = src('native_read_sql.rs');
    const exported = src('native-people-payroll-read.ts');
    for (const [file, call, absent, kind, delegate, shape] of migrated) {
      const text = src(file);
      const value = kind.startsWith('people_payroll_rd_') ? kind : exported.match(new RegExp(`export const ${kind} = '([^']+)'`))?.[1];
      expect(value, kind).toBeTruthy();
      if (kind.startsWith('people_payroll_rd_')) {
        expect(exported, kind).not.toContain(`export const ${kind.toUpperCase()} = '`);
      }
      expect(text, file + ' builder call removed').not.toContain(call);
      expect(text, file + ' inline copy removed').not.toContain(absent);
      expect(reads).toContain(`sql: "${absent} WHERE id=? AND company_id=? AND status IN ('active','ended')"`);
      const reached = delegate ? src(delegate) : text;
      expect(reached, file + ' native read kind').toContain(kind);
      expect(text, file + ' binds unchanged').toContain(shape);
    }
    expect(src('payroll-adjustments.ts')).toContain("nativePeoplePayrollReadAll<Row>('people_payroll_rd_adj_inputs_engagement', [engagement_id, company_id], database)");
    expect(uses('payroll-adjustments.ts', 'ppRd46ByIdCompanyStatusIn')).toBe(0);
  });

  test('locks, advisory, native kinds, cross-owner projections and r1-r45 builders stay untouched', () => {
    expect(src('payroll-adjustments.ts')).toContain('nativePpLock("pp_lock_adjustment_by_run"');
    expect(src('payroll-adjustments.ts')).toContain('nativePpLock("pp_lock_time_entry_share"');
    expect(src('payroll-adjustments.ts')).toContain('nativePpLock("pp_lock_advisory"');
    expect(src('payroll-adjustments.ts')).toContain("nativePpStatement('pp_payroll_adjustments_stmt_7')");
    expect(src('payroll-statutory.ts')).toContain('nativePpLock(PP_LOCK_ADVISORY');
    expect(src('beta-management-sources.ts')).toContain('ppRd42FourColOwnerProjection');
    expect(src('finance-owned-snapshot-sources.ts')).toContain('ppRd44NamedSourceProjection');
    expect(src('identity-snapshot-sources.ts')).toContain('ppRd44NamedSourceProjection');
    expect(src('pp-read-tail-r45-sources.ts')).not.toContain('ppRd45RunByIdProjection');
    expect(src('pp-read-tail-r44-sources.ts')).toContain('export const ppRd44NamedSourceProjection');
    expect(src('pp-read-tail-r37-sources.ts')).not.toContain('ppRd37IdVersionInGuard');
    for (const name of ['beta-management-sources.ts', 'payroll-adjustments.ts', 'payroll-payslips.ts', 'finance-owned-snapshot-sources.ts', 'identity-snapshot-sources.ts']) {
      expect(src(name), name + ' has no foreign r46 symbol').not.toMatch(/ppRd46(?!NamedJoinSource)/);
    }
  });

  test('retirement:ts-statements stays strictly below the recorded BEFORE=1265', () => {
    const root = new URL('../../../modules/people-payroll/server/src/', import.meta.url);
    const files: URL[] = [];
    const walk = (dir: URL) => {
      for (const entry of readdirSync(dir, { withFileTypes: true }) as Dirent[]) {
        const p = new URL(entry.name + (entry.isDirectory() ? '/' : ''), dir);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) files.push(p);
      }
    };
    walk(root);
    const total = files.reduce((n, p) => n + (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length, 0);
    expect(total).toBeLessThan(1265);
    expect(total).toBe(137);
  });
});
