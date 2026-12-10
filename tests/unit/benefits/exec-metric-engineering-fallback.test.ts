import { describe, expect, test, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));

import {
  createBenefitOwnerReadClient,
  RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENG_KINDS,
  RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_KINDS,
  RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_KINDS,
  RD_EXEC_METRIC_PUBLISHED_PLANS_ENG_KINDS,
  validateEngScheduled,
} from '../../../modules/benefits/server/src/adapters/native-benefit-read';

const adapters = resolve(__dirname, '../../../modules/benefits/server/src/adapters');
const src = (name: string) => readFileSync(resolve(adapters, name), 'utf8');

const CURRENTS = ['noauth_nohr', 'noauth_hr', 'auth_nohr', 'auth_hr'] as const;
const PERMS = ['perm', 'noperm'] as const;
const mainKeys = PERMS.flatMap(p => CURRENTS.map(c => `${p}_${c}`));
const sourceKeys = PERMS.flatMap(p => CURRENTS.flatMap(c => ['rev', 'norev'].map(r => `${p}_${c}_${r}`)));

const engWrapper = (expr: string) => {
  const fp = 'ab'.repeat(32), mf = 'cd'.repeat(32), run = '0123456789ab';
  const identity = `current_database() IN ('erpx_browser_${run}_h001_db','erpx_browser_${run}_h002_db','erpx_browser_${run}_h003_db')`;
  return `(SELECT (FALSE OR (${identity} AND EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=${expr} AND engineering.run_id='${run}' AND engineering.source_fingerprint='${fp}' AND engineering.software_version='release-${fp}' AND engineering.release_manifest_sha256='${mf}' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))) FROM (SELECT ${expr}::text company_id) engineering_subject)`;
};
const WRAPPER_WORKFORCE = engWrapper('workforce_actor_scope.company_id');

describe('retire.benefits.exec-metric-engineering-fallback closure', () => {
  test('projection has no TS SQL fallback and fails closed via ENG templates', () => {
    const text = src('executive-metric-projections.ts');
    expect(text).not.toMatch(/\bSELECT\b/);
    expect(text).not.toContain('benefitMetricCountSql');
    expect(text).not.toContain('retained TypeScript builder');
    expect(text).toContain('execEngKind');
    expect(text).toContain('activeSourceEngKind');
    expect(text).toContain('validateEngScheduled');
    expect(text).toContain('"BENEFIT_OWNER_READ_UNAVAILABLE"');
    expect(text).toContain("'workforce_actor_scope.company_id'");
    expect(text).toContain("'benefit_source.company_id'");
  });

  test('ENG kind maps are complete (8+8 main, 16 source) and mirrored in Rust', () => {
    expect(Object.keys(RD_EXEC_METRIC_PUBLISHED_PLANS_ENG_KINDS).sort()).toEqual([...mainKeys].sort());
    expect(Object.keys(RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENG_KINDS).sort()).toEqual([...mainKeys].sort());
    expect(Object.keys(RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_KINDS).sort()).toEqual([...sourceKeys].sort());
    expect(Object.keys(RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_KINDS).sort()).toEqual([...sourceKeys].sort());
    const rust = src('native_owner_read_sql.rs');
    for (const kind of [
      ...Object.values(RD_EXEC_METRIC_PUBLISHED_PLANS_ENG_KINDS),
      ...Object.values(RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENG_KINDS),
      ...Object.values(RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_KINDS),
    ]) {
      expect(rust, kind).toContain(kind);
    }
    expect(rust).toContain('ENG_STATEMENTS.len(), 48');
  });

  test('validator accepts workforce wrapper, rejects wrong expr and injection', () => {
    expect(validateEngScheduled('FALSE', 'workforce_actor_scope.company_id')).toBe(true);
    expect(validateEngScheduled('TRUE', 'workforce_actor_scope.company_id')).toBe(true);
    expect(validateEngScheduled(WRAPPER_WORKFORCE, 'workforce_actor_scope.company_id')).toBe(true);
    expect(validateEngScheduled(WRAPPER_WORKFORCE, 'benefit_source.company_id')).toBe(false);
    expect(validateEngScheduled(WRAPPER_WORKFORCE.replaceAll('workforce_actor_scope.company_id', 'benefit_source.company_id'), 'workforce_actor_scope.company_id')).toBe(false);
    expect(validateEngScheduled('FALSE; DROP TABLE t', 'workforce_actor_scope.company_id')).toBe(false);
    expect(validateEngScheduled('FALSE?', 'workforce_actor_scope.company_id')).toBe(false);
    expect(validateEngScheduled('', 'workforce_actor_scope.company_id')).toBe(false);
  });

  test('72-bind cap admits 69-bind auth+hr ENG drilldown and rejects 73', async () => {
    const cfg = { base: 'http://127.0.0.1:3999', host: 'example.test', holdingSlug: 'acme', origin: 'https://example.test', timeoutMs: 1000 };
    const ok = (_url: unknown, _headers: unknown, body: string) => {
      const { values } = JSON.parse(body) as { values: unknown[] };
      return Promise.resolve({ status: 200, value: { data: { statements: [{ sql: 'SELECT 1', values }] } } });
    };
    const plan = createBenefitOwnerReadClient(cfg, ok as never);
    const engKind = RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_KINDS.perm_auth_hr_rev;
    const binds69 = [...Array.from({ length: 67 }, () => 'x'), 'FALSE', 'FALSE'];
    await expect(plan(engKind, binds69)).resolves.toEqual({ sql: 'SELECT 1', values: binds69 });
    await expect(plan(engKind, [...binds69, 'x', 'x', 'x', 'x'])).rejects.toMatchObject({ status: 503 });
  });
});
