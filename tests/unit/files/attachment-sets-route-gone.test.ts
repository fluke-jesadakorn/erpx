import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const suffix = 'api/v1/holdings/[holdingSlug]/attachment-sets/route.ts';
const apps = [
  'admin', 'assets', 'finance', 'launcher', 'learn', 'legal',
  'manufacturing', 'people', 'pms', 'pos', 'projects', 'recruit',
  'sales', 'service', 'supply', 'support',
] as const;

// Blocker witness: generic POST create has no native Rust handler, mount, or
// gateway arm on the bare path yet, so the TS route must stay. Replace this
// file with the route-gone assertions once the lead mounts generic POST.
describe('attachment-sets retirement is blocked on generic POST', () => {
  it('keeps the TS route and all 16 app re-exports for the generic fallback', () => {
    expect(apps).toHaveLength(16);
    const route = `platform/workplace/src/routes/${suffix}`;
    expect(existsSync(resolve(root, route)), route).toBe(true);
    for (const app of apps) {
      const file = `apps/${app}/src/app/${suffix}`;
      expect(existsSync(resolve(root, file)), file).toBe(true);
    }
    const ts = read(route);
    expect(ts).toContain('createAttachmentSet(write,actor,parsed.data,key)');
    expect(ts).toContain('NATIVE_ATTACHMENT_READER_UNAVAILABLE');
  });

  it('has a native generic GET list but no native generic POST create', () => {
    const http = read('modules/files/server/src/adapters/attachment_http.rs');
    expect(http).toContain(
      '.route("/api/v1/holdings/{holding_slug}/attachment-sets", get(list))',
    );
    expect(http).not.toContain('attachment-sets", get(list).post');
    expect(http).not.toContain('attachment-sets", post(');
  });

  it('has no bare-path POST gateway arm in the private development API', () => {
    const gateway = read('platform/composition/src/private_development_api.rs');
    expect(gateway).toContain('attachment_read_router_without_withdraw(files_targets)');
    expect(gateway).not.toMatch(/"holdings",\s*slug,\s*"attachment-sets",\s*\]/);
  });
});
