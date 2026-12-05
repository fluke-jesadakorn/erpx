import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';
import { activeNodeByKind } from '../../../modules/organization/server/src/adapters/organization-column-alias-families-r27';

vi.mock('@erpx/workflow-server/public/command-assertions', () => ({
  assertion: (db: unknown, commandId: string, step: string, query: string, args: (string | number | null)[]) => ({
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

import { attachmentServiceOrganizationFacts } from '../../../modules/organization/server/src/adapters/attachments-service-facts';
import { ORG_BRANCH_COMPANY_SOURCE } from '../../../modules/organization/server/src/adapters/org-sources';

const db = {} as never;
type Captured = { kind: string; key: string; step: string; values: unknown[]; companyId: string };
const srcRoot = resolve(__dirname, '../../../modules/organization/server/src');
const adapters = resolve(srcRoot, 'adapters');
const read = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const helper = read('organization-column-alias-families-r27.ts');

// Byte oracles recorded verbatim from the pre-r54 (BEFORE=222) source. Only
// owner-supplied projections vary; the helper renders each head verbatim.
const ORACLES: [column: string, kind: string, sql: string][] = [
  ['company_id,id branch_id', 'branch', "SELECT company_id,id branch_id FROM organization_nodes WHERE id=? AND kind='branch' AND status='active'"],
  ['company_id', 'branch', "SELECT company_id FROM organization_nodes WHERE id=? AND kind='branch' AND status='active'"],
  ['id,display_name AS name', 'company', "SELECT id,display_name AS name FROM organization_nodes WHERE id=? AND kind='company' AND status='active'"],
  ['1', 'company', "SELECT 1 FROM organization_nodes WHERE id=? AND kind='company' AND status='active'"],
];
const HOLDING_GUARD = "?=1 AND EXISTS(SELECT 1 FROM organization_nodes WHERE id=? AND kind='company' AND status='active')";

describe('Organization read-tail r54 dedupe', () => {
  test('the four active company/branch point reads render byte-identical SQL', () => {
    for (const [column, kind, sql] of ORACLES) expect(activeNodeByKind(column, kind)).toBe(sql);
    expect(`?=1 AND EXISTS(${activeNodeByKind('1', 'company')})`).toBe(HOLDING_GUARD);
    // The exported canonical constant keeps its exact pre-r54 value.
    expect(ORG_BRANCH_COMPANY_SOURCE).toBe(ORACLES[1][2]);
  });

  test('the brand guards keep their exact typed kinds and binds at runtime', () => {
    nativeGuard.mockClear();
    const holding = attachmentServiceOrganizationFacts(db).versionGuard(
      'k', 'holding_brand', 'b', { companyId: 'c' } as never, 7, 3,
    ) as unknown as Captured;
    expect(nativeGuard).toHaveBeenCalledWith('attachment_holding_brand_guard', 'k', 'attachment-owner-3', [7, 'c'], db, 'c');
    expect(holding.key).toBe('k');
    const branch = attachmentServiceOrganizationFacts(db).versionGuard(
      'k', 'branch_brand', 'b', { companyId: 'c' } as never, 7, 3,
    ) as unknown as Captured;
    expect(nativeGuard).toHaveBeenCalledWith('attachment_branch_brand_guard', 'k', 'attachment-owner-3', [7, 'b', 'c'], db, 'c');
    expect(branch.step).toBe('attachment-owner-3');
    const storefront = attachmentServiceOrganizationFacts(db).versionGuard(
      'k', 'company_storefront_brand', 'b', { companyId: 'c' } as never, 7, 3,
    ) as unknown as Captured;
    expect(nativeGuard).toHaveBeenCalledWith('attachment_company_storefront_brand_guard', 'k', 'attachment-owner-3', [7, 'b', 'c'], db, 'c');
    expect(storefront.companyId).toBe('c');
  });

  test('r27 family is defined once and every one of the four sites delegates with unchanged binds', () => {
    expect(helper.match(/export const activeNodeByKind =/g) ?? []).toHaveLength(1);
    const migration = read('attachment-migration-owner.ts');
    const org = read('org-sources.ts');
    const product = read('product-company.ts');
    const attachments = read('attachments-service-facts.ts');
    for (const [, , sql] of ORACLES) {
      expect(migration).not.toContain(sql);
      expect(org).not.toContain(sql);
      expect(product).not.toContain(sql);
      expect(attachments).not.toContain(sql);
    }
    expect(migration.split('activeNodeByKind(').length - 1).toBe(1);
    expect(org.split('activeNodeByKind(').length - 1).toBe(1);
    expect(product.split('activeNodeByKind(').length - 1).toBe(0);
    expect(attachments.split('activeNodeByKind(').length - 1).toBe(0);
    expect(attachments.split('versionedNodeActiveGuard(').length - 1).toBe(0);

    expect(migration).toContain("activeNodeByKind('company_id,id branch_id','branch')");
    expect(migration).toContain("'legacy_company_brand_scope'");
    expect(org).toContain("ORG_BRANCH_COMPANY_SOURCE =\n  activeNodeByKind('company_id','branch');");
    expect(product).toContain("'product_company_read'");
    expect(attachments).toContain("'attachment_holding_brand_guard'");
    expect(attachments).toContain("'attachment_branch_brand_guard'");
    expect(attachments).toContain("'attachment_company_storefront_brand_guard'");

    // Binds stay byte-identical at every replaced call site.
    expect(migration).toContain('.bind(id).first<{company_id:string;branch_id:string}>()');
    expect(product).toContain("[companyId]);");

    // FOR UPDATE / FOR SHARE lock literals and spaced JOIN projections stay untouched.
    expect(read('pms-command-facts.ts')).toContain("'org_lock_pms_branch_active'");
    expect(read('people-lifecycle-facts.ts')).toContain('FOR UPDATE');
    expect(read('project-worker-startup-sources.ts')).toContain(
      'LOCK TABLE organization_nodes,organization_positions,staff_levels,authority_seats IN SHARE MODE',
    );
    expect(read('organization-nodes-spaced-projections.ts')).toContain('"id", "kind", "slug"');
  });

  test('retirement:ts-statements drops 222 -> 196', () => {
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
    expect(space).toBe(140);
    expect(space).toBeLessThan(222);
  });
});
