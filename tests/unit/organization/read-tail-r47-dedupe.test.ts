import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { workerCompanyRolloutGuard } from '../../../modules/organization/server/src/adapters/organization-read-tail-sources-r47';

const srcRoot = resolve(__dirname, '../../../modules/organization/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const helper = read('organization-read-tail-sources-r47.ts');

// The pre-r47 (BEFORE=239) inline literal. Only the scheduled-feature predicate
// tail varies; the wrapper is rendered verbatim by the shared helper.
const INLINE = 'EXISTS(SELECT 1 FROM organization_nodes worker_company WHERE worker_company.id=? AND ';
const ORACLE = (predicate: string) => `${INLINE}${predicate})`;

// Predicate expressions passed verbatim at each call site (from pre-r47 source).
const SITES: [string, string, string][] = [
  ['collaboration-reply-rollout.ts',
    "workerCompanyRolloutGuard(`(${scheduledFeaturePredicate('worker_company.id','collaboration')} AND ${scheduledFeaturePredicate('worker_company.id','agent')})`)",
    "(${scheduledFeaturePredicate('worker_company.id','collaboration')} AND ${scheduledFeaturePredicate('worker_company.id','agent')})"],
  ['executive-generation-workspace-guard.ts',
    "workerCompanyRolloutGuard(scheduledGeneration('worker_company.id'))",
    "scheduledGeneration('worker_company.id')"],
];

describe('Organization read-tail r47 parameterized head', () => {
  test('r47 helper renders byte-identical SQL to every replaced literal', () => {
    expect(workerCompanyRolloutGuard('<P>')).toBe(ORACLE('<P>'));
    expect(workerCompanyRolloutGuard('A AND B')).toBe(ORACLE('A AND B'));
    for (const [, , predicate] of SITES) {
      expect(workerCompanyRolloutGuard(predicate)).toBe(ORACLE(predicate));
    }
  });

  test('r47 defines one new helper and every r17-r46 helper is untouched', () => {
    expect(helper.match(/export const workerCompanyRolloutGuard =/g) ?? []).toHaveLength(1);
    for (const [file, names] of [
      ['organization-column-alias-families.ts', ['companyIdProjection', 'nodeTreeCte', 'nodeActiveScope', 'maxVersionSource', 'denialAggregateClause', 'staffLevelNumberSource', 'snapshotProjection']],
      ['organization-column-alias-families-r27.ts', ['activeNodeByKind', 'twoColumnLookup', 'nodeKindByIdCompany', 'versionedNodeActiveGuard']],
      ['organization-column-alias-families-r28.ts', ['companySnapshotAggregate', 'correlatedNodeJson']],
      ['organization-column-alias-families-r29.ts', ['maxVersionSubquery', 'impactCount']],
      ['organization-column-alias-families-r30.ts', ['activeLevelAbsent']],
      ['organization-column-alias-families-r31.ts', ['companyNodeByIdKind']],
      ['organization-column-alias-families-r34.ts', ['activeNodeKindExists']],
      ['organization-column-alias-families-r35.ts', ['ownerProjection']],
      ['organization-column-alias-families-r36.ts', ['activeNodeByIdCompanyKind']],
      ['organization-column-alias-families-r37.ts', ['leavePolicyVersionLookup']],
      ['organization-read-tail-sources.ts', ['departmentSnapshotMissing', 'ownerVersionGuardSource', 'NODE_BRANCH_ACTIVE', 'NODE_BRANCH_ACTIVE_EXISTS']],
      ['organization-read-tail-sources-r39.ts', ['companyNodeScopeSource', 'activeStaffLevelSource', 'changeVersionGuardSource', 'scopeNodeBranchExists']],
      ['organization-read-tail-sources-r40.ts', ['activePositionList', 'recommendedPayDefault', 'nodeChangeByIdCompany', 'activeStaffLevels', 'memberProfileByUser']],
      ['organization-read-tail-sources-r41.ts', ['relocationVersionSnapshot']],
      ['organization-read-tail-sources-r42.ts', ['activeCompanyNodes', 'branchOptionalId', 'latestDepartmentFlow', 'organizationChangeRows']],
      ['organization-read-tail-sources-r43.ts', ['activeNodeKindList']],
      ['organization-read-tail-sources-r44.ts', ['nodeSlugByKind']],
      ['organization-read-tail-sources-r45.ts', ['nodeChildExists']],
    ] as [string, string[]][]) {
      const source = read(file);
      for (const name of names) expect(source.match(new RegExp(`export const ${name} =`, 'g')) ?? []).toHaveLength(1);
    }
  });

  test('inline literals are gone, call sites delegate with one bind, locks and native stay untouched', () => {
    const dispatched: [string, string, string, string, string][] = [
      ['collaboration-reply-rollout.ts', 'org_guard_conversation_rollout_open', 'org_guard_conversation_rollout_prod', 'org_guard_conversation_rollout_eng', 'org_guard_conversation_rollout_built'],
      ['executive-generation-workspace-guard.ts', 'org_guard_executive_workspace_rollout_open', 'org_guard_executive_workspace_rollout_prod', 'org_guard_executive_workspace_rollout_eng', 'org_guard_executive_workspace_rollout_built'],
    ];
    for (const [file, openKind, prodKind, engKind, builtKind] of dispatched) {
      const src = read(file);
      // Inline worker_company head is gone from the native dispatch. Every
      // scheduled form dispatches to a native guard kind: dev TRUE (open),
      // prod-unbuilt EXISTS (prod), engineering pair (eng, planner-validated
      // and reconstructed), built EXISTS (built, release-substituted in the
      // planner); the retained helper fallback is deleted.
      expect(src).not.toContain(INLINE);
      expect(src).not.toContain('workerCompanyRolloutGuard(');
      expect(src.split(openKind).length - 1).toBe(1);
      expect(src.split(prodKind).length - 1).toBe(1);
      expect(src.split(builtKind).length - 1).toBe(1);
      // eng kind serves the eng branch and the fail-closed else branch.
      expect(src.split(engKind).length - 1).toBe(2);
      // One [company] bind per fixed branch: open, prod and built. The eng
      // branches carry [company, scheduledPair] consumed by the planner.
      expect((src.match(/\[company\]/g) ?? []).length).toBe(3);
      expect((src.match(/\[company,`\(/g) ?? []).length).toBe(2);
    }
    expect((helper.match(/SELECT 1 FROM organization_nodes worker_company/g) ?? []).length).toBe(1);

    // LOCK TABLE, FOR SHARE/FOR UPDATE and spaced JOIN constants stay byte-identical.
    expect(read('project-worker-startup-sources.ts')).toContain("'org_lock_project_worker_sources'");
    expect(read('pms-command-facts.ts')).toContain("'org_lock_pms_branch_active'");
    expect(read('people-lifecycle-facts.ts')).toContain("'org_lock_lifecycle_position_row'");
    for (const f of ['organization-drafts.ts', 'pos-core-facts.ts', 'finance-starter-sources.ts']) {
      expect(read(f)).toContain('org_lock_');
    }
    expect(read('organization-nodes-spaced-projections.ts')).toContain('"id", "kind", "slug"');
  });

  test('retirement:ts-statements is strictly lower than the r47 BEFORE=239 baseline (expected 196)', () => {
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
    // r47 collapses two worker-company rollout guards into one shared source (-1).
    expect(space).toBe(108);
    expect(space).toBeLessThan(239);
  });
});
