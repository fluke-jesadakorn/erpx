import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';

const adapters = resolve(__dirname, '../../../modules/talent/server/src/adapters');
const src = (name: string) => readFileSync(resolve(adapters, name), 'utf8');

// Cross-owner dynamic builders stay in TypeScript because their inputs are
// owner-owned fragments or environment-dependent predicates. This round keeps
// them intact while the fixed application projections move to the native
// registry. The attachment-read jsonb sibling builders retired with their
// sole caller: the hired-people subquery was a fixed const, so both target
// variants are now fixed native plans.
const RETAINED = [
  ['metric-purchases.ts', 'purchasedCapabilityPredicate'],
] as const;

describe('Talent read-tail r39 straggler projection-head family', () => {
  test('retains only the genuine cross-owner dynamic builders', () => {
    for (const [name, anchor] of RETAINED) {
      const text = src(name);
      expect(text, `${name}:${anchor}`).toContain(anchor);
      expect(text, name).toContain('selectProjection(');
      expect(text, name).toMatch(/from ['"]\.\/talent-read-tail-r37-sources['"]/);
    }
    expect(src('attachment-read-sources.ts')).not.toContain('existsSourceWitness(');
    expect(src('attachment-read-sources.ts')).not.toContain('jsonbAgg');
    expect(src('attachment-read-sources.ts')).not.toContain('EXISTS(SELECT 1 FROM talent_offers selected');
    expect(src('attachment-read-sources.ts')).toContain('TALENT_RD_ATTACHMENT_READ_CANDIDATE');
    expect(src('attachment-read-sources.ts')).toContain('TALENT_RD_ATTACHMENT_READ_OFFER');
    expect(src('native_talent_read_sql.rs')).toContain('EXISTS(SELECT 1 FROM talent_offers selected JOIN talent_applications a ON a.id=selected.application_id AND a.company_id=selected.company_id WHERE selected.id=? AND selected.company_id=c.company_id AND a.candidate_id=c.id)');
    // The closed current-actor scope variants moved to the native registry.
    expect(src('attachment-read.ts')).toContain('nativeTalentActorScopeExists(database,actor)');
    expect(src('attachment-read.ts')).not.toContain('currentScope.where');
    expect(src('native-talent-scope.ts')).toContain('talent_rd_workforce_actor_scope_base');
    expect(src('native-talent-scope.ts')).toContain('talent_rd_workforce_actor_scope_authority');
    expect(src('native-talent-scope.ts')).toContain('talent_rd_workforce_actor_scope_hr');
    expect(src('native-talent-scope.ts')).toContain('talent_rd_workforce_actor_scope_authority_hr');
  });

  test('talent workspace reads now plan fixed projections natively', () => {
    const text = src('talent.ts');
    expect(text).toContain('"talent_rd_workspace_applications"');
    expect(text).toContain('"talent_rd_work_applications"');
    expect(text).toContain('"talent_rd_recruiter_references"');
    expect(text).not.toContain('applicationProjection');
    expect(text).not.toContain('ownedApps');
    expect(text).not.toMatch(/LOCK TABLE|FOR\s+UPDATE|FOR\s+SHARE|INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|pg_advisory/i);
  });

  test('one universal head, native locks and owner boundary stay in place', () => {
    const head = src('talent-read-tail-r37-sources.ts');
    expect(head.match(/\bSELECT\b/g) ?? []).toHaveLength(1);
    expect(head.match(/export const selectProjection/g) ?? []).toHaveLength(1);
    expect(src('attachment-read-sources.ts')).toContain('talent_rd_attachment_source_locks');
    expect(src('attachment-purchases.ts')).toContain('talent_rd_assignment_share_lock');
    expect(src('people-hire-handoff-facts.ts')).toContain('talent_rd_consume_hire_candidate_lock');
    expect(src('native-talent-read.ts')).toContain('nativeTalentReadFirst');
    expect(src('talent-read-tail-r36-sources.ts')).toContain('SELECT 1 FROM ${source} WHERE ${predicate}');
    expect(src('package-obligations.ts')).toContain('talent_rd_package_obligation_locks');
  });

  test('lowers the talent owner SELECT KPI from BEFORE=27 to 5', () => {
    const files: string[] = [];
    const walk = (d: string) => {
      for (const e of readdirSync(d, { withFileTypes: true }) as Dirent[]) {
        const p = resolve(d, e.name);
        if (e.isDirectory()) walk(p);
        else if (e.name.endsWith('.ts')) files.push(p);
      }
    };
    walk(resolve(__dirname, '../../../modules/talent/server/src'));
    const contents = files.map((f) => readFileSync(f, 'utf8'));
    const matchCount = (re: RegExp) => contents.reduce((n, text) => n + (text.match(re) ?? []).length, 0);
    const splitCount = contents.reduce((n, text) => n + text.split('SELECT ').length - 1, 0);
    for (const count of [matchCount(/SELECT/g), matchCount(/\bSELECT\b/g), splitCount]) {
      expect(count).toBe(5);
      expect(count).toBeLessThan(27);
    }
  });
});
