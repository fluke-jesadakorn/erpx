import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const route =
  'products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/messaging/[[...path]]/route.ts';
const reexport =
  'apps/launcher/src/app/api/v1/holdings/[holdingSlug]/messaging/[[...path]]/route.ts';
const handler = 'modules/collaboration/server/src/adapters/messaging_http.rs';
const gateway = 'platform/composition/src/private_development_api.rs';

describe('messaging route partially retired to native transport', () => {
  it('removes only the proven passthrough branches from the Next route', () => {
    // Retained: overview/history/members transforms, team-create roomId
    // synthesis, manage purchase wrapper, file download, media upload and
    // with-files send are TypeScript blockers (file streams deferred).
    expect(existsSync(resolve(root, route))).toBe(true);
    expect(existsSync(resolve(root, reexport))).toBe(true);
    const source = read(route);
    for (const retired of [
      'nativeMessagingPeople',
      'nativeMarkRead',
      'nativeCreateRoom',
      'nativeCreateChannel',
      'nativeSendMessage',
      'discardMessagingFile',
    ]) {
      expect(source, retired).not.toContain(retired);
    }
    for (const retained of [
      'nativeMessagingOverview',
      'nativeMessagingHistory',
      'nativeMessagingMembers',
      'nativeCreateTeam',
      'nativeMessagingFileContent',
      'uploadMessagingFile',
      'manageMessaging',
      'sendMessagingMessage',
    ]) {
      expect(source, retained).toContain(retained);
    }
  });

  it('serves the retired branches from the exact native messaging router', () => {
    const http = read(handler);
    expect(http).toContain('pub fn messaging_router');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/messaging/people"');
    expect(http).toContain('get(read_people)');
    expect(http).toContain('post(create_room)');
    expect(http).toContain('get(read_history).post(send_message)');
    expect(http).toContain('post(mark_read)');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/messaging/files/{file_id}/discard"');
    expect(http).toContain('post(discard_file)');
    expect(http).toContain('get(read_channels).post(create_channel)');
    expect(http).toContain('pub async fn read_people(');
    expect(http).toContain('pub async fn mark_read(');
    expect(http).toContain('pub async fn discard_file(');
  });

  it('mounts the native backend and gates messaging for registered Holdings', () => {
    const gate = read(gateway);
    expect(gate).toContain('messaging_router(');
    expect(gate).toContain('messaging_targets');
    expect(gate).toContain('["", "api", "v1", "holdings", _, "messaging", ..]');
    expect(read('platform/composition/src/collaboration.rs')).toContain(
      'MessagingHttpBackend for MessagingBackend',
    );
  });
});
