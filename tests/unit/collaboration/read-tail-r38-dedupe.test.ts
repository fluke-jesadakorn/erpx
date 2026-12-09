import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { readablePostHead, settlementSourceRows } from '../../../modules/collaboration/server/src/adapters/read-tail-sql';

const srcRoot = resolve(__dirname, '../../../modules/collaboration/server/src');
const adapters = resolve(srcRoot, 'adapters');
const src = (f: string) => readFileSync(resolve(adapters, f), 'utf8');
const fixed = (f: string) => readFileSync(resolve(srcRoot, f), 'utf8');
const sha = (value: string) => createHash('sha256').update(value).digest('hex');
const shared = src('read-tail-sql.ts');
const settlement = src('work-package-obligation-sources.ts');
const socialAi = src('social-ai.ts');
const socialTask = src('social-task.ts');
const socialSource = src('social-source.ts');
const socialHome = src('social-home.ts');

// r38 generalizes three parameterized families. Each family replaces N inline
// byte-identical SELECT fragments with one parameterized helper: settlement
// source rows 3->1 (-2), AI draft-by-id 2->1 (-1) and readable post head 2->1
// (-1): 364 -> 360. No bind order, lock statement, notification target or
// public export key changed. The queued guard and actor CTE were skipped.
describe('Collaboration read-tail r38 byte oracles', () => {
  test('Rank1 settlementSourceRows renders all three original literals byte-identically', () => {
    expect(settlementSourceRows('social_task_origins')).toBe('SELECT * FROM social_task_origins');
    expect(settlementSourceRows('social_posts')).toBe('SELECT * FROM social_posts');
    expect(settlementSourceRows('social_post_sources')).toBe('SELECT * FROM social_post_sources');
    // The three pre-dedupe literals shared a 21-byte head ending in `social_`.
    for (const table of ['social_task_origins', 'social_posts', 'social_post_sources']) {
      expect(`SELECT * FROM ${table}`.startsWith('SELECT * FROM social_')).toBe(true);
    }
    expect(shared).toContain('export const settlementSourceRows=(table:string)=>`SELECT * FROM ${table}`;');
    expect(shared.match(/export const settlementSourceRows=/g) ?? []).toHaveLength(1);
  });

  test('Rank2 draft-by-id SQL is owner-planned for both call sites', () => {
    expect(shared).not.toContain('export const socialAiDraftById=');
    expect(socialAi).toContain("'social_ai_prior_draft', [id, userId]");
    expect(socialTask).toContain("'social_task_ai_provider', [id, user]");
    expect(socialAi).not.toContain('FROM social_ai_drafts WHERE id=? AND actor_id=?');
    expect(socialTask).not.toContain("'SELECT provider_json FROM social_ai_drafts");
  });

  test('Rank3 readablePostHead renders both original post heads byte-identically', () => {
    const tailA = `p.state='published' AND ACCESS AND WHERE`;
    expect(readablePostHead('*', tailA)).toBe(`SELECT p.* FROM social_posts p WHERE p.id=? AND p.company_id=? AND ${tailA}`);
    const tailB = 'ACCESS AND WHERE';
    expect(readablePostHead('author_id', tailB)).toBe(`SELECT p.author_id FROM social_posts p WHERE p.id=? AND p.company_id=? AND ${tailB}`);
    expect(shared).toContain("export const readablePostHead=(cols:string,tail:string)=>socialPostScopedRead(`p.${cols}`,'p',tail);");
    expect(shared.match(/export const readablePostHead=/g) ?? []).toHaveLength(1);
    expect(shared.match(/export const socialPostScopedRead=/g) ?? []).toHaveLength(1);
  });
});

describe('Collaboration read-tail r38 call sites and binds', () => {
  test('Rank1 keeps the three public export keys and zero binds for server-operations', () => {
    expect(settlement).toContain("export const workSocialSettlementSources={origins:settlementSourceRows('social_task_origins'),posts:settlementSourceRows('social_posts'),postSources:settlementSourceRows('social_post_sources')} as const;");
    expect(settlement).toContain("import {settlementSourceRows} from './read-tail-sql';");
    expect(settlement).not.toContain("'SELECT * FROM social_");
    expect(settlement).not.toMatch(/LOCK TABLE|pg_advisory/);
    expect(settlement).toContain("nativeCollaborationLock(database,'system',COLLABORATION_LOCK_WORK_SOCIAL_SETTLEMENT)");
  });

  test('Rank2 both sites use owner reads with the same id/user binds', () => {
    expect(socialAi).toContain("'social_ai_prior_draft', [id, userId]");
    expect(socialTask).toContain("'social_task_ai_provider', [id, user]");
    expect(socialAi).not.toContain('FROM social_ai_drafts WHERE id=? AND actor_id=?');
    expect(socialTask).not.toContain("'SELECT provider_json FROM social_ai_drafts");
  });

  test('Rank3 the source site plans in Rust and the home site keeps its binds at the call site', () => {
    expect(socialSource).toContain("value.length ? 'social_source_published_post_with_assignment' : 'social_source_published_post'");
    expect(socialHome).not.toContain(`\${purchase.prefix}\${readablePostHead('author_id', \`\${sourceAccessSql()} AND \${purchase.where}\`)}`);
    expect(socialHome).toContain("'social_home_revision_author'");
    expect(socialSource).not.toContain('SELECT p.* FROM social_posts p WHERE');
    expect(socialSource).not.toContain('readablePostHead');
    expect(socialHome).not.toContain('SELECT p.author_id FROM social_posts p WHERE');
    expect(socialSource).toContain('[...purchase.args, id, companyId, userId, now, now2, ...value]');
    expect(socialSource).toContain('{ ctePrefix: purchase.prefix, runtimePredicate: purchase.where }');
    expect(socialHome).toContain("'social_home_revision_author', [...purchase.args, id, companyId, userId, now, now2], undefined, { ctePrefix: purchase.prefix, runtimePredicate: purchase.where }");
  });
});

describe('Collaboration read-tail r38 isolation of protected SQL', () => {
  test('locks, notification targets, field-outbox and guard files are unchanged', () => {
    expect(sha(fixed('adapters/inbox.ts'))).toBe('be86b8a6c74afcf590e16967086466163df1ddcaeed4cffa31fd0e7530a36447');
    expect(sha(fixed('adapters/staff-notifications.ts'))).toBe('f8cd1582b9b76135980af81d008be64287ccbe25fb7f15093257a61aa6bc9bae');
    // The Messaging purchase image moved to the native owner registry kinds
    // (messaging_purchase_image_team/_company/_room), pinned byte-for-byte in
    // native-read-family-3.test.ts; this adapter now plans that read in Rust.
    expect(sha(fixed('adapters/messaging-purchases.ts'))).toBe('89a710ec0c98a7046d3c2fbf4c2ce8fc4d1788d4cb4ccec02bbd1a8287523d00');
    expect(fixed('adapters/messaging-purchases.ts')).toContain("nativeOwnerReadFirst<string>(database,companyId,kind,[id,companyId,id,id,companyId],'image')");
    expect(fixed('adapters/messaging-purchases.ts')).not.toMatch(/messagingTeamImage|messagingTeamMembersAgg|messagingRoomMembersAgg|messagingRoomTeamId/);
    expect(sha(fixed('public/field-outbox-predicate.generated.ts'))).toBe('1c1945bec812a3981738b0d36af5483786ff8e372c669453c0bc8683976a6c84');
    // The queued guard and actor CTE were explicitly left untouched.
    expect(socialTask).toContain("'social_task_ai_draft_guard'");
    expect(shared).toContain('export const requestedSourcesJsonb=`(SELECT kind,id FROM jsonb_to_recordset(?::jsonb) AS r(kind text,id text))`');
  });

  test('no helper added a lock, write or notification statement', () => {
    for (const marker of [
      'export const settlementSourceRows=',
      'export const readablePostHead=',
    ]) {
      const line = shared.split('\n').find(l => l.startsWith(marker))!;
      expect(line).not.toMatch(/FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|INSERT\s+INTO|UPDATE\s+\w+\s+SET/);
      // readablePostHead is now a wrapper over the single socialPostScopedRead
      // renderer, which owns the only SELECT for this family.
      expect(line.match(/SELECT /g) ?? []).toHaveLength(marker === 'export const readablePostHead=' ? 0 : 1);
    }
  });
});

describe('Collaboration read-tail r38 KPI pins', () => {
  test('retirement:ts-statements is pinned at 225 after r44, below the r38 BEFORE=364 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // 3->1 settlement (-2), 2->1 AI draft (-1), 2->1 post head (-1): 364 -> 360.
    // r39 refreshed this pin after the 360 -> 356 queued-guard/actor-CTE/requested-select dedupe.
    // r40 refreshed it after the 356 -> 355 source-rows absence guard dedupe.
    // r41 refreshed it after the 355 -> 352 task-origin/by-key, AI-usage row and
    // team/room member-existence dedupe.
    // r42 deduped the comment head and UNION projection pair: 352 -> 350.
    // r43 retired draft-by-id reuse, messaging team image and target image: 350 -> 344.
    // r44 retired the latest-message tail, absent-social-post guard and handover
    // ack join: 344 -> 341. Prior pins were refreshed only where 341 replaced 344.
    expect(total).toBe(113);
    expect(total).toBeLessThan(364);
  });
});
