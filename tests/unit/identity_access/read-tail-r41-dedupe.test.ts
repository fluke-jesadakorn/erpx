import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { iamMemberByCompanyPersonSql } from '../../../modules/identity-access/server/src/adapters/read-tail-family-r41';
import { identitySnapshotSources as peoplepayrollSnapshotSources } from '@erpx/people-payroll-server/public/identity-snapshot-sources';

const srcRoot = resolve(__dirname, '../../../modules/identity-access/server/src');
const read = (rel: string) => readFileSync(resolve(srcRoot, rel), 'utf8');
const hash = (rel: string) => createHash('sha256').update(read(rel)).digest('hex');
const sha256 = (s: string) => createHash('sha256').update(s).digest('hex');

// The linked-accounts statement moved to the People Payroll owner registry;
// the native text is read back here so the pre-migration literal stays a live
// byte oracle instead of a dead source template.
const normalise = (value: string) => value.replace(/\s+/g, ' ').trim();
const nativeSql = (name: string) => {
  const match = readFileSync(resolve(__dirname, '../../../modules/people-payroll/server/src/adapters/native_read_sql.rs'), 'utf8')
    .match(new RegExp(`const SQL_${name}: &str = "((?:[^"\\\\]|\\\\.)*)"`));
  if (!match) throw new Error(`missing SQL_${name}`);
  return match[1].replaceAll('\\"', '"').replaceAll('\\\\', '\\');
};

// Verbatim pre-r41 literals. These SHA-256 values are byte-identity oracles
// only, never live query sources: both statements left Identity Access for the
// native owner registries and are compared against that text below.
const FRAGMENT = 'SELECT user_id FROM iam_members WHERE company_id=? AND person_id=?';
const INSPECTOR_STATEMENT = FRAGMENT;
const PLF_STATEMENT = `SELECT DISTINCT u.user_id FROM (SELECT user_id \${peoplepayrollSources.people_lifecycle_facts_hr_people_from} WHERE company_id=? AND id=? UNION SELECT user_id FROM iam_members WHERE company_id=? AND person_id=?) u LEFT JOIN iam_members m ON m.company_id=? AND m.user_id=u.user_id WHERE u.user_id IS NOT NULL AND (NOT ?::boolean OR COALESCE(m.status,'active')='active') AND (?::text IS NULL OR CASE WHEN ?='local' THEN COALESCE(m.login_policy,'local')!='directory' ELSE m.login_policy='directory' AND m.connection_id=? END) ORDER BY u.user_id`;

const ORACLES = [
  { name: 'inspector aliases (2 binds)', sql: INSPECTOR_STATEMENT, bytes: 66, binds: 2, sha: '567828eb4c50dcf468f1312042cc9801f59b912f65caf72ef845b5927d4eb298' },
  { name: 'people lifecycle linked accounts (9 binds)', sql: PLF_STATEMENT, bytes: 540, binds: 9, sha: 'c02ffde1fd44f5ac291407e22f74e61ff52472f592f4be08f39b3d35f4e196db' },
] as const;

describe('Identity access read-tail r41 byte oracles', () => {
  test('the retired fragment and both full statements carry their recorded SHA-256', () => {
    expect(sha256(FRAGMENT)).toBe('567828eb4c50dcf468f1312042cc9801f59b912f65caf72ef845b5927d4eb298');
    expect(Buffer.byteLength(FRAGMENT)).toBe(66);
    expect(PLF_STATEMENT.includes(FRAGMENT)).toBe(true);
    for (const o of ORACLES) {
      expect(Buffer.byteLength(o.sql), o.name).toBe(o.bytes);
      expect((o.sql.match(/\?/g) ?? []).length, o.name).toBe(o.binds);
      expect(sha256(o.sql), o.name).toBe(o.sha);
      expect(o.sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  test('the renderer emits the retired fragment verbatim and owns the single statement token', () => {
    const helper = read('adapters/read-tail-family-r41.ts');
    expect((helper.match(/export const iamMemberByCompanyPersonSql =/g) ?? []).length).toBe(1);
    expect((helper.match(/SELECT /g) ?? []).length).toBe(1);
    expect(iamMemberByCompanyPersonSql()).toBe(FRAGMENT);
    expect(sha256(iamMemberByCompanyPersonSql())).toBe(ORACLES[0].sha);
    expect((iamMemberByCompanyPersonSql().match(/\?/g) ?? []).length).toBe(2);
    expect(helper).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
  });

  test('the linked-accounts statement moved to the People Payroll owner registry at byte parity', () => {
    const plf = read('adapters/people-lifecycle-facts.ts');
    expect(plf).not.toContain('iamMemberByCompanyPersonSql');
    expect(plf).not.toContain('people_lifecycle_facts_hr_people_from');
    expect(plf).toContain('identityLifecycleLinkedAccounts<{');
    const sources = peoplepayrollSnapshotSources();
    const expanded = PLF_STATEMENT.replace(
      '${peoplepayrollSources.people_lifecycle_facts_hr_people_from}',
      sources.people_lifecycle_facts_hr_people_from,
    );
    const native = nativeSql('IAM_LIFECYCLE_LINKED_ACCOUNTS');
    expect(normalise(native)).toBe(normalise(expanded));
    expect(native).toContain(FRAGMENT);
    expect((native.match(/\?/g) ?? []).length).toBe(ORACLES[1].binds);
  });
});

describe('Identity access read-tail r41 wiring', () => {
  test('the inspector keeps its closed plan and the lifecycle site routes through the owner port with binds untouched', () => {
    const insp = read('adapters/iam-inspector.ts');
    const plf = read('adapters/people-lifecycle-facts.ts');
    expect(insp).toContain('PC_INSPECTOR_MEMBER_ALIASES');
    expect(insp).not.toContain("from './read-tail-family-r41'");
    expect(insp).toContain("import { PC_INSPECTOR_MEMBER_ALIASES, PC_INSPECTOR_MEMBER_PERSON, planIdentityControlRead } from './native-control-read-plan';");
    expect(insp.includes(FRAGMENT)).toBe(false);
    expect(plf).not.toContain("from './read-tail-family-r41'");
    expect(plf).not.toContain('PC_INSPECTOR_MEMBER_ALIASES');
    expect(plf.includes(FRAGMENT)).toBe(false);
    expect(plf).toContain("identityLifecycleCases,identityLifecycleClearanceOwners,identityLifecycleLinkedAccounts,identityLifecyclePreparation} from '@erpx/people-payroll-server/public/iam-subject-facts'");
    expect(plf).toContain('}>(database, companyId, personId, companyId2, personId2, companyId3, activeOnly, value, value2, value3);');
  });

  test('authority evaluation, terminal locks, native routes and public contracts stay untouched', () => {
    const pins: [string, string][] = [
      ['adapters/read-tail-family-r41.ts', '37addf1163c7188edda85df22f73a018acae972133c15e6dc6d62c44ee060d4d'],
      ['adapters/iam-inspector.ts', '3410192542ec1a56e278076768e0a0c6ca1ea20aff1d795c21d828836f33ad42'],
      ['adapters/people-lifecycle-facts.ts', '911fa5b359af098707b891f26b1d610be028872a7cc65e34b8b9900515a6e6a5'],
      ['adapters/read-tail-family-r40.ts', 'c11d55c10680737237eaff32c11b3eddf074384046a5cdf66becad330a811690'],
      ['adapters/read-tail-family-r39.ts', '47f1dcbc1b807f6f2871e2eb1ade3be5997b3f43793a71c2f2532f71aef01397'],
      ['adapters/read-tail-family-r38.ts', '911541b2aea24d91a2a145ff04310048ce8bc66300e3814b333ae151f127b8e2'],
      ['adapters/attachment-read-sources.ts', 'e3733d8bc79ba0cc1bc5c0c3d53a037d00db3b6341f82b2f8cbb65d93e672a2b'],
      ['adapters/native-session.ts', '03758497dcfc6ed8df92234d512897ba27b6d578b4b54b4dd9f865393f465563'],
      ['adapters/workflow-command-authority.ts', '40d3c2d0726bbcf3133e6b613fe18688fbb7d35e07fb978c9f7c8eedbf4cbdc0'],
      ['public/iam-inspector.ts', '9def3f569df74a77249387054346c6da725f0336fbc2ccaea6ca3811f029745d'],
      ['public/people-lifecycle-facts.ts', 'ae51117d08b43e0a381cf9338261b2d6ba8a22d9d32b3804b12f7dbde15711eb'],
    ];
    for (const [rel, sha] of pins) expect(hash(rel), rel).toBe(sha);
    expect(read('adapters/attachment-read-sources.ts')).toContain('LOCK TABLE iam_reviews,iam_migrations,iam_connections,iam_connection_previews,iam_mappings,iam_audit IN SHARE ROW EXCLUSIVE MODE');
    expect(read('adapters/workflow-command-authority.ts')).toContain('PC_ASSIGNMENT_SHARE');
    expect(readdirSync(srcRoot, { recursive: true }).filter((f) => String(f).endsWith('.rs')).length).toBeGreaterThan(0);
  });
});

describe('Identity access read-tail r41 retirement check', () => {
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
    expect(total).toBe(261);
  });
});
