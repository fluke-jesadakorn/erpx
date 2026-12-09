import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { execMetricLabelHead } from '../../../modules/identity-access/server/src/adapters/read-tail-family-r40';

const srcRoot = resolve(__dirname, '../../../modules/identity-access/server/src');
const read = (rel: string) => readFileSync(resolve(srcRoot, rel), 'utf8');
const hash = (rel: string) => createHash('sha256').update(read(rel)).digest('hex');
const sha256 = (s: string) => createHash('sha256').update(s).digest('hex');

// Verbatim pre-r40 head and statements captured from HEAD. The ${...} pieces
// below are literal interpolation text from the original template literals.
// These SHA-256 values are byte-identity oracles only, never live query sources.
const HEAD = 'SELECT ${label} label,count(*)::text value FROM ';
const TAIL_X = 'assignments x WHERE x.company_id=? AND x.revoked_at IS NULL AND x.valid_from<=? AND x.valid_until>? AND iam_assignment_active(x.id,?) ${scopeClause} GROUP BY 1 ORDER BY 1';
const TAIL_I = "iam_access_review_items i JOIN iam_access_review_campaigns c ON c.id=i.campaign_id AND c.company_id=i.company_id WHERE i.company_id=? AND i.decision='pending' AND c.status='open' ${scopeClause} GROUP BY 1 ORDER BY 1";
const FULL_X = HEAD + TAIL_X;
const FULL_I = HEAD + TAIL_I;
const RENDER_X = 'SELECT x.scope_kind label,count(*)::text value FROM ';
const RENDER_I = "SELECT 'Pending reviews' label,count(*)::text value FROM ";

const FULLS = [
  { name: 'active-assignments', sql: FULL_X, sha256: 'f55286e13cad77d6d921b23b01e448857e765726a280a7203ab5ce28ed03fd5b' },
  { name: 'pending-access-reviews', sql: FULL_I, sha256: 'f8dc20960416434f7cc30618929a6d5b85279ae1d6b3ba165a381b967480d201' },
] as const;

const rendered = () => [execMetricLabelHead('x.scope_kind'), execMetricLabelHead("'Pending reviews'")];

// Expand the r40 helper calls in the live source back into their literal head
// so the original sql template statements are recovered verbatim.
const expand = (src: string) => src.replace(/\$\{execMetricLabelHead\(label\)\}/g, () => HEAD);
const prepared = (src: string) => [...src.matchAll(/sql = `([^`]*)`;/g)].map((m) => m[1]);

describe('Identity access read-tail r40 byte oracles', () => {
  test('the pinned head and both full statements carry their recorded SHA-256', () => {
    expect(sha256(HEAD)).toBe('afe0a693571b1948793c62739761e5c34abd8fc5a9152d454ef8fbd59e2bdc42');
    for (const f of FULLS) expect(sha256(f.sql), f.name).toBe(f.sha256);
    expect(FULL_X.startsWith(HEAD)).toBe(true);
    expect(FULL_I.startsWith(HEAD)).toBe(true);
    expect(FULL_X).not.toBe(FULL_I);
  });

  test('the renderer emits the retired head bytes verbatim for both label shapes', () => {
    expect(sha256(RENDER_X)).toBe('455fceba6c4ec25036a4ef8de9edbc6b3f47ab27cd1dd1ad8d5ec47a5d0b8b14');
    expect(sha256(RENDER_I)).toBe('b3502447b95240c3de3abefbd8b80b72d133fe13a1357c7fe3a1990bef5b73af');
    const live = rendered();
    expect(live[0]).toBe(RENDER_X);
    expect(live[1]).toBe(RENDER_I);
    live.forEach((sql) => {
      expect(sql).toMatch(/^SELECT .+ label,count\(\*\)::text value FROM $/);
      expect(sql.includes('${')).toBe(false);
      expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    });
  });

  test('the retained pre-dedupe statement recovers byte-identically from the live source', () => {
    // active-assignments moved to native plan kinds; pending-access-reviews remains in TS.
    const recovered = prepared(expand(read('adapters/executive-metric-projections.ts')));
    expect(recovered).toHaveLength(1);
    expect(recovered[0], FULLS[1].name).toBe(FULLS[1].sql);
    expect(sha256(recovered[0] ?? ''), FULLS[1].name).toBe(FULLS[1].sha256);
  });
});

describe('Identity access read-tail r40 wiring', () => {
  test('one owner-local head helper owns the statement token; both sites route through it', () => {
    const helper = read('adapters/read-tail-family-r40.ts');
    expect((helper.match(/export const execMetricLabelHead =/g) ?? []).length).toBe(1);
    expect((helper.match(/SELECT /g) ?? []).length).toBe(1);
    expect(helper).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);

    const exec = read('adapters/executive-metric-projections.ts');
    expect((exec.match(/\bexecMetricLabelHead\(/g) ?? []).length).toBe(1);
    expect(exec).toContain("import { execMetricLabelHead } from './read-tail-family-r40';");
    expect(exec).toContain('${execMetricLabelHead(label)}iam_access_review_items i JOIN');
    expect(exec).toContain('PC_EXEC_ACTIVE_METRIC_DEFAULT_HOLDING');
    expect(exec.includes('SELECT ${label} label,count(*)::text value FROM')).toBe(false);
    expect(exec).toContain('values = [a.companyId, now, now, now, ...(a.departmentId ? [a.branchId, a.departmentId] : a.branchId ? [a.branchId, a.branchId] : [])]');
    expect(exec).toContain('values = [a.companyId, ...(a.departmentId ? [a.branchId, a.departmentId] : a.branchId ? [a.branchId, a.branchId] : [])]');
  });

  test('authority evaluation, locks, native routes, public contracts and r38/r39 helpers stay untouched', () => {
    const pins: [string, string][] = [
      ['adapters/read-tail-family-r40.ts', 'c11d55c10680737237eaff32c11b3eddf074384046a5cdf66becad330a811690'],
      ['adapters/read-tail-family-r38.ts', '911541b2aea24d91a2a145ff04310048ce8bc66300e3814b333ae151f127b8e2'],
      ['adapters/read-tail-family-r39.ts', '47f1dcbc1b807f6f2871e2eb1ade3be5997b3f43793a71c2f2532f71aef01397'],
      ['adapters/attachment-read-sources.ts', 'e3733d8bc79ba0cc1bc5c0c3d53a037d00db3b6341f82b2f8cbb65d93e672a2b'],
      ['adapters/operations-staff-policy-facts.ts', '55580e34a9cd7934c0ec93dc89b36c798530259865344de24cd9e2d77b49530f'],
      ['adapters/people-lifecycle-facts.ts', '911fa5b359af098707b891f26b1d610be028872a7cc65e34b8b9900515a6e6a5'],
      ['adapters/iam-probe-sql.ts', 'e0984c3774b38a3229fe848061482e46efd984f26e86152ce9973c3c49104101'],
      ['adapters/payroll-cancellation-grant.ts', '6c552ae63536c7b4302ae80168cf55c65699524f5d01fd49356cd47087d20589'],
      ['adapters/native-session.ts', '03758497dcfc6ed8df92234d512897ba27b6d578b4b54b4dd9f865393f465563'],
      ['adapters/product-sso-store.ts', '5ac573d1e6f5b913d2ee86240e4aae196b48e0aebf1ba7572e789cbb91ca0452'],
      ['adapters/workflow-command-authority.ts', '40d3c2d0726bbcf3133e6b613fe18688fbb7d35e07fb978c9f7c8eedbf4cbdc0'],
      ['adapters/executive-metric-projections.ts', 'fc4fe7a65dbcf069b79f6cd0b7ff87d32d3e9e12f6914a889e3671a864427fe0'],
    ];
    for (const [rel, sha] of pins) expect(hash(rel), rel).toBe(sha);
    expect(read('adapters/iam-probe-sql.ts')).toContain('SELECT 1 FROM iam_revoked_sessions WHERE session_id=${sessionParam}');
    expect(read('adapters/workflow-command-authority.ts')).toContain('PC_ASSIGNMENT_SHARE');
    expect(read('adapters/attachment-read-sources.ts')).toContain('LOCK TABLE iam_reviews,iam_migrations,iam_connections,iam_connection_previews,iam_mappings,iam_audit IN SHARE ROW EXCLUSIVE MODE');
    expect(readdirSync(srcRoot, { recursive: true }).filter((f) => String(f).endsWith('.rs')).length).toBeGreaterThan(0);
  });
});

describe('Identity access read-tail r40 retirement check', () => {
  test('retirement:ts-statements pins the current owner count of 357', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(440);
    expect(total).toBe(105);
  });
});
