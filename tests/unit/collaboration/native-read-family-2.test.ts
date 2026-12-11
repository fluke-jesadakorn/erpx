import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, it, vi } from 'vitest';
vi.mock('server-only', () => ({}));
import { audit } from '../../../scripts/testing/ts-sql-execution-audit';
import { nativeOwnerReadPlan } from '../../../modules/collaboration/server/src/adapters/native-owner-read';
import {
  messagingRoomByIdSql,
  messagingTeamAccessSql,
  messagingTeamMemberGuard,
  socialCommentTopicExists,
  socialPostByIdPredicate,
  socialPostTopicExists,
} from '../../../modules/collaboration/server/src/adapters/read-tail-sql';
import { messagingRoomAccessSql } from '../../../modules/collaboration/server/src/adapters/messaging-source-policy';
import { sourceAccessSql } from '../../../modules/collaboration/server/src/public/social-source-policy';
import { messagingCurrentAccountSql } from '@erpx/identity-access-server/public/collaboration-messaging-authorization';
import { messagingManagedTeamSql } from '@erpx/organization-server/public/collaboration-messaging-projections';
const root = resolve(process.cwd(), 'modules/collaboration/server/src');
const src = (file: string) => readFileSync(resolve(root, 'adapters', file), 'utf8');
const planner = src('notification_statement.rs');
const access = messagingRoomAccessSql();
/** Native collaboration pin (notification_statement.rs) owns the home-read
 * cursor subquery; extract it from the front_unread_home_count literal,
 * mirroring native-read-family-3.test.ts, instead of restating it inline. */
const literal = (kind: string) => {
  const match = new RegExp(`^\\s+"${kind}" => ("(?:[^"\\\\]|\\\\.)*"),$`, 'm').exec(planner);
  if (!match) throw new Error(`MISSING_KIND:${kind}`);
  return JSON.parse(match[1]) as string;
};
const frontUnreadSql = literal('front_unread_home_count');
const homeReadCursorProjection = frontUnreadSql.slice(frontUnreadSql.lastIndexOf('p.created_at>') + 'p.created_at>'.length);

/** The nine fixed statements retired in family 2, rendered from the exact
 * pre-cutover helpers so the owner registry and its byte pin cannot drift. */
const KINDS = {
  messaging_room_read: messagingRoomByIdSql('r.*', access),
  messaging_room_access_guard: `EXISTS(${messagingRoomByIdSql('1', access)})`,
  messaging_team_read: messagingTeamAccessSql('t.id=? AND ', messagingManagedTeamSql('t', '?'), ''),
  messaging_member_access_guard: messagingCurrentAccountSql,
  messaging_team_member_access_guard: `${messagingCurrentAccountSql} AND ${messagingTeamMemberGuard('', '?', '?')}`,
  social_text_tag_suggestions: `SELECT DISTINCT t.tag FROM social_topics t WHERE lower(t.tag) LIKE ? AND EXISTS(SELECT 1 FROM social_posts p WHERE p.company_id=? AND p.state='published' AND ${await sourceAccessSql()} AND (${socialPostTopicExists('t.tag')} OR ${socialCommentTopicExists('t.tag')})) ORDER BY t.tag LIMIT 12`,
  social_source_published_guard: `EXISTS(${socialPostByIdPredicate(`p.version=? AND p.state='published' AND ${await sourceAccessSql()}`)})`,
  work_social_published_audience_guard: socialPostByIdPredicate(await sourceAccessSql('p', '?::text')),
  front_unread_home_count: `SELECT count(*) AS count FROM social_posts p
    WHERE p.company_id=? AND p.state='published' AND p.linked_module IS NULL
    AND ${await sourceAccessSql()}
    AND (?::text IS NULL OR p.branch_id=? OR p.branch_id IS NULL)
    AND p.author_id<>? AND p.created_at<=?
    AND p.created_at>${homeReadCursorProjection}`,
} as const;

describe('Collaboration native read family 2 registry', () => {
  it('registers every fixed read and guard byte for byte', () => {
    for (const [kind, sql] of Object.entries(KINDS)) {
      // JSON.stringify escapes newlines and double quotes exactly as the Rust
      // registry literal does, so the pin compares bytes rather than shapes.
      expect(planner).toContain(`        "${kind}" => ${JSON.stringify(sql)},`);
      expect(sql).not.toMatch(/INSERT\s+INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM|FOR\s+UPDATE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('sends only a closed kind and ordered values to the owner plan route', async () => {
    process.env.ERPX_NATIVE_COLLABORATION_CONFIG = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44992',
      timeoutMs: 1000,
    });
    const bodies: Array<Record<string, unknown>> = [];
    vi.stubGlobal('fetch', vi.fn(async (_url: string, init: RequestInit) => {
      const body = JSON.parse(String(init.body)) as Record<string, unknown>;
      bodies.push(body);
      return new Response(JSON.stringify({ data: { sql: KINDS.messaging_room_read, values: ['room-1', 'company-1', 'user-1'] } }), { status: 200 });
    }));
    const plan = await nativeOwnerReadPlan('company-1', 'messaging_room_read', ['room-1', 'company-1', 'user-1']);
    expect(plan).toEqual({ sql: KINDS.messaging_room_read, values: ['room-1', 'company-1', 'user-1'] });
    expect(bodies[0]).toMatchObject({ kind: 'messaging_room_read', valuesJson: '["room-1","company-1","user-1"]' });
    expect(JSON.stringify(bodies[0])).not.toContain('SELECT');
  });
  afterEach(() => {
    delete process.env.ERPX_NATIVE_COLLABORATION_CONFIG;
    vi.unstubAllGlobals();
  });
});

describe('Collaboration native read family 2 callers', () => {
  it('routes the Messaging room, team and member reads through owner kinds', () => {
    const read = src('messaging-read.ts');
    expect(read).toContain("nativeOwnerReadFirst<MessagingRoom>(db, companyId, 'messaging_room_read', [id, companyId, ...value])");
    expect(read).not.toContain('messagingRoomByIdSql');
    const messaging = src('messaging.ts');
    expect(messaging).toContain("'messaging_room_access_guard', key, value, [roomId, companyId, ...value2]");
    expect(messaging).toContain("nativeOwnerReadFirst<MessagingTeam>(db, companyId, 'messaging_team_read', [id, companyId, userId, userId2])");
    expect(messaging).toContain("teamId ? 'messaging_team_member_access_guard' : 'messaging_member_access_guard', key, value, [companyId, id, ...value2]");
    for (const retired of ['messagingRoomByIdSql', 'messagingTeamAccessSql', 'messagingCurrentAccountSql', 'messagingManagedTeamSql', 'messagingTeamMemberGuard']) {
      expect(messaging).not.toContain(retired);
    }
  });

  it('routes the Social tag, source and Home-count reads through owner kinds', () => {
    expect(src('social-text.ts')).toContain("nativeOwnerReadAll<{\n                tag: string;\n            }>(db, 'system', 'social_text_tag_suggestions', [value, companyId, userId, now, now2])");
    expect(src('social-source.ts')).toContain("nativeCollaborationGuard(db, 'system', 'social_source_published_guard', key, step, [id, company_id, version, user, now, now2])");
    expect(src('work-social-purchases.ts')).toContain("nativeOwnerReadFirst(database,actor.companyId,'work_social_published_audience_guard',[postId,actor.companyId,actor.userId,now,now,actor.assignmentId])");
    expect(src('work-ui-home-counts.ts')).toContain("nativeOwnerReadFirst<{ count: number }>(db, actor.companyId, 'front_unread_home_count',");
    expect(src('social-text.ts')).not.toContain("SELECT DISTINCT t.tag FROM social_topics");
    expect(src('work-ui-home-counts.ts')).not.toContain('SELECT count(*) AS count FROM social_posts');
    expect(src('social-text.ts')).not.toContain('socialPostTopicExists');
    expect(src('social-source.ts')).not.toContain('socialPostByIdPredicate');
  });

  it('leaves only the exact dynamic purchase/scope/queue/lock residuals', () => {
    const findings = audit().filter(finding => finding.path.startsWith('modules/collaboration/'));
    expect(findings).toHaveLength(0);
    const counts = Object.fromEntries([...new Set(findings.map(finding => finding.path))].sort().map(path => [
      path.replace('modules/collaboration/server/src/adapters/', ''),
      findings.filter(finding => finding.path === path).length,
    ]));
    expect(counts).toEqual({});
    const locked = findings.filter(finding => /LOCK TABLE|FOR UPDATE/.test(finding.snippet));
    expect(locked.map(finding => finding.line).sort((left, right) => left - right)).toEqual([]);
  }, 180_000);
});
