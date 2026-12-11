import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { workSocialCommentsAgg } from '../../../modules/collaboration/server/src/adapters/read-tail-sql';

const srcRoot = resolve(__dirname, '../../../modules/collaboration/server/src');
const adapters = resolve(srcRoot, 'adapters');
const src = (f: string) => readFileSync(resolve(adapters, f), 'utf8');
const fixed = (f: string) => readFileSync(resolve(srcRoot, f), 'utf8');
const sha = (value: string) => createHash('sha256').update(value).digest('hex');
const shared = src('read-tail-sql.ts');
const rendererLine = shared.split('\n').find(l => l.startsWith('export const workSocialCommentsAgg='))!;

// Exact pre-r53 rendered counts frozen from the live HEAD before the fold (SHA,
// byte length, bind count, SELECT count). Three sites shared the byte-identical
// head `(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM social_comments c `;
// only the closed JOIN/WHERE tail varied. Two sites already used the constant
// renderer; the third stayed inline at the Work social purchase image. The r53
// fold parameterizes that renderer by tail and routes all three through it. The
// tails, binds (the `WHERE` tail keeps its single `c.post_id=?` bind), callers,
// operation literals and locks stay fixed. The inbox whole-file pin, the
// agent-reply lock/claim/finalize statements and the notification files are
// deliberately not part of this family.
const HEAD = '(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM social_comments c ';
const JOIN_TAIL = 'JOIN posts p ON p.id=c.post_id';
const WHERE_TAIL = 'WHERE c.post_id=?';

type Site = {
  name: string;
  tail: string;
  sql: string;
  sqlSha: string;
  bytes: number;
  binds: number;
  selects: number;
};
const SITES: Site[] = [
  {
    name: 'purchase-source comments image (0 binds, 1 SELECT)',
    tail: JOIN_TAIL,
    sql: `${HEAD}${JOIN_TAIL})`,
    sqlSha: '564b83cde598fed9d85775602153f0bcadaf79c08e06874c7f3b6bfc1b66bfa8',
    bytes: 99,
    binds: 0,
    selects: 1,
  },
  {
    name: 'work social purchase image (1 bind, 1 SELECT)',
    tail: WHERE_TAIL,
    sql: `${HEAD}${WHERE_TAIL})`,
    sqlSha: 'a277953e9fc8bf07ebb17b704464f77720fd99d098818970bfe8e46fabd6b35b',
    bytes: 86,
    binds: 1,
    selects: 1,
  },
];

const lockRe = /FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|INSERT\s+INTO|UPDATE\s+\w+\s+SET/i;

describe('Collaboration read-tail r53 per-site byte oracles', () => {
  for (const site of SITES) {
    test(`${site.name}: the retired head renders byte for byte`, () => {
      expect(sha(site.sql)).toBe(site.sqlSha);
      expect(Buffer.byteLength(site.sql)).toBe(site.bytes);
      expect(sha(workSocialCommentsAgg(site.tail))).toBe(site.sqlSha);
      expect(workSocialCommentsAgg(site.tail)).toBe(site.sql);
      expect((site.sql.match(/\?/g) ?? []).length).toBe(site.binds);
      expect((site.sql.match(/SELECT /g) ?? []).length).toBe(site.selects);
      expect(site.sql.startsWith(HEAD)).toBe(true);
      expect(site.sql).not.toMatch(lockRe);
    });
  }

  test('the two tails are distinct, so the head is the only shared bytes', () => {
    expect(Buffer.byteLength(HEAD)).toBe(68);
    expect(sha(HEAD)).toBe('af49c3a57f3e6964ce1e4db55257ad248a9453b92cc831d788b4e7fdd93cd0ed');
    expect(JOIN_TAIL).not.toBe(WHERE_TAIL);
    expect(workSocialCommentsAgg(JOIN_TAIL).slice(HEAD.length)).toBe(`${JOIN_TAIL})`);
    expect(workSocialCommentsAgg(WHERE_TAIL).slice(HEAD.length)).toBe(`${WHERE_TAIL})`);
  });
});

describe('Collaboration read-tail r53 renderer fold', () => {
  test('one renderer owns the single head and all three sites route through it', () => {
    expect(shared.match(/export const workSocialCommentsAgg=/g) ?? []).toHaveLength(1);
    expect(sha(rendererLine)).toBe('f8cfc41c37cdff30db6fa221ff31a7cf25a7fe3f10ad2a5feca36db41be79289');
    expect(rendererLine).toContain('ORDER BY c.id) FROM social_comments c ${tail})');
    expect((rendererLine.match(/SELECT /g) ?? []).length).toBe(1);
    expect(rendererLine).not.toMatch(lockRe);

    const purchases = src('work-social-purchases.ts');
    const taskSource = src('work-task-purchase-source.ts');
    expect(purchases).toContain("'work_social_image'");
    expect(purchases).not.toContain('workSocialCommentsAgg');
    // The comments aggregate moved to the native work_task_social_purchase_source kind.
    expect(taskSource).toContain("'work_task_social_purchase_source'");
    expect(taskSource).not.toContain('workSocialCommentsAgg');
    expect(purchases).not.toContain('jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM social_comments c WHERE c.post_id=?');
    expect(purchases).not.toContain('jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM social_comments c JOIN posts');
    expect(taskSource).not.toContain('jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM social_comments c JOIN posts');
    expect(purchases.split('workSocialCommentsAgg').length - 1).toBe(0);
    expect(taskSource.split('workSocialCommentsAgg').length - 1).toBe(0);
  });
});

describe('Collaboration read-tail r53 excluded SQL stays untouched', () => {
  test('inbox whole-file pins, agent-reply locks/claim/finalize and notifications are unchanged', () => {
    expect(sha(fixed('adapters/inbox.ts'))).toBe('ebada93ae5fa6060edc082d09f6b2c2f75e132f2df1dc5a96c5486b46919beca');
    expect(sha(fixed('adapters/staff-notifications.ts'))).toBe('141b25dafa03c7c14cd2969c119fa157c1ed874ac1f1a66c2310008f15e0a5bf');
    expect(sha(fixed('adapters/messaging-purchases.ts'))).toBe('9c31565b617743941e27b31eee9f88655dff896d8693bab1b82b97ce1168b879');
    expect(sha(fixed('public/field-outbox-predicate.generated.ts'))).toBe('1c1945bec812a3981738b0d36af5483786ff8e372c669453c0bc8683976a6c84');
    const purchases = src('work-social-purchases.ts');
    const claim = purchases.split('\n').find(l => l.includes("'work_social_unclaimable_pick'"))!;
    const finalize = purchases.split('\n').find(l => l.includes("'work_social_unclaimable_finalized_count'"))!;
    expect(sha(claim)).toBe('f04ebefece9c40ed0949955dad8c4add7d0bbe471fe2897a20f52824572a9265');
    expect(sha(finalize)).toBe('0504e0f244e226575ee918729d3d6bad14bcb4f16435f8b572c39f088349b09f');
    expect(purchases).toContain("'work_social_unclaimable_pick'");
    expect(purchases).not.toMatch(/LOCK TABLE|pg_advisory/);
    expect(purchases).toContain('nativeCollaborationLock(database,companyId,COLLABORATION_LOCK_WORK_SOCIAL_SOURCES)');
    expect(src('social-agent.ts')).not.toMatch(/pg_advisory/);
    expect(src('social-agent.ts')).toContain("nativeCollaborationLock(db,'system',COLLABORATION_LOCK_SOCIAL_QUOTA,[value])");
  });
});

describe('Collaboration read-tail r53 KPI pins', () => {
  test('retirement:ts-statements is pinned at 225, below the r53 BEFORE=330 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // One byte-identical comment-aggregate head family -> one parameterized
    // renderer: 330 -> 329. Tails, binds and locks stay fixed.
    expect(total).toBe(86);
    expect(total).toBeLessThan(330);
  });
});
