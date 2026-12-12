import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const suffix = 'api/v1/holdings/[holdingSlug]/posts/[id]';
const routes = [
  `products/apps/ui/src/routes/${suffix}/route.ts`,
  `products/apps/ui/src/routes/${suffix}/ai-drafts/route.ts`,
  `products/apps/ui/src/routes/${suffix}/task/route.ts`,
  `products/apps/ui/src/routes/${suffix}/task-source/route.ts`,
  `apps/launcher/src/app/${suffix}/route.ts`,
  `apps/launcher/src/app/${suffix}/ai-drafts/route.ts`,
  `apps/launcher/src/app/${suffix}/task/route.ts`,
  `apps/launcher/src/app/${suffix}/task-source/route.ts`,
];
const handler = 'modules/collaboration/server/src/adapters/social_http.rs';
const gateway = 'platform/composition/src/private_development_api.rs';

describe('posts routes retained on TypeScript beta blockers', () => {
  it('keeps every posts route because no branch is fully native-owned', () => {
    // Blockers: GET postView, POST postAction fallback (delete/edit comment),
    // ai-drafts createAiDraft, task saveTask and task-source sourceSnapshot
    // are TypeScript services; the native comment/action/report handlers
    // live under /feed paths, not the browser /posts/{id} shape.
    expect(routes).toHaveLength(8);
    for (const file of routes) expect(existsSync(resolve(root, file)), file).toBe(true);
    expect(read(routes[0])).toContain('betaHandler("post")');
    expect(read(routes[1])).toContain('betaHandler("ai-drafts")');
    expect(read(routes[2])).toContain('betaHandler("task")');
    expect(read(routes[3])).toContain('betaHandler("task-source")');
  });

  it('has native feed handlers but no native posts/{id} route for this shape', () => {
    const http = read(handler);
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/feed/{post_id}/comments"');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/feed/{post_id}/actions"');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/feed/{post_id}/reports"');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/posts/{post_id}/comments"');
    for (const absent of [
      '/posts/{post_id}/ai-drafts',
      '/posts/{post_id}/task',
      '/posts/{post_id}/task-source',
      '"/api/v1/holdings/{holding_slug}/posts/{post_id}"',
    ]) {
      expect(http, absent).not.toContain(absent);
    }
  });

  it('mounts the social router and gates only comments and source-entry posts', () => {
    const gate = read(gateway);
    expect(gate).toContain('social_router(social_targets)');
    expect(gate).toContain('"posts", _, "comments"');
    expect(gate).toContain('"posts", _, "source-entry"');
  });
});
