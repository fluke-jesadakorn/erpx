import { describe, expect, test } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { ppRdRound3ExistsByIdTwoPred } from '../../../modules/people-payroll/server/src/adapters/pp-read-tail-round3-sources';
import { PP_RD22_ENGAGEMENT_VERSION_GUARD } from '../../../modules/people-payroll/server/src/adapters/pp-read-tail-r22-sources';

const src = (name: string) => readFileSync(
  new URL(`../../../modules/people-payroll/server/src/adapters/${name}`, import.meta.url), 'utf8',
);

/** The retired r23 assessment-version guard now lives in the native guard registry. */
const retiredGuardLiteral = 'EXISTS(SELECT 1 FROM hr_evaluation_assessments WHERE id=? AND version=? AND status=?)';

describe('People Payroll round-3 by-id/two-predicate exists family', () => {
  test('one canonical builder renders both former constants byte-identically', () => {
    expect(ppRdRound3ExistsByIdTwoPred('hr_engagements', 'company_id', 'version')).toBe(
      'EXISTS(SELECT 1 FROM hr_engagements WHERE id=? AND company_id=? AND version=?)',
    );
    expect(ppRdRound3ExistsByIdTwoPred('hr_evaluation_assessments', 'version', 'status')).toBe(
      'EXISTS(SELECT 1 FROM hr_evaluation_assessments WHERE id=? AND version=? AND status=?)',
    );
    expect(PP_RD22_ENGAGEMENT_VERSION_GUARD).toBe('EXISTS(SELECT 1 FROM hr_engagements WHERE id=? AND company_id=? AND version=?)');
    const gs = src('native_guard_sql.rs');
    const at = gs.indexOf(`condition: "${retiredGuardLiteral}"`);
    expect(at).toBeGreaterThanOrEqual(0);
    expect(gs.slice(at, at + retiredGuardLiteral.length + 120)).toContain('bind_count: 3,');
    for (const sql of [PP_RD22_ENGAGEMENT_VERSION_GUARD, retiredGuardLiteral]) {
      expect((sql.match(/\?/g) ?? []).length).toBe(3);
      expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  test('the r22 constant still delegates while the retired r23 guard moved to the native registry', () => {
    expect(src('pp-read-tail-r22-sources.ts')).toContain("from './pp-read-tail-round3-sources'");
    expect(src('pp-read-tail-r22-sources.ts')).toContain("ppRdRound3ExistsByIdTwoPred('hr_engagements', 'company_id', 'version')");
    const r23 = src('pp-read-tail-r23-sources.ts');
    expect(r23).not.toContain("from './pp-read-tail-round3-sources'");
    expect(r23).not.toContain('PP_RD23_EVAL_ASSESSMENT_VERSION_GUARD');
    expect(src('people-evaluation.ts')).toContain('"pp_guard_eval_assessment_version_status"');
    const canonical = src('pp-read-tail-round3-sources.ts');
    expect((canonical.match(/export const /g) ?? []).length).toBe(1);
    expect((canonical.match(/SELECT /g) ?? []).length).toBe(1);
    expect(canonical).not.toContain('@erpx/server-');
  });

  test('the fold lowers the owner SELECT count below 1145', () => {
    const root = new URL('../../../modules/people-payroll/server/src/', import.meta.url);
    const files: URL[] = [];
    const walk = (dir: URL) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = new URL(entry.name + (entry.isDirectory() ? '/' : ''), dir);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) files.push(path);
      }
    };
    walk(root);
    const total = files.reduce((n, path) => n + (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length, 0);
    expect(total).toBeLessThan(1145);
    expect(total).toBeLessThanOrEqual(1144);
  });
});