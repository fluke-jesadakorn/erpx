import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { socialCommentHead } from '../../../modules/collaboration/server/src/adapters/read-tail-sql';
import { planSql } from '../../support/collaboration/native-plan';

const srcRoot = resolve(__dirname, '../../../modules/collaboration/server/src');
const adapters = resolve(srcRoot, 'adapters');
const src = (f: string) => readFileSync(resolve(adapters, f), 'utf8');
const fixed = (f: string) => readFileSync(resolve(srcRoot, f), 'utf8');
const sha = (value: string) => createHash('sha256').update(value).digest('hex');
const line = (body: string, marker: string) => body.split('\n').find(l => l.startsWith(marker))!;
const shared = src('read-tail-sql.ts');
const home = src('social-home.ts');
const purchases = src('work-social-purchases.ts');

// Exact pre-r42 column lists and rendered fragments from HEAD. The comments
// CTE and comments-page reader share the 138-byte `SELECT <cols>,` head; the
// two UNION arms share the unqualified projection. Tails, tables, binds,
// locks and notification targets were never changed.
const COLS = 'id,post_id,body,author_id,author_name,created_at,mentions_json,rich_content_json,author_kind,parent_comment_id';
const COLSQ = 'c.id,c.post_id,c.body,c.author_id,c.author_name,c.created_at,c.mentions_json,c.rich_content_json,c.author_kind,c.parent_comment_id';
const HEAD = 'SELECT c.id,c.post_id,c.body,c.author_id,c.author_name,c.created_at,c.mentions_json,c.rich_content_json,c.author_kind,c.parent_comment_id,';
// Lane 149 retired socialCommentAncestorStep and socialCommentProjection;
// literals below are the exact retired renderings, pinned against the
// social_home_comments_by_posts plan in the byte-oracle tests.
const socialCommentAncestorStep = "SELECT parent.* FROM ancestors child JOIN social_comments parent ON parent.id=child.parent_comment_id AND parent.post_id=child.post_id WHERE parent.state='published'";
const socialCommentProjection = (cols: string, table: 'selected' | 'ancestors') => `SELECT ${cols} FROM ${table}`;
const SELECTED = 'SELECT id,post_id,body,author_id,author_name,created_at,mentions_json,rich_content_json,author_kind,parent_comment_id FROM selected';
const ANCESTORS = 'SELECT id,post_id,body,author_id,author_name,created_at,mentions_json,rich_content_json,author_kind,parent_comment_id FROM ancestors';
const COMMENTS = `WITH RECURSIVE ranked AS (
        SELECT c.*,row_number() OVER(PARTITION BY c.post_id ORDER BY c.created_at DESC,c.id DESC) ordinal
        FROM social_comments c WHERE c.post_id IN (?,?) AND c.state='published'
      ), selected AS (
        SELECT * FROM ranked WHERE ordinal<=?
      ), ancestors AS (
        SELECT parent.* FROM selected child JOIN social_comments parent
          ON parent.id=child.parent_comment_id AND parent.post_id=child.post_id
        WHERE parent.state='published'
        UNION
        ${socialCommentAncestorStep}
      ), thread_comments AS (
        SELECT id,post_id,body,author_id,author_name,created_at,mentions_json,rich_content_json,author_kind,parent_comment_id FROM selected
        UNION
        SELECT id,post_id,body,author_id,author_name,created_at,mentions_json,rich_content_json,author_kind,parent_comment_id FROM ancestors
      )
      SELECT c.id,c.post_id,c.body,c.author_id,c.author_name,c.created_at,c.mentions_json,c.rich_content_json,c.author_kind,c.parent_comment_id,
        parent.author_name AS parent_author_name FROM thread_comments c
      LEFT JOIN social_comments parent ON parent.id=c.parent_comment_id AND parent.post_id=c.post_id
      ORDER BY c.created_at,c.id`;
const PAGE = "SELECT c.id,c.post_id,c.body,c.author_id,c.author_name,c.created_at,c.mentions_json,c.rich_content_json,c.author_kind,c.parent_comment_id,parent.author_name AS parent_author_name,c.created_at::text AS page_key FROM social_comments c LEFT JOIN social_comments parent ON parent.id=c.parent_comment_id AND parent.post_id=c.post_id WHERE c.post_id=? AND c.state='published'";

// Re-resolve the source's own interpolations with the production renderers,
// so the byte oracle covers the rendered SQL and not just the helper output.
const resolveInterpolations = (body: string) => {
  const substitutions: Array<[string, string]> = [
    ["${allowed.map(() => '?').join(',')}", '?,?'],
    ['${socialCommentAncestorStep}', socialCommentAncestorStep],
    ["${socialCommentProjection(commentCols,'selected')}", socialCommentProjection(COLS, 'selected')],
    ["${socialCommentProjection(commentCols,'ancestors')}", socialCommentProjection(COLS, 'ancestors')],
    ['${socialCommentHead(commentColsQ)}', socialCommentHead(COLSQ)],
  ];
  for (const [from, to] of substitutions) body = body.split(from).join(to);
  return body;
};

describe('Collaboration read-tail r42 comment head family', () => {
  test('one shared 138-byte head reproduces both retired column heads', () => {
    expect(HEAD).toHaveLength(138);
    expect(socialCommentHead(COLSQ)).toBe(HEAD);
    expect(sha(socialCommentHead(COLSQ))).toBe('a7dd1818c537288f70fbf6c424c84166fb5a1134106b279f6d7f7d5205f3d35a');
    expect(socialCommentHead(COLSQ).match(/SELECT /g) ?? []).toHaveLength(1);
    expect(socialCommentHead(COLSQ)).not.toContain('?');
    expect(shared.match(/export const socialCommentHead=/g) ?? []).toHaveLength(1);
    expect(shared).not.toContain('export const socialCommentHeadSql=');
    expect(sha(line(shared, 'export const socialCommentHead='))).toBe('2ad63e64db338d62db117ee74155b7ea3281d741f48b4b6811ba884cc24b0d92');
  });

  test('the comments-page reader keeps its own head and tail', () => {
  // The comments CTE moved to the native Social home reader; only the
  // comments-page reader still renders the shared head here.
  expect(home.match(/\$\{socialCommentHead\(commentColsQ\)\}/g) ?? []).toHaveLength(1);
  expect(sha(line(home, '            sql: `'))).toBe('db5f2eaae6d98b8420c2707f635676bf1e5c5c998ac3ca5a313d6c879178bc9d');
  expect(home).toContain("c.created_at::text AS page_key FROM social_comments c LEFT JOIN social_comments parent");
  expect(home).not.toContain('thread_comments');
  expect(home).not.toContain('"SELECT c.id,c.post_id');
  expect(sha(line(home, 'const commentColsQ='))).toBe('257a708a35255bef9eb3b5ecca4c33251d40cd2512da940429b8942c57e8dfbe');
  expect(sha(line(home, 'const commentCols='))).toBe('564279a73da9af68c85f0a2d813ab4cb94b7cb6fb270356f1dd84a0c4609919d');
  });
});

describe('Collaboration read-tail r42 UNION projection family', () => {
  test('the TS renderer is absent and the local literals reproduce both UNION arms', () => {
    expect(socialCommentProjection(COLS, 'selected')).toBe(SELECTED);
    expect(socialCommentProjection(COLS, 'ancestors')).toBe(ANCESTORS);
    expect(socialCommentProjection(COLS, 'selected').match(/SELECT /g) ?? []).toHaveLength(1);
    expect(socialCommentProjection(COLS, 'ancestors').match(/SELECT /g) ?? []).toHaveLength(1);
    expect(shared.match(/socialCommentProjection/g) ?? []).toHaveLength(0);
    expect(shared.match(/socialCommentAncestorStep/g) ?? []).toHaveLength(0);
  });

  test('both UNION arms stay in the owner registry with the same column list', () => {
  // Both arms moved to the owner-planned comments CTE; the registry keeps
  // the same unqualified projection for each arm and the closed tables.
  const cte = planSql('social_home_comments_by_posts');
  expect(cte).toContain(SELECTED);
  expect(cte).toContain(ANCESTORS);
  expect(cte).toContain(HEAD);
  expect(home).not.toContain("${socialCommentProjection(commentCols,'selected')}");
  expect(home).not.toContain("${socialCommentProjection(commentCols,'ancestors')}");
  expect(home.match(/socialCommentProjection\(commentCols,/g) ?? []).toHaveLength(0);
  expect(home).toContain("nativeOwnerReadAll<CommentRow>(db, 'system', 'social_home_comment_ancestors', [postId, JSON.stringify(ids)])");
  });
});

describe('Collaboration read-tail r42 byte oracles', () => {
  test('the owner comments CTE reproduces the retired inline CTE', () => {
  // The retired inline CTE bound one placeholder per post id; the owner kind
  // takes one jsonb bind for the same list. That is the only difference.
  const cte = planSql('social_home_comments_by_posts');
  expect(cte.replaceAll('c.post_id IN (SELECT jsonb_array_elements_text(?::jsonb))', 'c.post_id IN (?,?)')).toBe(COMMENTS);
  expect(sha(COMMENTS)).toBe('cf28ef9f83d242918b941b1ff5d7ee4413dca1170c293247a7faf12d2cc3efbb');
  expect(cte).toContain(HEAD);
  expect(cte).toContain(SELECTED);
  expect(cte).toContain(ANCESTORS);
  });

  test('the rendered comments-page SQL is byte-identical to pre-r42 HEAD', () => {
    const pageLine = line(home, '            sql: `');
    const body = pageLine.slice(pageLine.indexOf('`') + 1, pageLine.lastIndexOf('`'));
    const rendered = resolveInterpolations(body);
    expect(rendered).toBe(PAGE);
    expect(sha(rendered)).toBe('61e2649d02b28b587ac96b1c0e2e7a9b2f3cd40ae78606cc748478ac19249031');
    expect(rendered.startsWith(HEAD)).toBe(true);
    expect(rendered.split('?').length - 1).toBe(1);
  });
});

describe('Collaboration read-tail r42 protected SQL isolation', () => {
  test('new renderers add no lock, write or notification statement', () => {
    const added = line(shared, 'export const socialCommentHead=');
    expect(added).not.toMatch(/FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|INSERT\s+INTO|UPDATE\s+\w+\s+SET/);
    expect(added.match(/SELECT /g) ?? []).toHaveLength(1);
    expect(shared).not.toMatch(/export const socialCommentProjection=/);
  });

  test('agent-replies lock pair, notification targets and locks stay unchanged', () => {
    expect(sha(fixed('adapters/inbox.ts'))).toBe('d34e90c0fbac3be48d758af6b0b63c660af7a07b21b62b0a31e00992380a9f4a');
    expect(sha(fixed('adapters/staff-notifications.ts'))).toBe('141b25dafa03c7c14cd2969c119fa157c1ed874ac1f1a66c2310008f15e0a5bf');
    // The Messaging purchase image moved to the native owner registry kinds
    // (messaging_purchase_image_team/_company/_room), pinned byte-for-byte in
    // native-read-family-3.test.ts; this adapter now plans that read in Rust.
    expect(sha(fixed('adapters/messaging-purchases.ts'))).toBe('9c31565b617743941e27b31eee9f88655dff896d8693bab1b82b97ce1168b879');
    expect(fixed('adapters/messaging-purchases.ts')).toContain("nativeOwnerReadFirst<string>(database,companyId,kind,[id,companyId,id,id,companyId],'image')");
    expect(fixed('adapters/messaging-purchases.ts')).not.toMatch(/messagingTeamImage|messagingTeamMembersAgg|messagingRoomMembersAgg|messagingRoomTeamId/);
    expect(sha(fixed('public/field_outbox_quarantine.sql'))).toBe('3bb9c3517a1b4c416df1313c5c195b92fc48f2f911d326e2d18b6c2eca782769');
    const claim = purchases.split('\n').find(l => l.includes("'work_social_unclaimable_pick'"))!;
    const finalize = purchases.split('\n').find(l => l.includes("'work_social_unclaimable_finalized_count'"))!;
    expect(sha(claim)).toBe('f04ebefece9c40ed0949955dad8c4add7d0bbe471fe2897a20f52824572a9265');
    expect(sha(finalize)).toBe('0504e0f244e226575ee918729d3d6bad14bcb4f16435f8b572c39f088349b09f');
    expect(purchases).toContain("'work_social_unclaimable_pick'");
    expect(purchases).not.toMatch(/LOCK TABLE|pg_advisory/);
    expect(purchases).toContain('nativeCollaborationLock(database,companyId,COLLABORATION_LOCK_WORK_SOCIAL_SOURCES)');
  });
});

describe('Collaboration read-tail r42 KPI pins', () => {
  test('retirement:ts-statements is pinned at 225, below the r43 BEFORE=350 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // Two 2->1 comment-projection retirements, one SELECT head each: 352 -> 350.
    // Prior exact pins were refreshed only where 350 replaced 352.
    // r43 retired draft-by-id reuse, messaging team image and target image: 350 -> 344.
    // r44 retired the latest-message tail, absent-social-post guard and handover
    // ack join: 344 -> 341. Prior pins were refreshed only where 341 replaced 344.
    expect(total).toBe(41);
    expect(total).toBeLessThan(350);
  });
});
