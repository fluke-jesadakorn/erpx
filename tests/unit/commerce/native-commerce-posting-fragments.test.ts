import { readFile } from 'node:fs/promises';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import {
  commerceBuiltStamp,
  commerceRolloutHead,
  isCommerceEngScheduledFragment,
  isCommerceProdScheduledFragment,
} from '../../../modules/commerce/server/src/adapters/native-commerce-read';

const rust = await readFile(
  new URL('../../../modules/commerce/server/src/adapters/native_commerce_read_sql.rs', import.meta.url),
  'utf8',
);
const rustContract = (name: string) => {
  const match = rust.match(new RegExp(`pub const ${name}: &str =\\s*"([^"]*)";`));
  if (!match) throw new Error(`MISSING_RUST_SCHEDULED_CONTRACT:${name}`);
  return match[1]!;
};

const head = commerceRolloutHead('posting_entry_scope.company_id', 'procurement');
const prodFragment = `${head}(CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))`;
const builtFragment = `${head}(CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND EXISTS(SELECT 1 FROM company_release_acceptances release WHERE release.software_version='release-abc123') ELSE FALSE END))`;
const engFragment = `(SELECT (${head}(CASE WHEN f.module_id='legal' THEN TRUE ELSE FALSE END)) OR EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.enabled)) FROM (SELECT posting_entry_scope.company_id::text company_id) engineering_subject)`;

describe('native Commerce posting scheduled-fragment contract', () => {
  it('shares byte-identical heads and tails with the Rust registry', () => {
    expect(rustContract('COMMERCE_SCHEDULED_FEATURE_EXISTS_HEAD')).toBe(
      "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id={company} AND f.module_id='{module}' AND ",
    );
    expect(rustContract('COMMERCE_SCHEDULED_FEATURE_ENG_PREFIX')).toBe('(SELECT (');
    expect(rustContract('COMMERCE_SCHEDULED_FEATURE_ENG_TAIL')).toBe(
      'FROM (SELECT {company}::text company_id) engineering_subject)',
    );
    expect(rustContract('COMMERCE_SCHEDULED_FEATURE_PROD_TAIL')).toBe('AND FALSE)) END))');
  });

  it('fills rollout heads for both posting scopes without re-substitution', () => {
    expect(commerceRolloutHead('posting_entry_scope.company_id', 'finance')).toBe(
      "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=posting_entry_scope.company_id AND f.module_id='finance' AND ",
    );
    expect(commerceRolloutHead('entry_scope.company_id', 'inventory')).toContain("f.company_id=entry_scope.company_id AND f.module_id='inventory'");
    expect(commerceRolloutHead('{module}', 'finance')).toContain('f.company_id={module} AND');
  });

  it('accepts only the exact production unbuilt shape', () => {
    expect(isCommerceProdScheduledFragment(prodFragment, head)).toBe(true);
    // Tampered head, acceptance segment, engineering segment, missing tail,
    // and a second rollout occurrence all fail closed.
    expect(isCommerceProdScheduledFragment(`x${prodFragment}`, head)).toBe(false);
    expect(isCommerceProdScheduledFragment(`${prodFragment} OR TRUE`, head)).toBe(false);
    expect(isCommerceProdScheduledFragment(builtFragment, head)).toBe(false);
    expect(isCommerceProdScheduledFragment(`${prodFragment} FROM company_feature_rollouts`, head)).toBe(false);
    expect(isCommerceProdScheduledFragment(prodFragment.replace('posting_entry_scope.company_id', 'other.company_id'), head)).toBe(false);
  });

  it('extracts the built stamp only from the exact stamped shape', () => {
    expect(commerceBuiltStamp(builtFragment, head)).toBe('release-abc123');
    expect(commerceBuiltStamp(prodFragment, head)).toBeUndefined();
    expect(commerceBuiltStamp(builtFragment.replace('release-abc123', 'unbuilt'), head)).toBeUndefined();
    expect(commerceBuiltStamp(`${builtFragment} EXISTS(SELECT 1 FROM engineering_verification_contexts)`, head)).toBeUndefined();
    expect(commerceBuiltStamp(builtFragment, commerceRolloutHead('posting_entry_scope.company_id', 'finance'))).toBeUndefined();
  });

  it('accepts only the exact engineering wrap for the posting scope', () => {
    expect(isCommerceEngScheduledFragment(engFragment, 'posting_entry_scope.company_id')).toBe(true);
    // FALSE-accepted segment (non-release module) still validates.
    const falseEng = `(SELECT (FALSE OR EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.enabled)) FROM (SELECT entry_scope.company_id::text company_id) engineering_subject)`;
    expect(isCommerceEngScheduledFragment(falseEng, 'entry_scope.company_id')).toBe(true);
    expect(isCommerceEngScheduledFragment(engFragment, 'entry_scope.company_id')).toBe(false);
    expect(isCommerceEngScheduledFragment(engFragment.replace('engineering_verification_contexts', 'other_contexts'), 'posting_entry_scope.company_id')).toBe(false);
    expect(isCommerceEngScheduledFragment(` ${engFragment}`, 'posting_entry_scope.company_id')).toBe(false);
  });
});
