import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));

const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const routePath =
  'platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/iam/[[...path]]/route.ts';

/**
 * Branch pin for the holdings IAM catch-all. Every POST branch today is a
 * TypeScript proxy to a native axum handler that is already mounted in
 * platform/composition/src/private_development_api.rs. No branch may be
 * deleted until the lead-owned dev-proxy catalogue
 * (scripts/local/native-api-paths.json) forwards the browser path straight
 * to the native origin AND the boundary in validate_request admits the
 * POST. This test pins that retention state family by family; when a
 * family gains both, delete its TS branch and update this pin.
 */
describe('holdings iam catch-all branch pin', () => {
  afterEach(() => {
    delete process.env.ERPX_NATIVE_IAM_CONFIG;
  });

  it('keeps the workplace route and its admin/people app re-exports', () => {
    expect(existsSync(resolve(root, routePath)), routePath).toBe(true);
    const suffix = 'api/v1/holdings/[holdingSlug]/iam/[[...path]]/route.ts';
    for (const app of ['admin', 'people']) {
      const file = `apps/${app}/src/app/${suffix}`;
      expect(existsSync(resolve(root, file)), file).toBe(true);
    }
  });

  it('maps every TS branch to an exact native axum route literal', () => {
    const roles = read('modules/identity-access/server/src/adapters/iam_roles_http.rs');
    expect(roles).toContain('"/api/v1/holdings/{holding_slug}/iam/roles"');
    expect(roles).toContain('"/api/v1/holdings/{holding_slug}/iam/reviews/{review_id}/decide"');
    expect(roles).toContain('"/api/v1/holdings/{holding_slug}/iam/access-reviews"');
    expect(roles).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/access-review-items/{item_id}/decide"',
    );
    expect(roles).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/access-reviews/{campaign_id}/cancel"',
    );

    const userManagement = read(
      'modules/identity-access/server/src/adapters/user_management_http.rs',
    );
    expect(userManagement).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/user-management/preview"',
    );
    expect(userManagement).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/user-management/save"',
    );
    expect(userManagement).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/user-management/reviews/{review_id}/decide"',
    );

    const assignment = read(
      'modules/identity-access/server/src/adapters/assignment_http.rs',
    );
    expect(assignment).toContain('"/api/v1/holdings/{holding_slug}/iam/assignments"');
    expect(assignment).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/assignments/{assignment_id}/revoke"',
    );

    const connection = read(
      'modules/identity-access/server/src/adapters/directory_connection_http.rs',
    );
    expect(connection).toContain('"/api/v1/holdings/{holding_slug}/iam/connections"');
    expect(connection).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/connections/{connection_id}/test"',
    );
    expect(connection).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/connections/{connection_id}/activate"',
    );
    expect(connection).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/connections/{connection_id}/disable"',
    );

    const relationships = read(
      'modules/identity-access/server/src/adapters/people_access_http.rs',
    );
    expect(relationships).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/people-relationships/preview"',
    );
    expect(relationships).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/people-relationships/apply"',
    );

    const grants = read(
      'modules/identity-access/server/src/adapters/people_grants_http.rs',
    );
    expect(grants).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/people-access/preview"',
    );
    expect(grants).toContain(
      '"/api/v1/holdings/{holding_slug}/iam/people-access/apply"',
    );
  });

  it('keeps every native router merged in the composition', () => {
    const gateway = read('platform/composition/src/private_development_api.rs');
    expect(gateway).toContain('iam_roles_reviews_http_router(');
    expect(gateway).toContain('user_management_http_router(');
    expect(gateway).toContain('iam_assignment_http_router(');
    expect(gateway).toContain('directory_connection_http_router(');
    expect(gateway).toContain('people_relationships_http_router(');
    expect(gateway).toContain('people_grants_http_router(');
  });

  it('native-serves assignments and connections; TS retains the rest', () => {
    const catalogue = JSON.parse(
      read('scripts/local/native-api-paths.json'),
    ) as { holdingPrefixes?: string[]; holdingPaths?: { path: string }[] };
    const paths = [
      ...(catalogue.holdingPrefixes ?? []),
      ...(catalogue.holdingPaths ?? []).map((entry) => entry.path),
    ];
    // Assignments and connections are forwarded straight to the native
    // origin; no other iam family is in the catalogue yet.
    expect(paths.filter((path) => path.startsWith('iam'))).toEqual([
      'iam/assignments',
      'iam/assignments/{id}/revoke',
      'iam/connections',
      'iam/connections/{id}/test',
      'iam/connections/{id}/activate',
      'iam/connections/{id}/disable',
    ]);
    const gateway = read('platform/composition/src/private_development_api.rs');
    expect(gateway).toContain('["", "api", "v1", "holdings", _, "iam", "assignments"]');
    expect(gateway).toContain('"iam",\n                "connections"');
    // The TS branches for the native-served families are deleted; the
    // retained families and the fail-closed 503 tail stay pinned.
    const route = read(routePath);
    expect(route).not.toContain('nativeAssignmentRevoke');
    expect(route).not.toContain('nativeDirectoryConnection');
    expect(route).not.toContain('"assignments"');
    expect(route).not.toContain('"connections"');
    expect(route).toContain('nativeUserManagementSave');
    expect(route).toContain('people-relationships');
    expect(route).toContain('people-access');
    expect(route).toContain('user-management');
    expect(route).toContain('NATIVE_IAM_REQUIRED');
  });

  it('fails closed for GET reads and unknown POST paths', async () => {
    const { GET, POST } = await import(
      '../../../platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/iam/[[...path]]/route'
    );
    const getResponse = await GET(
      new Request('https://acme.example.com/api/v1/holdings/acme/iam/overview'),
      {
        params: Promise.resolve({ holdingSlug: 'acme', path: ['overview'] }),
      } as never,
    );
    expect(getResponse.status).toBe(503);
    expect(await getResponse.json()).toMatchObject({
      error: { code: 'NATIVE_IAM_REQUIRED' },
    });

    const postResponse = await POST(
      new Request('https://acme.example.com/api/v1/holdings/acme/iam/nope', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: '{}',
      }),
      {
        params: Promise.resolve({ holdingSlug: 'acme', path: ['nope'] }),
      } as never,
    );
    expect(postResponse.status).toBe(503);
    expect(await postResponse.json()).toMatchObject({
      error: { code: 'NATIVE_IAM_REQUIRED' },
    });
  });

  it('fails closed for role-save POST without native IAM config', async () => {
    delete process.env.ERPX_NATIVE_IAM_CONFIG;
    const { POST } = await import(
      '../../../platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/iam/[[...path]]/route'
    );
    const response = await POST(
      new Request('https://acme.example.com/api/v1/holdings/acme/iam/roles', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ name: 'Ledger viewer' }),
      }),
      {
        params: Promise.resolve({ holdingSlug: 'acme', path: ['roles'] }),
      } as never,
    );
    expect(response.status).toBe(503);
    expect(await response.json()).toMatchObject({
      error: { code: 'NATIVE_IAM_REQUIRED' },
    });
  });
});
