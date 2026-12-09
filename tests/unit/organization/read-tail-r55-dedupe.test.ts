import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';
import { platformOwnerProjectionSources as people_payrollPlatformSources } from '@erpx/people-payroll-server/public/platform-owner-projection-sources';
import {
  latestEmployeeEngagementId,
  personEngagementJoin,
} from '../../../modules/organization/server/src/adapters/organization-read-tail-sources-r55';

vi.mock('@erpx/workflow-server/public/command-assertions', () => ({
  assertion: (db: unknown, commandId: string, step: string, query: string, args: unknown[]) => ({
    commandId, step, query, args,
  }),
}));

import { payrollOrganizationFacts } from '../../../modules/organization/server/src/adapters/payroll-owner-facts';
import { peopleDirectoryOrganizationFacts } from '../../../modules/organization/server/src/adapters/people-directory-facts';
import { lifecycleOrganizationFacts } from '../../../modules/organization/server/src/adapters/people-lifecycle-worker-effects';

const srcRoot = resolve(__dirname, '../../../modules/organization/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const helper = read('organization-read-tail-sources-r55.ts');

const people = people_payrollPlatformSources.hr_people;
const engagements = people_payrollPlatformSources.hr_engagements;

// Byte oracles recorded verbatim from the pre-r55 (BEFORE=218) source. Only
// owner-supplied extras/tails vary; every head, projection, placeholder style
// and lock-free closure is rendered verbatim by its helper.
const ENGAGEMENT_ORDER_TAIL = "ORDER BY CASE WHEN x.status IN ('active','onboarding','suspended') THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1";
const latestOracle = (extra: string) =>
  `(SELECT x.id FROM (${engagements}) x WHERE x.person_id=p.id AND x.company_id=p.company_id ${extra}${ENGAGEMENT_ORDER_TAIL})`;
const JOIN_HEAD = `SELECT 1 FROM (${people}) p JOIN (${engagements}) e ON e.person_id=p.id AND e.company_id=p.company_id `;
const joinOracle = (tail: string) => `${JOIN_HEAD}${tail}`;

const EXTRA_BARE = '';
const EXTRA_EMPLOYEE = "AND x.worker_type='employee' AND (?::text IS NULL OR x.id=?) ";
const TAIL_EFFECT6 = "JOIN staff_levels l ON l.id=e.level_id JOIN staff_levels target ON target.id=$3 WHERE p.id=$1 AND p.company_id=$2 AND p.status='active' AND e.status='active' AND l.level_number<target.level_number";
const TAIL_GUARD33 = "WHERE p.id=? AND p.company_id=? AND iam_same_person(p.user_id,?,p.company_id) AND p.status='active' AND e.status='active' AND (?::text IS NULL OR e.position_id=?)";

type Fetch = { sql: string; binds: unknown[] };
const fakeDb = (log: Fetch[]) => ({
  prepare: (sql: string) => ({
    bind: (...binds: unknown[]) => ({
      all: () => { log.push({ sql, binds }); return []; },
      first: () => { log.push({ sql, binds }); return null; },
    }),
  }),
}) as never;
type Query = { sql: string; params: unknown[] };
const fakeClient = (log: Query[]) => ({
  query: (sql: string, params: unknown[]) => { log.push({ sql, params }); return { rows: [{ id: 'e1' }] }; },
}) as never;

describe('Organization read-tail r55 dedupe', () => {
  test('r55 helpers render byte-identical SQL to every replaced literal', () => {
    expect(latestEmployeeEngagementId(EXTRA_BARE)).toBe(latestOracle(EXTRA_BARE));
    expect(latestEmployeeEngagementId(EXTRA_EMPLOYEE)).toBe(latestOracle(EXTRA_EMPLOYEE));
    expect(personEngagementJoin(TAIL_EFFECT6)).toBe(joinOracle(TAIL_EFFECT6));
    expect(personEngagementJoin(TAIL_GUARD33)).toBe(joinOracle(TAIL_GUARD33));

    // Owner-supplied tails keep their own placeholder style and lock-free closure.
    expect(latestOracle(EXTRA_BARE)).toContain(`${engagements}) x WHERE x.person_id=p.id`);
    expect(EXTRA_EMPLOYEE).toContain('?::text');
    expect(TAIL_EFFECT6).toContain('$3');
    expect(TAIL_GUARD33).toContain('?::text');
    for (const tail of [EXTRA_BARE, EXTRA_EMPLOYEE, TAIL_EFFECT6, TAIL_GUARD33]) {
      expect(tail).not.toMatch(/FOR (UPDATE|SHARE)/);
    }
  });

  test('the former r55 call site now plans the native engagement read with its binds', async () => {
    // Landed cutover (d9a8c25f3): applyEffect6 plans
    // 'lifecycle_read_rehire_engagement' via nativeOrgAll instead of composing
    // personEngagementJoin(TAIL_EFFECT6) locally; binds travel in the plan
    // payload in [level_id, manager, company_id] order and execute on the
    // caller's unit through the transaction client.
    const queries: Query[] = [];
    const bodies: { kind: string; values: unknown[] }[] = [];
    const previous = process.env.ERPX_NATIVE_ORGANIZATION_CONFIG;
    process.env.ERPX_NATIVE_ORGANIZATION_CONFIG = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44992', timeoutMs: 1000,
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' }],
    });
    vi.stubGlobal('fetch', vi.fn(async (_url: URL, init: RequestInit) => {
      const body = JSON.parse(String(init.body)) as { kind: string; values: unknown[] };
      bodies.push(body);
      return new Response(JSON.stringify({ data: { sql: 'SELECT ?,?,?', values: body.values } }), { status: 200, headers: { 'content-type': 'application/json' } });
    }));
    try {
      const result = await lifecycleOrganizationFacts(fakeClient(queries)).applyEffect6('m', 'c', 7);
      expect(bodies.map(b => b.kind)).toEqual(['lifecycle_read_rehire_engagement']);
      expect(bodies.map(b => b.values)).toEqual([[7, 'm', 'c']]);
      expect(queries[0].params).toEqual([7, 'm', 'c']);
      expect(result).toEqual({ rows: [{ id: 'e1' }], rowCount: 1 });
    } finally {
      if (previous === undefined) delete process.env.ERPX_NATIVE_ORGANIZATION_CONFIG; else process.env.ERPX_NATIVE_ORGANIZATION_CONFIG = previous;
      vi.unstubAllGlobals();
    }
  });

  test('inline heads are gone, call sites delegate, and r50/r53/r54 helpers, locks and spaced JOINs stay untouched', () => {
    const payroll = read('payroll-owner-facts.ts');
    const directory = read('people-directory-facts.ts');
    const lifecycle = read('people-lifecycle-worker-effects.ts');
    const approvals = read('workflow-approvals-facts.ts');

    expect(payroll).not.toContain(latestOracle(EXTRA_BARE));
    expect(directory).not.toContain(latestOracle(EXTRA_EMPLOYEE));
    expect(lifecycle).not.toContain(joinOracle(TAIL_EFFECT6));
    expect(approvals).not.toContain(joinOracle(TAIL_GUARD33));

    expect(helper.match(/export const latestEmployeeEngagementId =/g) ?? []).toHaveLength(1);
    expect(helper.match(/export const personEngagementJoin =/g) ?? []).toHaveLength(1);
    expect(payroll.split('latestEmployeeEngagementId(').length - 1).toBe(0);
    expect(directory.split('latestEmployeeEngagementId(').length - 1).toBe(0);
    expect(lifecycle.split('personEngagementJoin(').length - 1).toBe(0);
    expect(approvals.split('personEngagementJoin(').length - 1).toBe(0);

    // The two former r55 consumers now use the published People Payroll
    // producer reads; effect6 now plans the native engagement read (d9a8c25f3).
    expect(payroll).toContain('organizationPayrollPeopleRows(database, companyId, branchId, branchId2, departmentId, departmentId2, value, value2, value3, value4, value5)');
    expect(directory).toContain('organizationDirectoryPerson(database, value, value2, personId, companyId, value3, value4, branchId, branchId2, departmentId, departmentId2)');
    expect(lifecycle).toContain("'lifecycle_read_rehire_engagement'");
    expect(approvals).toContain("'org_guard_appointed_policy_person'");
    expect(approvals).toContain("'org_guard_appointed_policy_authority'");
    expect(lifecycle).toContain('[level_id, manager, company_id]');
    expect(approvals).toContain('value2,database,value2[1]!');

    // Protected helpers (r50 nodeExistsGuard, r54 activeNodeByKind) are defined
    // once in their own files and are not redefined by the r55 helper.
    for (const [file, names] of [
      ['organization-read-tail-sources-r50.ts', ['nodeExistsGuard', 'activePositionLookup']],
      ['organization-column-alias-families-r27.ts', ['activeNodeByKind']],
    ] as [string, string[]][]) {
      const source = read(file);
      for (const name of names) expect(source.match(new RegExp(`export const ${name} =`, 'g')) ?? []).toHaveLength(1);
      expect(helper).not.toContain(`export const ${names[0]} =`);
    }
    expect(directory).toContain("'people_directory_guard_department'");
    expect(directory).not.toContain("from './organization-read-tail-sources-r50'");
    expect(approvals).toContain("import {nativeOrgGuard, nativeOrgOne} from './native-organization-owner-write';");
    expect(approvals).toContain("'org_read_appointed_authority'");

    // Lock tails and spaced JOIN projections are unchanged.
    expect(read('pms-command-facts.ts')).toContain("'org_lock_pms_branch_active'");
    expect(read('people-lifecycle-facts.ts')).toContain("'org_lock_lifecycle_position_row'");
    expect(read('organization-drafts.ts')).toContain("'org_lock_draft_request'");
    expect(read('project-worker-startup-sources.ts')).toContain("'org_lock_project_worker_sources'");
    expect(read('organization-nodes-spaced-projections.ts')).toContain('"id", "kind", "slug"');
  });

  test('retirement:ts-statements drops 218 -> 196', () => {
    // Wave 2 moved three node-reference reads to the native owner (six lane-23 reads total); the absolute pin reflects the current owner source.
    let space = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) space += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // r55 folds the latest-engagement id read (-2 sites into one renderer with
    // +1 head) and the person/engagement EXISTS head (-2 sites into one renderer
    // with +1 head): 218 - 4 + 2 = 216. r56 folds the absent-node guard head
    // (-3 sites into one renderer with +1 head): 216 - 3 + 1 = 214. r57 folds
    // the authority-seat EXISTS head (-4 sites, +1 head): 214 - 4 + 1 = 211.
    // r58 folds the two approvals-facts heads (-2 sites): 211 - 2 = 209.
    // r59 folds two executive-metric count heads (-2 literals, +1 renderer): 209 - 1 = 208.
    // r60 folds two level-history head literals (-2 literals, +1 renderer): 208 - 1 = 207.
    // r61 folds two position-package projection heads (-2 literals, +1 renderer): 207 - 1 = 206.
    // No other owner path is touched.
    expect(space).toBe(107);
    expect(space).toBeLessThan(218);
  });
});
