import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

// Branch pin for POST /api/v1/holdings/{holdingSlug}/talent (run-20261211-g5-lead-r16).
// The route SURVIVES at base 8daf41628b: every write branch already delegates to a
// native subresource handler, but there is no exact native POST /talent dispatcher,
// no gateway arm for the exact path, and the browser still posts to the exact path.
// Replace these pins with absence assertions when the lead cuts the exact path over.
const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const routePath = 'products/recruit/ui/src/routes/api/v1/holdings/[holdingSlug]/talent/route.ts';
const appPath = 'apps/recruit/src/app/api/v1/holdings/[holdingSlug]/talent/route.ts';

describe('talent singular route branch pin until exact-path native cutover', () => {
  it('keeps only the POST handler and the recruit app re-export', () => {
    const route = read(routePath);
    expect(route).toContain('export async function POST(');
    for (const method of ['GET', 'PUT', 'PATCH', 'DELETE']) {
      expect(route).not.toContain(`export async function ${method}(`);
    }
    expect(existsSync(resolve(root, appPath))).toBe(true);
    expect(read(appPath)).toContain(
      'export { POST } from "@erpx/product-recruit-ui/routes/api/v1/holdings/[holdingSlug]/talent/route"',
    );
  });

  it('dispatches candidate-privacy, requisition and lifecycle to native commands with no TS writer or SQL', () => {
    const route = read(routePath);
    const privacy = route.indexOf('await nativeCandidatePrivacyCommand(');
    const requisition = route.indexOf('await nativeTalentRequisitionCommand(');
    const lifecycle = route.indexOf('await nativeTalentLifecycleCommand(');
    expect(privacy).toBeGreaterThan(route.indexOf('candidatePrivacyRequestSchema.parse(i)'));
    expect(privacy).toBeLessThan(requisition);
    expect(lifecycle).toBeGreaterThan(requisition);
    for (const tsWriter of [
      'changeTalentRecord',
      'changeCandidatePrivacy',
      'createTalentRequisition',
      'createTalentCandidate',
      'createTalentApplication',
      'createTalentProposal',
      'createTalentOffer',
    ]) {
      expect(route).not.toContain(tsWriter);
    }
    expect(route).not.toMatch(/\b(SELECT|INSERT INTO|UPDATE|DELETE FROM)\b/);
  });

  it('proves the native subresource handlers and composition mounts for every branch', () => {
    const lifecycle = read('modules/talent/server/src/adapters/talent_http.rs');
    expect(lifecycle).toContain('"/api/v1/holdings/{holding_slug}/talent/candidates"');
    expect(lifecycle).toContain('post(create_candidate)');
    expect(lifecycle).toContain(
      '"/api/v1/holdings/{holding_slug}/talent/candidates/{candidate_id}/privacy"',
    );
    expect(lifecycle).toContain('get(read_candidate_privacy).post(change_candidate_privacy)');
    expect(lifecycle).toContain('"/api/v1/holdings/{holding_slug}/talent/applications"');
    expect(lifecycle).toContain('post(create_application)');
    expect(lifecycle).toContain('"/api/v1/holdings/{holding_slug}/talent/applications/{application_id}"');
    expect(lifecycle).toContain('post(change_application)');
    expect(lifecycle).toContain('"/api/v1/holdings/{holding_slug}/talent/proposals"');
    expect(lifecycle).toContain('post(create_proposal)');
    expect(lifecycle).toContain('"/api/v1/holdings/{holding_slug}/talent/proposals/{proposal_id}"');
    expect(lifecycle).toContain('post(change_proposal)');
    expect(lifecycle).toContain('"/api/v1/holdings/{holding_slug}/talent/offers"');
    expect(lifecycle).toContain('post(create_offer)');
    expect(lifecycle).toContain('"/api/v1/holdings/{holding_slug}/talent/offers/{offer_id}"');
    expect(lifecycle).toContain('post(change_offer)');

    const requisition = read('modules/talent/server/src/adapters/requisition_http.rs');
    expect(requisition).toContain('"/api/v1/holdings/{holding_slug}/talent/requisitions"');
    expect(requisition).toContain('get(read_workspace).post(create_requisition)');
    expect(requisition).toContain('"/api/v1/holdings/{holding_slug}/talent/requisitions/{requisition_id}"');
    expect(requisition).toContain('get(read_detail).post(change_requisition)');

    const composition = read('platform/composition/src/private_development_api.rs');
    expect(composition).toContain(
      'erpx_talent_server::public::talent_http::talent_lifecycle_http_router(',
    );
    expect(composition).toContain(
      'erpx_talent_server::public::requisition_http::talent_requisition_http_router(',
    );
  });

  it('pins the exact-path blockers that keep the TS route alive', () => {
    // No exact native dispatcher for POST .../talent; subresources only.
    for (const file of [
      'modules/talent/server/src/adapters/talent_http.rs',
      'modules/talent/server/src/adapters/requisition_http.rs',
    ]) {
      expect(read(file)).not.toContain('"/api/v1/holdings/{holding_slug}/talent"');
    }
    // The browser sender still targets the exact singular path.
    expect(read('modules/talent/ui/src/lib/command.ts')).toContain(
      'send(`/api/v1${base}/talent`',
    );
  });
});
