import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import { planSql } from '../../support/collaboration/native-plan';
import {
  socialPurchaseActorCte,
  socialPurchaseActorExists,
  socialPurchaseActorFeature,
} from '../../../modules/collaboration/server/src/adapters/read-tail-sql';

const adapters = resolve(__dirname, '../../../modules/collaboration/server/src/adapters');
const src = (f: string) => readFileSync(resolve(adapters, f), 'utf8');
const planner = src('notification_statement.rs');
const purchase = src('work-task-purchase-source.ts');

const KINDS = [
  'social_purchase_actor_feature_head',
  'social_purchase_actor_exists_head',
  'social_purchase_actor_cte_head',
  'social_purchase_actor_cte_close',
  'work_task_social_purchase_predicate_head',
] as const;

describe('Social purchase-actor fragments on the native planner (W329)', () => {
  it('all five fragments are owner-registered and read-only', () => {
    for (const kind of KINDS) {
      expect(planner).toContain(`"${kind}" =>`);
      const line = planner.split('\n').find(l => l.includes(`"${kind}" =>`))!;
      if (kind === 'social_purchase_actor_cte_close') {
        expect(line).toContain('") "');
      } else {
        expect(line).toMatch(/SELECT |EXISTS\(SELECT/);
      }
      expect(line).not.toMatch(/INSERT\s+INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM|FOR\s+UPDATE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  it('head/body compositions reproduce the retained TS helpers byte for byte', () => {
    expect(planSql('social_purchase_actor_feature_head') + 'PREDICATE').toBe(
      socialPurchaseActorFeature('PREDICATE'),
    );
    expect(planSql('social_purchase_actor_exists_head') + 'PREDICATE)').toBe(
      socialPurchaseActorExists('PREDICATE'),
    );
    expect(
      planSql('social_purchase_actor_cte_head') + 'BODY' + planSql('social_purchase_actor_cte_close'),
    ).toBe(socialPurchaseActorCte('BODY'));
    expect(planSql('work_task_social_purchase_predicate_head') + 'post.native_social)').toBe(
      'EXISTS(SELECT 1 FROM social_task_origins origin JOIN social_posts post ON post.id=origin.post_id AND post.company_id=t.company_id WHERE origin.task_id=t.id AND post.native_social)',
    );
  });

  it('the in-scope purchase-source consumer fetches the native head, not the TS guard', () => {
    expect(purchase).toContain("nativeInboxSqlFragment('system','work_task_social_purchase_predicate_head')");
    expect(purchase).not.toContain('read-tail-sql');
    expect(purchase).not.toContain('socialTaskOriginGuard');
  });
});
