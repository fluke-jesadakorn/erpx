import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { ppRd33FourColByIdCompany, ppRd33StarByTwoPredicates } from '../../../modules/people-payroll/server/src/adapters/pp-read-tail-r33-sources';

const src = (name: string) => readFileSync(new URL(`../../../modules/people-payroll/server/src/adapters/${name}`, import.meta.url), 'utf8');
const readOnly = (literal: string) => {
  expect(literal).toContain('SELECT ');
  expect(literal).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
};
const uses = (name: string, symbol: string) => (src(name).match(new RegExp(symbol, 'g')) ?? []).length;

describe('People Payroll read-tail r33 four-column and select-star family dedupe', () => {
  test('canonical builders own the exact read-only fragments', () => {
    const fourCol = ppRd33FourColByIdCompany('status,version,definition,review_snapshot', 'people_lifecycle_cases');
    expect(fourCol).toBe('SELECT status,version,definition,review_snapshot FROM people_lifecycle_cases WHERE id=? AND company_id=?');
    readOnly(fourCol);
    const star = ppRd33StarByTwoPredicates('overtime_payroll_handoffs', 'request_id', 'company_id');
    expect(star).toBe('SELECT * FROM overtime_payroll_handoffs WHERE request_id=? AND company_id=?');
    readOnly(star);
    const reversed = ppRd33StarByTwoPredicates('people_lifecycle_cases', 'company_id', 'id');
    expect(reversed).toBe('SELECT * FROM people_lifecycle_cases WHERE company_id=? AND id=?');
    readOnly(reversed);
  });

  test('the composing callers keep no local copy and use a shared builder', () => {
    const callers: Array<[string, string, string]> = [
      ['project-worker-startup-jobs.ts', 'SELECT status,version,definition,review_snapshot FROM people_lifecycle_cases WHERE id=? AND company_id=?', "ppRd33FourColByIdCompany('status,version,definition,review_snapshot', 'people_lifecycle_cases')"],
      ['overtime-read.ts', 'SELECT * FROM overtime_payroll_handoffs WHERE request_id=? AND company_id=?', "ppRd33StarByTwoPredicates('overtime_payroll_handoffs', 'request_id', 'company_id')"],
    ];
    for (const [name, literal, call] of callers) {
      expect(src(name), name).not.toContain(`"${literal}"`);
      expect(src(name), name).not.toContain(`'${literal}'`);
      expect(src(name), name).not.toContain(call);
    }
    expect(src('project-worker-startup-jobs.ts')).toContain('PEOPLE_PAYROLL_RD_PROJECT_WORKER_JOB_SOURCE');
    expect(src('overtime-read.ts')).toContain('PEOPLE_PAYROLL_RD_OVERTIME_HANDOFF');
    expect(uses('project-worker-startup-jobs.ts', 'ppRd33FourColByIdCompany\\(')).toBe(0);
    expect(uses('overtime-read.ts', 'ppRd33StarByTwoPredicates\\(')).toBe(0);
  });

  test('the migrated callers name native read-plan kinds instead of the builders', () => {
    // native_read_sql.rs owns each retired literal; callers name the kind.
    const reads = src('native_read_sql.rs');
    const exported = src('native-people-payroll-read.ts');
    const migrated: Array<[string, string, string, string, string?]> = [
      ['people-payroll.ts', 'SELECT source_type,source_id,status,version FROM hr_payment_batches WHERE id=? AND company_id=?', "ppRd33FourColByIdCompany('source_type,source_id,status,version', 'hr_payment_batches')", 'PEOPLE_PAYROLL_RD_PAYMENT_BATCH_RETRY'],
      ['payroll-readiness.ts', 'SELECT id,status,version,input_digest FROM hr_payroll_runs WHERE id=? AND company_id=?', "ppRd33FourColByIdCompany('id,status,version,input_digest', 'hr_payroll_runs')", 'PEOPLE_PAYROLL_RD_PAYROLL_SUBMIT_REVIEW_RUN'],
      ['payroll-adjustments.ts', 'SELECT * FROM hr_payroll_runs WHERE id=? AND company_id=?', "ppRd25ByIdCompany('hr_payroll_runs')", 'PEOPLE_PAYROLL_RD_ADJ_PANEL_RUN'],
      ['payroll-recoveries.ts', 'SELECT * FROM hr_payroll_recoveries WHERE id=? AND company_id=?', "ppRd25ByIdCompany('hr_payroll_recoveries')", 'PEOPLE_PAYROLL_RD_RECOVERY_ROW', 'pp-read-tail-r67-native.ts'],
      ['people-lifecycle.ts', 'SELECT * FROM people_lifecycle_cases WHERE company_id=? AND id=?', "ppRd33StarByTwoPredicates('people_lifecycle_cases', 'company_id', 'id')", 'PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_ROW'],
    ];
    for (const [name, literal, call, kind, delegate] of migrated) {
      expect(src(name), name).not.toContain(`"${literal}"`);
      expect(src(name), name).not.toContain(`'${literal}'`);
      expect(src(name), name).not.toContain(call);
      expect(reads).toContain(literal);
      expect(exported).toContain(kind);
      const reached = src(name).includes(kind) || (delegate ? src(delegate).includes(kind) : false);
      expect(reached, name + ' ' + kind).toBe(true);
    }
    expect(src('pp-read-tail-r67-native.ts')).toContain('PEOPLE_PAYROLL_RD_RECOVERY_ROW');
  });

  test('the shared module declares its star head and delegates the id/company head', () => {
    const s = src('pp-read-tail-r33-sources.ts');
    expect((s.match(/export const /g) ?? []).length).toBe(2);
    expect(s.includes('SELECT * FROM ${table} WHERE ${c1}=? AND ${c2}=?')).toBe(true);
    expect(s).toContain("from './pp-read-tail-round4-sources'");
    expect(s).toContain('ppRdRound4ByProjectionIdCompany(cols, table)');
  });

  test('lock-bearing and advisory reads in touched files remain untouched', () => {
    expect(src('payroll-readiness.ts')).toContain('PP_LOCK_PAY_GROUP_IMAGE_SCHEDULE');
    expect(src('people-handoffs.ts')).toContain('nativePpLock(PP_LOCK_ADVISORY');
    expect(src('payroll-adjustments.ts')).toContain('nativePpLock("pp_lock_adjustment_by_run"');
    expect(src('payroll-adjustments.ts')).toContain('nativePpLock("pp_lock_time_entry_share"');
    expect(src('payroll-recoveries.ts')).toContain('nativePpLock(PP_LOCK_RECOVERY_ROW');
    expect(src('people-lifecycle.ts')).toContain('PP_LOCK_LIFECYCLE_CASE_ROW');
  });

  test('worktree SELECT count is strictly lower than the recorded 1399 r32 baseline', () => {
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
    expect(total).toBeLessThan(1399);
    expect(total).toBeLessThanOrEqual(1139);
  });
});
