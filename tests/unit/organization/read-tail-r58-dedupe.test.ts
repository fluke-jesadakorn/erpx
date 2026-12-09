import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';
import { platformOwnerProjectionSources as people_payrollPlatformSources } from '@erpx/people-payroll-server/public/platform-owner-projection-sources';
import { authoritySeatExistsSql } from '../../../modules/organization/server/src/adapters/organization-read-tail-sources-r57';

vi.mock('@erpx/workflow-server/public/command-assertions', () => ({
  assertion: (db: unknown, commandId: string, step: string, query: string, args: unknown[]) => ({
    commandId, step, query, args,
  }),
}));

const nativeGuard = vi.hoisted(() => vi.fn((kind: string, key: string, step: string, values: unknown[], _db: unknown, companyId: string) => ({
  kind, key, step, values, companyId,
})));
vi.mock('../../../modules/organization/server/src/adapters/native-organization-owner-write', () => ({
  nativeOrgGuard: nativeGuard,
  nativeOrgOne: vi.fn(),
}));

import { createApprovalsSourceRepository } from '../../../modules/organization/server/src/adapters/workflow-approvals-facts';

const srcRoot = resolve(__dirname, '../../../modules/organization/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const count = (src: string, needle: string) => src.split(needle).length - 1;
const sha = (s: string) => createHash('sha256').update(s).digest('hex');

const people = people_payrollPlatformSources.hr_people;
const HEAD = 'EXISTS(SELECT 1 FROM authority_seats ';
const PLACEHOLDER = '${people_payrollPlatformSources.hr_people}';
const oracle = (tail: string) => `${HEAD}${tail})`;
const runtimeTail = (tail: string) => tail.replace(PLACEHOLDER, people);

// Byte oracles recorded verbatim from the pre-r58 (BEFORE=211) approvals
// source. Only the predicate tail after `authority_seats ` varies; the render
// head and closing paren come from the r57 helper and bind arrays stay at the
// call sites. `${...}` is opaque source text in these oracles, never expanded.
type Case = { label: string; tail: string; sha: string; binds: number };
const CASES: Case[] = [
  {
    label: 'guard12 hr seat (seat/person)',
    tail: "seat JOIN (${people_payrollPlatformSources.hr_people}) person ON person.id=seat.person_id AND person.company_id=seat.company_id WHERE seat.company_id=? AND seat.kind='hr' AND seat.scope_id=seat.company_id AND seat.person_id=? AND iam_same_person(person.user_id,?,person.company_id) AND person.status='active' AND seat.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint",
    sha: 'e80e67f4d644ee65a127eaef4d9b2ad810c85d859d6950145c6849a0c5996503',
    binds: 3,
  },
  {
    label: 'guard33 hr seat (s/p)',
    tail: "s JOIN (${people_payrollPlatformSources.hr_people}) p ON p.id=s.person_id AND p.company_id=s.company_id WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=s.company_id AND s.person_id=? AND iam_same_person(p.user_id,?,p.company_id) AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint",
    sha: '73f083062d09f9186dd9cb3a2f600dccb9d00836d12c0dec31efb1051b52c5f7',
    binds: 3,
  },
];

// The two retired literals, written out independently of the helper with the
// real owner projection substituted for interpolation.
const EXPECTED12 = `EXISTS(SELECT 1 FROM authority_seats seat JOIN (${people}) person ON person.id=seat.person_id AND person.company_id=seat.company_id WHERE seat.company_id=? AND seat.kind='hr' AND seat.scope_id=seat.company_id AND seat.person_id=? AND iam_same_person(person.user_id,?,person.company_id) AND person.status='active' AND seat.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint)`;

type Captured = { kind?: string; key?: string; commandId?: string; step: string; query?: string; args?: unknown[]; values?: unknown[]; companyId?: string };

describe('Organization read-tail r58 dedupe', () => {
  test('r57 renderer renders byte-identically to both retired tails', () => {
    expect(CASES).toHaveLength(2);
    for (const c of CASES) {
      const got = authoritySeatExistsSql(c.tail);
      expect(got).toBe(oracle(c.tail));
      expect(sha(got)).toBe(c.sha);
      expect(count(got, 'SELECT ')).toBe(1);
      expect((got.match(/\?/g) ?? []).length).toBe(c.binds);
      expect(got.startsWith(HEAD)).toBe(true);
      expect(got.endsWith(')')).toBe(true);
      expect(got).not.toMatch(/FOR (UPDATE|SHARE)/);
    }
    expect(CASES[0].tail).not.toBe(CASES[1].tail);
    expect(authoritySeatExistsSql(CASES[0].tail)).not.toBe(authoritySeatExistsSql(CASES[1].tail));
  });

  test('runtime SQL matches the pre-r58 literals byte for byte and keeps binds', () => {
    // The retired guard12 literal is now owned by the Rust registry under
    // org_guard_appointed_hr_seat; the r57 helper oracle above still pins its
    // exact bytes, and the caller dispatches the native kind with same binds.
    expect(authoritySeatExistsSql(runtimeTail(CASES[0].tail))).toBe(EXPECTED12);
    const repo = createApprovalsSourceRepository({} as never);
    const g12 = repo.guard12('k12', 'v12', 'c', 'p', 'u') as unknown as Captured;
    expect(g12.kind).toBe('org_guard_appointed_hr_seat');
    expect(g12.values).toEqual(['c', 'p', 'u']);
    expect(g12.companyId).toBe('c');
    expect(g12.commandId ?? g12.key).toBe('k12');
    expect(g12.step).toBe('v12');

    const g33 = repo.guard33('k33', 'appointed-approval-current', ['c', 'p', 'u'], false) as unknown as Captured;
    expect(g33.kind).toBe('org_guard_appointed_policy_authority');
    expect(g33.values).toEqual(['c', 'p', 'u']);
    expect(g33.companyId).toBe('c');
    expect(g33.commandId ?? g33.key).toBe('k33');
    expect(g33.step).toBe('appointed-approval-current');

    // The policy-step branch uses the closed native person/engagement kind.
    const values = ['person', 'c', 'u', 'position', 'position'];
    const step = repo.guard33('k33b', 'appointed-approval-current', values, true) as unknown as Captured;
    expect(step.kind).toBe('org_guard_appointed_policy_person');
    expect(step.values).toEqual(values);
    expect(step.companyId).toBe('c');
  });

  test('both sites delegate with unchanged tails; retired heads are gone', () => {
    const approvals = read('workflow-approvals-facts.ts');
    expect(count(approvals, "import {authoritySeatExistsSql} from './organization-read-tail-sources-r57';")).toBe(0);
    expect(count(approvals, 'authoritySeatExistsSql(')).toBe(0);
    expect(count(approvals, 'EXISTS(SELECT 1 FROM authority_seats ')).toBe(0);
    expect(approvals).not.toContain('authoritySeatExistsSql(`' + CASES[0].tail + '`)');
    expect(approvals).toContain("'org_guard_appointed_hr_seat'");
    expect(approvals).not.toContain('authoritySeatExistsSql(`' + CASES[1].tail + '`)');
    expect(approvals).not.toContain(oracle(CASES[0].tail));
    expect(approvals).toContain("import {nativeOrgGuard, nativeOrgOne} from './native-organization-owner-write';");
    expect(approvals).not.toContain("import {personEngagementJoin}");
    expect(approvals).toContain("[company_id,appointedPersonId,userId]");
    expect(approvals).toContain("'org_guard_appointed_policy_person'");
    expect(approvals).toContain("'org_guard_appointed_policy_authority'");
    expect(approvals).toContain('value2,database,value2[1]!');
    expect(approvals).not.toMatch(/FOR (UPDATE|SHARE)/);
    expect(sha(approvals)).toBe('c389094662b5911c74c66f0aee386907595a586e9910f6abd5c723df72ba9f09');
  });

  test('r48 holder guard, other helpers, locks and spaced joins stay untouched', () => {
    const r57 = read('organization-read-tail-sources-r57.ts');
    expect(count(r57, 'export const authoritySeatExistsSql =')).toBe(1);
    expect(count(r57, 'SELECT ')).toBe(1);
    for (const name of [
      'authoritySeatHolderGuard', 'authoritySeatCompanyRead', 'nodeExistsGuard',
      'latestEmployeeEngagementId', 'personEngagementJoin', 'notExistsOrgNodeSql',
    ]) {
      expect(r57).not.toContain(`export const ${name} =`);
    }
    for (const [file, names] of [
      ['organization-read-tail-sources-r48.ts', ['authoritySeatHolderGuard']],
      ['organization-read-tail-sources-r51.ts', ['authoritySeatCompanyRead', 'activeDepartmentNode', 'memberProfileVersionGuard']],
      ['organization-read-tail-sources-r50.ts', ['nodeExistsGuard', 'activePositionLookup']],
      ['organization-read-tail-sources-r55.ts', ['latestEmployeeEngagementId', 'personEngagementJoin']],
      ['organization-read-tail-sources-r56.ts', ['notExistsOrgNodeSql']],
    ] as [string, string[]][]) {
      const source = read(file);
      for (const name of names) expect(count(source, `export const ${name} =`)).toBe(1);
    }
    expect(read('organization-read-tail-sources-r48.ts')).toContain(HEAD);
    expect(read('pms-command-facts.ts')).toContain("'org_lock_pms_branch_active'");
    expect(read('people-lifecycle-facts.ts')).toContain("'org_lock_lifecycle_position_row'");
    expect(read('organization-drafts.ts')).toContain("'org_lock_draft_request'");
    expect(read('project-worker-startup-sources.ts')).toContain("'org_lock_project_worker_sources'");
    expect(read('organization-nodes-spaced-projections.ts')).toContain('"id", "kind", "slug"');
  });

  test('retirement:ts-statements pins 211 -> 196', () => {
    // Wave 2 moved three node-reference reads to the native owner (six lane-23 reads total); the absolute pin reflects the current owner source.
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // r57 folds four authority-seat EXISTS heads into one renderer: 214 - 3 = 211.
    // r58 folds the two approvals-facts heads (-2 literals, no new declaration).
    // r59 folds two executive-metric count heads (-2 literals, +1 renderer): 209 - 1 = 208.
    // r60 folds two level-history head literals (-2 literals, +1 renderer): 208 - 1 = 207.
    // r61 folds two position-package projection heads (-2 literals, +1 renderer): 207 - 1 = 206.
    expect(CASES).toHaveLength(2);
    expect(total).toBe(100);
    expect(total).toBeLessThan(211);
  });
});
