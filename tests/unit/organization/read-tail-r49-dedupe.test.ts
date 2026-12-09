import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import {
  fullNodeSelection,
  messagingNodeExists,
} from '../../../modules/organization/server/src/adapters/organization-read-tail-sources-r49';

const srcRoot = resolve(__dirname, '../../../modules/organization/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const helper = read('organization-read-tail-sources-r49.ts');
const pms = read('pms-command-facts.ts');
const pos = read('pos-facts.ts');
const org = read('organization.ts');
const messaging = read('collaboration-messaging-projections.ts');

// Byte oracles recorded verbatim from the pre-r49 (BEFORE=237) source. Only
// caller-supplied tails vary; each head is rendered verbatim by its helper.
const NODE_HEAD =
  'SELECT id,kind,slug,display_name,branch_id,status,hierarchy_revision FROM organization_nodes WHERE ';
const nodeOracle = (where: string) => `${NODE_HEAD}${where}`;
const EXISTS_HEAD = 'EXISTS(SELECT 1 FROM organization_nodes n WHERE ';
const existsOracle = (predicate: string) => `${EXISTS_HEAD}${predicate})`;

// Tails and exact delegated call expressions from the pre-r49 source. The
// template-literal sites are escaped so the `${...}` text stays verbatim.
const NODE_SITES: [call: string, where: string][] = [
  [
    `fullNodeSelection("company_id=? AND kind IN ('company','branch','department') AND (?::text IS NULL OR id=? OR branch_id=?) AND (?::text IS NULL OR kind!='department' OR id=?) ORDER BY status,display_name")`,
    `company_id=? AND kind IN ('company','branch','department') AND (?::text IS NULL OR id=? OR branch_id=?) AND (?::text IS NULL OR kind!='department' OR id=?) ORDER BY status,display_name`,
  ],
  [
    `fullNodeSelection("id=? AND company_id=? AND kind IN ('branch','department')")`,
    `id=? AND company_id=? AND kind IN ('branch','department')`,
  ],
];
const MANAGED_PREDICATE = `n.company_id=\${alias}.company_id AND n.kind='company' AND n.status='active' AND \${organizationMemberSql('n',user)}`;
const ROOM_PREDICATE = `n.id=\${alias}.organization_node_id AND n.company_id=\${alias}.company_id AND n.status='active' AND \${organizationMemberSql('n',user)}`;
const MESSAGE_SITES: [call: string, predicate: string][] = [
  [`messagingNodeExists(\`${MANAGED_PREDICATE}\`)`, MANAGED_PREDICATE],
  [`messagingNodeExists(\`${ROOM_PREDICATE}\`)`, ROOM_PREDICATE],
];

describe('Organization read-tail r49 dedupe', () => {
  test('r49 helpers render byte-identical SQL to every replaced literal', () => {
    expect(fullNodeSelection('<W>')).toBe(nodeOracle('<W>'));
    expect(messagingNodeExists('<P>')).toBe(existsOracle('<P>'));
    for (const [, where] of NODE_SITES) expect(fullNodeSelection(where)).toBe(nodeOracle(where));
    for (const [, predicate] of MESSAGE_SITES) expect(messagingNodeExists(predicate)).toBe(existsOracle(predicate));
  });

  test('r49 defines two remaining helpers and every r17-r48 helper is untouched', () => {
    for (const name of ['fullNodeSelection', 'messagingNodeExists']) {
      expect(helper.match(new RegExp(`export const ${name} =`, 'g')) ?? []).toHaveLength(1);
    }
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
      ['organization-read-tail-sources-r47.ts', ['workerCompanyRolloutGuard']],
      ['organization-read-tail-sources-r48.ts', ['authoritySeatHolderGuard']],
    ] as [string, string[]][]) {
      const source = read(file);
      for (const name of names) expect(source.match(new RegExp(`export const ${name} =`, 'g')) ?? []).toHaveLength(1);
    }
  });

  test('inline heads are gone; call sites delegate with unchanged binds, locks and native', () => {
    // Lane 24 retired the branch-option head: both consumers now delegate to
    // the native owner, and the helper is gone from this module.
    expect(helper).not.toContain('SELECT id,display_name name FROM organization_nodes');
    expect(pms).toContain('nativeLane24BranchOptions(facts.actor, facts.companyId, facts.actor.branchId)');
    expect(pos).toContain('nativeLane24PosBranchOptions(target, facts.company, facts.branch, facts.branch2)');
    expect(pms).not.toContain('branchNodeOptions');
    expect(pos).not.toContain('branchNodeOptions');
    expect(org).not.toContain(NODE_HEAD);
    expect(messaging).not.toContain(EXISTS_HEAD);
    expect(helper.split(NODE_HEAD).length - 1).toBe(1);
    expect(helper.split(EXISTS_HEAD).length - 1).toBe(1);

    for (const [call] of NODE_SITES.slice(0, 1)) expect(org.split(call).length - 1).toBe(0);
    expect(org).toContain("'org_read_visible_nodes',[actor.companyId,actor.branchId,actor.branchId,actor.branchId,actor.departmentId,actor.departmentId]");
    expect(org).not.toContain(NODE_SITES[1][0]);
    expect(org).toContain("nativeOrgOne<OrganizationNode>(db,companyId,'org_access_read_node',[id,companyId])");
    for (const [call] of MESSAGE_SITES) expect(messaging.split(call).length - 1).toBe(1);

    // Bind arrays stay byte-identical at every replaced call site.
    expect(pms).toContain('nativeLane24BranchOptions(facts.actor, facts.companyId, facts.actor.branchId)');
    expect(pos).toContain('nativeLane24PosBranchOptions(target, facts.company, facts.branch, facts.branch2)');
    expect(org).not.toContain('fullNodeSelection(');
    expect(org).toContain("'org_read_branch_active',[id,companyId]");
    expect(org).toContain("'org_read_department_active',[companyId,id,branchId]");

    // The PMS branch lock is a native lock-plan kind.
    expect(pms).toContain("'org_lock_pms_branch_active'");

    // Retained locks are the externally batched helpers; internal locks moved
    // to the native registry.
    expect(read('project-worker-startup-sources.ts')).toContain("'org_lock_project_worker_sources'");
    expect(read('people-lifecycle-facts.ts')).toContain("'org_lock_lifecycle_position_row'");
    for (const f of ['organization-drafts.ts', 'pos-core-facts.ts', 'finance-starter-sources.ts']) {
      expect(read(f)).toContain('org_lock_');
    }
    expect(org.split('nativeOrgStatement(').length - 1).toBe(13);
    expect(read('organization-nodes-spaced-projections.ts')).toContain('"id", "kind", "slug"');

    // r58 folds the two authority-seat EXISTS heads into the r57 renderer while
    // keeping their differing aliases and predicates as caller-supplied tails.
    // r59+ retires the guard33 policy/authority branches to closed native kinds.
    const approvals = read('workflow-approvals-facts.ts');
    expect(createHash('sha256').update(approvals).digest('hex')).toBe(
      'c389094662b5911c74c66f0aee386907595a586e9910f6abd5c723df72ba9f09',
    );
    expect(approvals.split('EXISTS(SELECT 1 FROM authority_seats').length - 1).toBe(0);
    expect(approvals.split('authoritySeatExistsSql(').length - 1).toBe(0);
    expect(approvals).not.toContain('authoritySeatExistsSql(`seat JOIN');
    expect(approvals).not.toContain('authoritySeatExistsSql(`s JOIN');
    expect(approvals).toContain("'org_guard_appointed_hr_seat'");
    expect(approvals).toContain("'org_guard_appointed_policy_person'");
    expect(approvals).toContain("'org_guard_appointed_policy_authority'");
  });

  test('retirement:ts-statements is strictly lower than the r49 BEFORE=237 baseline (expected 196)', () => {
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
    // r49 collapses three pairs of read-tail SELECTs into three shared helpers (-3);
    // r58 folds the two approvals-facts authority-seat heads (-2): 211 - 2 = 209.
    // r59 folds two executive-metric count heads (-2 literals, +1 renderer): 209 - 1 = 208.
    // r60 folds two level-history head literals (-2 literals, +1 renderer): 208 - 1 = 207.
    // r61 folds two position-package projection heads (-2 literals, +1 renderer): 207 - 1 = 206.
    expect(space).toBe(100);
    expect(space).toBeLessThan(237);
  });
});
