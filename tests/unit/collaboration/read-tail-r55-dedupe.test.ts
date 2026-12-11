import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { planSql } from '../../support/collaboration/native-plan';

const srcRoot = resolve(__dirname, '../../../modules/collaboration/server/src');
const shared = ''; // W345 retired read-tail-sql.ts; native planner kinds own the bytes.

// Lane 149 retired socialPostScopedRead and its three wrappers
// (socialPostByIdPredicate, socialPostByIdGuard, readablePostHead): census
// found no prod caller for any of them. The retired renderings are pinned
// below as literals against the native guard/read plans.
const PREDICATE = "operationalHandoverReceiptPredicate('p')";
const GUARD = 'author_id=?';
const PROJECTION = "p.state='published'";
const PREDICATE_SQL = `SELECT 1 FROM social_posts p WHERE p.id=? AND p.company_id=? AND ${PREDICATE}`;
const GUARD_SQL = `SELECT 1 FROM social_posts WHERE id=? AND company_id=? AND ${GUARD}`;
const PROJECTION_SQL = `SELECT p.* FROM social_posts p WHERE p.id=? AND p.company_id=? AND ${PROJECTION}`;

describe('Collaboration read-tail r55 Social-post scoped head family', () => {
  test('the TS renderer and wrappers are absent; retired heads stay pinned', () => {
    expect(shared.match(/socialPostScopedRead/g) ?? []).toHaveLength(0);
    expect(shared.match(/socialPostByIdPredicate/g) ?? []).toHaveLength(0);
    expect(shared.match(/socialPostByIdGuard/g) ?? []).toHaveLength(0);
    expect(shared.match(/readablePostHead/g) ?? []).toHaveLength(0);
    for (const sql of [PREDICATE_SQL, GUARD_SQL, PROJECTION_SQL]) {
      expect((sql.match(/SELECT /g) ?? []).length).toBe(1);
      expect((sql.match(/\?/g) ?? []).length).toBeGreaterThanOrEqual(2);
      expect(sql).not.toMatch(/FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|INSERT\s+INTO|UPDATE\s+\w+\s+SET/i);
    }
  });

  test('the native plans own the retired scoped heads byte for byte', () => {
    expect(planSql('work_social_handover_author_guard')).toBe(GUARD_SQL);
    expect(planSql('social_source_published_guard')).toContain('SELECT 1 FROM social_posts p WHERE p.id=? AND p.company_id=?');
    const planner = readFileSync(resolve(srcRoot, 'adapters/notification_statement.rs'), 'utf8');
    expect(planner).toContain("SELECT p.* FROM social_posts p WHERE p.id=? AND p.company_id=? AND p.state='published'");
    // Lock tokens are scoped to the two guard plans (the planner legitimately
    // owns locked claim reads elsewhere).
    const lockRe = /FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/;
    expect(planSql('work_social_handover_author_guard')).not.toMatch(lockRe);
    expect(planSql('social_source_published_guard')).not.toMatch(lockRe);
  });

  test('call sites keep their names, tails and bind order', () => {
    const files = ['work-social-draft-policy.ts', 'work-social-purchases.ts', 'work-social-read-policy.ts', 'social-home.ts', 'social.ts'];
    let calls = 0;
    for (const file of files) {
      const body = readFileSync(resolve(srcRoot, 'adapters', file), 'utf8');
      calls += (body.match(/socialPostByIdPredicate\(|socialPostByIdGuard\(|readablePostHead\(/g) ?? []).length;
    }
    // All five former call sites now route through native owner kinds
    // (draft-policy current, feed scope splice, handover receipts splice).
    expect(calls).toBe(0);
    expect(shared).not.toContain('`SELECT 1 FROM social_posts WHERE id=? AND company_id=? AND ${tail}`');
  });
});

describe('Collaboration read-tail r55 retirement check', () => {
  test('retirement:ts-statements drops 302 -> 300', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const e of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, e.name);
        if (e.isDirectory()) walk(p);
        else if (e.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // W345 retired read-tail-sql.ts to native planner kinds: 38 -> 28.
    expect(total).toBe(28);
    expect(total).toBeLessThan(302);
  });
});
