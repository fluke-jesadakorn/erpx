import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');

// Owner-local witness: the bare-path generic POST create now has a native
// transport handler in the Files crate. Composition mount + gateway arm and
// the TS route deletion stay with the lead (see attachment-sets-route-gone).
describe('native generic attachment-set create handler', () => {
  const http = read('modules/files/server/src/adapters/attachment_http.rs');
  const pub = read('modules/files/server/src/public/attachment_http.rs');

  it('registers POST on the bare attachment-sets path', () => {
    expect(http).toContain('pub fn attachment_create_set_router(');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/attachment-sets",\n            post(create_attachment_set),');
    expect(pub).toContain('attachment_create_set_router');
    expect(pub).toContain('AttachmentCreateSetHttpRequest');
  });

  it('mirrors the retained route contract at the transport', () => {
    // Origin: present-but-foreign Origin is 403 ORIGIN_FORBIDDEN.
    expect(http).toContain('"ORIGIN_FORBIDDEN", "Use the application origin."');
    // Validation: zod createSchema bounds, VALIDATION_FAILED.
    expect(http).toContain('"VALIDATION_FAILED", "Invalid file set."');
    expect(http).toContain('COMPONENT_KINDS');
    // Idempotency-Key via the shared command-key validator (422).
    expect(http).toContain('let key = command_key(&headers)?;');
    // Success is 201 Created with the {data, context} reply envelope.
    expect(http).toContain('StatusCode::CREATED');
    // The backend seam stays fail-closed until composition mounts a writer.
    expect(http).toContain('Err(content_unavailable())');
  });

  it('keeps the TS fallback route until the lead mounts and deletes it', () => {
    const ts = read(
      'platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/attachment-sets/route.ts',
    );
    expect(ts).toContain('createAttachmentSet(write,actor,parsed.data,key)');
  });
});
