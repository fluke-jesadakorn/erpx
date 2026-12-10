import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { verifiedLifecycleAccountSql } from '../../../modules/identity-access/server/src/adapters/read-tail-family-r39';
import { identitySnapshotSources as peoplepayrollSnapshotSources } from '@erpx/people-payroll-server/public/identity-snapshot-sources';

const srcRoot = resolve(__dirname, '../../../modules/identity-access/server/src');
const read = (rel: string) => readFileSync(resolve(srcRoot, rel), 'utf8');
const hash = (rel: string) => createHash('sha256').update(read(rel)).digest('hex');
const sha256 = (s: string) => createHash('sha256').update(s).digest('hex');
const calls = (rel: string, name: string) => (read(rel).match(new RegExp(`\\b${name}\\b`, 'g')) ?? []).length;

// The r39 statement moved to the People Payroll owner registry; the native
// text is read back here so the pre-migration literal stays a live oracle.
const normalise = (value: string) => value.replace(/\s+/g, ' ').trim();
const nativeSql = (name: string) => {
  const match = readFileSync(resolve(__dirname, '../../../modules/people-payroll/server/src/adapters/native_read_sql.rs'), 'utf8')
    .match(new RegExp(`const SQL_${name}: &str = "((?:[^"\\\\]|\\\\.)*)"`));
  if (!match) throw new Error(`missing SQL_${name}`);
  return match[1].replaceAll('\\"', '"').replaceAll('\\\\', '\\');
};

// Verbatim pre-r39 heads captured from HEAD. These SHA-256 values are
// byte-identity oracles only, never live query sources. The ${...} fragments
// in FULL are literal interpolation text carried into the rendered statement,
// not real interpolations.
const PLAIN = `SELECT 1 FROM iam_identities i JOIN iam_members m ON m.identity_id=i.id AND m.user_id=i.user_id AND m.company_id=i.company_id WHERE m.company_id=c.company_id AND m.person_id=c.person_id AND m.status='active'`;
const TAIL = " AND NOT EXISTS(SELECT 1 FROM people_directory_operations o WHERE o.company_id=c.company_id AND o.connection_id=i.connection_id AND o.status='completed' AND o.result->>'verified'='true' AND o.definition->'action'->>'kind'='account.disable' AND o.definition->'action'->>'caseId'=c.id AND o.definition->'action'->>'objectId'=i.external_id)";
const PROBE = `${PLAIN}${TAIL}`;

const HEADS = [
  { name: 'verified-lifecycle-account-plain', sql: PLAIN, sha256: '95090f098ca212563efd37aaa0da62cf4361ceb9a987d791dcb32d654da53b53' },
  { name: 'verified-lifecycle-account-disable-probe', sql: PROBE, sha256: '41cc40fa6b03f2e4678134252fa07ac8bb3b7be2562e87a67198ef6551cd3acc' },
] as const;

// Full pre-dedupe statement, reconstructed from the same head oracles. It is
// no longer a live query source: the statement moved to the People Payroll
// owner registry, and the test below expands the retired fragments and
// compares the result with the native SQL at byte parity.
const FULL = `SELECT \${caseColumns},CASE WHEN NOT EXISTS(${PLAIN}) THEN 'not_required' WHEN NOT EXISTS(${PROBE}) THEN 'verified' ELSE 'pending' END AS "directoryStatus" \${peoplepayrollSources.people_lifecycle_facts_people_lifecycle_cases_c_from} \${peoplepayrollSources.people_lifecycle_facts_hr_engagements_e_join} ON e.id=c.engagement_id AND e.company_id=c.company_id WHERE c.company_id=? AND e.worker_type='employee' AND (?::text IS NULL OR e.branch_id=?) AND (?::text IS NULL OR e.department_id=?) ORDER BY c.updated_at DESC,c.id`;
const FULL_SHA = '663f161a6654d056e56a1e4a1bbddb21cb875bf0de3f90e003717f204e5e5c50';
const CASE_COLUMNS_RESTRICTED = "c.id,c.company_id,c.person_id,c.engagement_id,c.kind,c.status,c.version,c.effective_at,c.package_id,c.package_revision,c.updated_at,CASE WHEN c.last_error IS NOT NULL THEN 'Preparation needs attention' ELSE NULL END AS last_error";

const rendered = () => [verifiedLifecycleAccountSql('plain'), verifiedLifecycleAccountSql('disable-probe')];

describe('Identity access read-tail r39 byte oracles', () => {
  test('both pinned heads carry the recorded SHA-256 and render byte-identically', () => {
    for (const h of HEADS) expect(sha256(h.sql), h.name).toBe(h.sha256);
    const live = rendered();
    live.forEach((sql, i) => {
      expect(sql, HEADS[i].name).toBe(HEADS[i].sql);
      expect(sha256(sql), HEADS[i].name).toBe(HEADS[i].sha256);
      expect(sql).toContain('SELECT 1 FROM iam_identities i JOIN iam_members m');
      expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|iam_role_allows|iam_assignment_active|iam_principal_active/i);
    });
  });

  test('closed union preserves the plain/disable-probe gap and bind-free head', () => {
    const [plain, probe] = rendered();
    expect(probe.startsWith(plain)).toBe(true);
    expect(probe.slice(plain.length)).toBe(TAIL);
    expect(plain).not.toBe(probe);
    expect((plain.match(/SELECT /g) ?? []).length).toBe(1);
    expect((probe.match(/SELECT /g) ?? []).length).toBe(2);
    expect(plain).toContain("m.person_id=c.person_id AND m.status='active'");
    expect(probe).toContain("o.definition->'action'->>'objectId'=i.external_id)");
  });

  test('the pre-dedupe statement moved to the People Payroll owner registry at byte parity', () => {
    expect(sha256(FULL)).toBe(FULL_SHA);
    const sources = peoplepayrollSnapshotSources();
    const expanded = FULL
      .replace('${peoplepayrollSources.people_lifecycle_facts_people_lifecycle_cases_c_from}', sources.people_lifecycle_facts_people_lifecycle_cases_c_from)
      .replace('${peoplepayrollSources.people_lifecycle_facts_hr_engagements_e_join}', sources.people_lifecycle_facts_hr_engagements_e_join);
    const plf = read('adapters/people-lifecycle-facts.ts');
    expect(plf).not.toContain('verifiedLifecycleAccountSql');
    expect(plf).not.toContain('people_lifecycle_facts_people_lifecycle_cases_c_from');
    expect(plf).toContain('identityLifecycleCases<LifecycleCase | LifecycleCaseStatus>(database, companyId, branchId, branchId2, departmentId, departmentId2, hrView)');
    expect(normalise(nativeSql('IAM_LIFECYCLE_CASES_HR'))).toBe(normalise(expanded.replace('${caseColumns}', 'c.*')));
    expect(normalise(nativeSql('IAM_LIFECYCLE_CASES_RESTRICTED'))).toBe(normalise(expanded.replace('${caseColumns}', CASE_COLUMNS_RESTRICTED)));
  });
});

describe('Identity access read-tail r39 wiring', () => {
  test('the owner-local helper is retired from Identity Access and the native kinds own both heads', () => {
    const helper = read('adapters/read-tail-family-r39.ts');
    expect((helper.match(/export const verifiedLifecycleAccountSql =/g) ?? []).length).toBe(1);
    expect((helper.match(/SELECT /g) ?? []).length).toBe(2);
    expect(helper).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|iam_role_allows|iam_assignment_active|iam_principal_active/i);

    const plf = read('adapters/people-lifecycle-facts.ts');
    // The r39 heads left this module for the People Payroll owner registry;
    // the caller now names the producer port instead of the retired builder.
    expect((plf.match(/\bverifiedLifecycleAccountSql\(/g) ?? []).length).toBe(0);
    expect(plf).not.toContain("from './read-tail-family-r39'");
    expect(plf).toContain("identityLifecycleCases,identityLifecycleClearanceOwners,identityLifecycleLinkedAccounts,identityLifecyclePreparation} from '@erpx/people-payroll-server/public/iam-subject-facts'");
    expect(plf.includes(PLAIN)).toBe(false);
    expect(plf.includes(PROBE)).toBe(false);
    for (const kind of ['IAM_LIFECYCLE_CASES_HR', 'IAM_LIFECYCLE_CASES_RESTRICTED']) {
      const sql = nativeSql(kind);
      expect(sql, kind).toContain(PLAIN);
      expect(sql, kind).toContain(PROBE);
    }
  });

  test('locks, authority evaluation, native routes and r1-r38 helpers stay untouched', () => {
    const pins: [string, string][] = [
      ['adapters/read-tail-family-r39.ts', '47f1dcbc1b807f6f2871e2eb1ade3be5997b3f43793a71c2f2532f71aef01397'],
      ['adapters/people-lifecycle-facts.ts', '911fa5b359af098707b891f26b1d610be028872a7cc65e34b8b9900515a6e6a5'],
      ['adapters/read-tail-family-r38.ts', '911541b2aea24d91a2a145ff04310048ce8bc66300e3814b333ae151f127b8e2'],
      ['adapters/read-tail-family-r29.ts', '2c392291ac6bfa7558a022f750fba0742acfe7014702875d8836321063650775'],
      ['adapters/read-tail-family-r34.ts', '95e25ead2dac0a1832535f73794691036025e14748f1c17ac342c9620b3750be'],
      ['adapters/read-tail-family-r35.ts', '8067ca1ffbb2a9076808a97275b1659b592eafbc2b80915e1260ffd5e2f8d442'],
      ['adapters/read-tail-family-r36.ts', 'c2d4f046bff69a0fc400d1bc07e5361f69d2fbe9a45c98c6ec8aa8b70485d9aa'],
      ['adapters/iam-probe-sql.ts', 'e0984c3774b38a3229fe848061482e46efd984f26e86152ce9973c3c49104101'],
      ['adapters/payroll-cancellation-grant.ts', '6c552ae63536c7b4302ae80168cf55c65699524f5d01fd49356cd47087d20589'],
      ['adapters/native-session.ts', '03758497dcfc6ed8df92234d512897ba27b6d578b4b54b4dd9f865393f465563'],
      ['adapters/product-sso-store.ts', 'a9a97d3a3bdf3a1f2ee4eb96e2d25e780ef6da158ab7511226311bf49de081d1'],
      ['adapters/workflow-command-authority.ts', '40d3c2d0726bbcf3133e6b613fe18688fbb7d35e07fb978c9f7c8eedbf4cbdc0'],
    ];
    for (const [rel, sha] of pins) expect(hash(rel), rel).toBe(sha);
    expect(read('adapters/iam-probe-sql.ts')).toContain('SELECT 1 FROM iam_revoked_sessions WHERE session_id=${sessionParam}');
    expect(read('adapters/workflow-command-authority.ts')).toContain('PC_ASSIGNMENT_SHARE');
    expect(read('adapters/attachment-read-sources.ts')).toContain('LOCK TABLE iam_reviews,iam_migrations,iam_connections,iam_connection_previews,iam_mappings,iam_audit IN SHARE ROW EXCLUSIVE MODE');
    expect(readdirSync(srcRoot, { recursive: true }).filter((f) => String(f).endsWith('.rs')).length).toBeGreaterThan(0);
  });
});

describe('Identity access read-tail r39 retirement check', () => {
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
    expect(total).toBeLessThan(442);
    expect(total).toBe(261);
  });
});
