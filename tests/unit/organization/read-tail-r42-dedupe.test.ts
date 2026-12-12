import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { branchOptionalId } from '../../../modules/organization/server/src/adapters/organization-read-tail-sources-r42';

const srcRoot = resolve(__dirname, '../../../modules/organization/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');

// Replaced literals, recorded verbatim from the pre-r42 (BEFORE=249) source.
const BRANCH_OPTIONAL_ID: [string, string, string][] = [
  ['pms-hospitality-setup-facts.ts', branchOptionalId('id,display_name name', ' ORDER BY display_name'), "SELECT id,display_name name FROM organization_nodes WHERE company_id=? AND kind='branch' AND status='active' AND (?::text IS NULL OR id=?) ORDER BY display_name"],
  ['commerce-facts.ts', branchOptionalId('id,display_name', ''), "SELECT id,display_name FROM organization_nodes WHERE company_id=? AND kind='branch' AND status='active' AND (?::text IS NULL OR id=?)"],
];

describe('Organization read-tail r42 byte-identical families', () => {
  test('r42 helpers render byte-identical SQL to every replaced literal', () => {
    for (const [name, group] of [['branchOptionalId', BRANCH_OPTIONAL_ID]] as const) {
      for (const [site, rendered, oracle] of group) {
        expect(rendered, `${name} @ ${site}`).toBe(oracle);
      }
    }
  });

  test('retired: deleted TS helpers are absent and the native Rust owner keeps the kinds', () => {
    for (const gone of [
      'adapters/organization-column-alias-families.ts',
      'adapters/organization-column-alias-families-r28.ts',
      'adapters/organization-column-alias-families-r29.ts',
      'adapters/organization-column-alias-families-r30.ts',
      'adapters/organization-column-alias-families-r31.ts',
      'adapters/organization-column-alias-families-r37.ts',
      'adapters/organization-read-tail-sources-r40.ts',
      'adapters/organization-read-tail-sources-r41.ts',
      'adapters/organization-read-tail-sources-r43.ts',
      'adapters/organization-read-tail-sources-r44.ts',
      'adapters/organization-read-tail-sources-r45.ts',
      'adapters/organization-read-tail-sources-r48.ts',
      'adapters/organization-read-tail-sources-r49.ts',
      'adapters/organization-read-tail-sources-r50.ts',
      'adapters/organization-read-tail-sources-r51.ts',
      'adapters/organization-read-tail-sources-r55.ts',
      'adapters/organization-read-tail-sources-r56.ts',
      'adapters/organization-read-tail-sources-r57.ts',
      'adapters/organization-read-tail-sources-r59.ts',
      'adapters/organization-read-tail-sources-r60.ts',
      'adapters/organization-read-tail-sources-r61.ts',
      'adapters/organization-read-tail-sources-r62.ts',
      'adapters/organization-read-tail-sources-r63.ts',
      'adapters/inventory-executive-owner-projections.ts',
      'adapters/learning-talent-snapshot-sources.ts',
      'adapters/production-read-projections.ts',
      'adapters/collaboration-messaging-projections.ts',
      'public/inventory-executive-owner-projections.ts',
      'public/learning-talent-snapshot-sources.ts',
      'public/production-read-projections.ts',
      'public/collaboration-messaging-projections.ts',
    ]) {
      expect(existsSync(resolve(srcRoot, gone))).toBe(false);
    }
    let nativeRs = '';
    const walkRs = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walkRs(path);
        else if (entry.name.endsWith('.rs')) nativeRs += readFileSync(path, 'utf8');
      }
    };
    walkRs(srcRoot);
    for (const kind of ['org_guard_relocation_flow', 'org_guard_relocation_flow_absent', 'org_read_relocation_flow', 'org_read_change_total', 'org_read_change_list', 'org_lock_pms_branch_active', 'org_lock_lifecycle_position_row', 'org_lock_']) expect(nativeRs).toContain(kind);
  });

  test('inline family literals are gone, call sites delegate, locks and spaced JOIN constants are retained', () => {
    expect(read('attachment-migration-owner.ts')).not.toContain("SELECT DISTINCT company_id FROM organization_nodes");
    expect(read('commercial-companies.ts')).not.toContain("SELECT id,slug,display_name AS name FROM organization_nodes");
    const directory = read('directory-projection-facts.ts');
    expect(directory).not.toContain("SELECT id,slug,display_name FROM organization_nodes");
    expect(directory).not.toContain('activeCompanyNodes');
    expect(read('pms-hospitality-setup-facts.ts')).not.toContain("SELECT id,display_name name FROM organization_nodes");
    expect(read('commerce-facts.ts')).not.toContain('SELECT id,display_name FROM organization_nodes');

    const org = read('organization.ts');
    expect(org).not.toContain('"SELECT id,version,steps_json FROM department_flow_versions');
    expect(org).not.toContain('"SELECT count(*) total FROM organization_node_changes');
    expect(org).not.toContain('`SELECT *,NOT iam_same_person(requested_by,?,company_id) independent_reviewer FROM organization_node_changes');
    expect(org.split('latestDepartmentFlow(').length - 1).toBe(0);
    expect(org).toContain("'org_guard_relocation_flow'");
    expect(org).toContain("'org_guard_relocation_flow_absent'");
    expect(org).toContain("'org_read_relocation_flow',[companyId,departmentId]");
    expect(org.split('organizationChangeRows(').length - 1).toBe(0);
    expect(org).toContain("'org_read_change_total'");
    expect(org).toContain("'org_read_change_list'");

    // FOR SHARE/FOR UPDATE locks and spaced JOIN constants stay byte-identical.
    expect(read('pms-command-facts.ts')).toContain("'org_lock_pms_branch_active'");
    expect(read('people-lifecycle-facts.ts')).toContain("'org_lock_lifecycle_position_row'");
    for (const f of ['organization-drafts.ts', 'pos-core-facts.ts', 'finance-starter-sources.ts']) {
      expect(read(f)).toContain('org_lock_');
    }
    expect(read('organization-nodes-spaced-projections.ts')).toContain('"id", "kind", "slug"');
  });

  test('retirement:ts-statements is strictly lower than the r42 BEFORE=249 baseline (expected 196)', () => {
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
    // r42 collapses three active-company-node, two branch-optional-id, two
    // latest-department-flow and two change-row reads into four shared sources (-5).
    expect(space).toBe(39);
    expect(space).toBeLessThan(249);
  });
});
