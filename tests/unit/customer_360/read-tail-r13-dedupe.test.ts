import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));

const srcRoot = resolve(__dirname, '../../../modules/customer-360/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

describe('Customer 360 read-tail scoped-projection retirement', () => {
  it('retires the TS scoped-projection head and its scope CTE rendering; Rust kinds own the SQL', () => {
    const reads = src('customer-read-sources.ts');
    expect(reads).not.toContain('scopedProjection');
    expect(reads).not.toContain('companyScopeSource');
    expect(reads).not.toContain('finalRootOwnerProjectionSources');
    expect(reads).toContain('export function timelineScope(');
    expect(reads).toContain('...legal.values');

    const timeline = src('timeline.ts');
    expect(timeline).not.toContain('scopedProjection');
    expect(timeline).not.toContain('const eventSelect=');
    expect(timeline).not.toContain('const eventRow=');
    expect(timeline).not.toContain('customerTimelineEvents');
    expect(timeline).toContain('timelineScope, timelineSupportVisible, timelinePurchasedSupport } from "./customer-read-sources"');
    expect(timeline).toContain('async function timelineEventValues(');
  });

  it('r3-r12 helpers, locks, native reads and cross-owner pins stay untouched', () => {
    const reads = src('customer-read-sources.ts');
    expect(reads).not.toContain('customerVisiblePredicate('); // retired: Rust-owned visibility kinds
    expect(reads).not.toContain('export const companyScopeSource ='); // r18: native read plan
    const obligations = src('package-obligations.ts');
    expect(obligations).toContain('nativeC360ReadStatement(RD_PORTAL_PACKAGE_OBLIGATIONS,[input.companyId])'); // r20: whole fact UNION is native
    expect(obligations).toContain('nativeC360LockStatement(LK_PORTAL_ACTIONS_SOURCE,[])'); // r20: lock kind
    expect(obligations).toContain('assertPortalAuthorityPackageObligationSources');
    expect(obligations).not.toContain('const supportConclusionExists=');
    expect(obligations).not.toContain('LOCK TABLE customer_portal_actions');
    expect(obligations).not.toContain('${actionHead.sql}');
    expect(obligations).not.toContain('${ackHead.sql}');
    const portal = src('portal.ts');
    expect(portal).not.toContain('SELECT id,binding_id,order_id,action,status,created_at,request_hash,user_id FROM customer_portal_actions WHERE'); // r15: planned natively
    expect(portal).toContain('nativeC360ReadStatement(');
    const native: string[] = [];
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.rs')) native.push(readFileSync(path, 'utf8'));
      }
    };
    walk(srcRoot);
    expect(native.some((source) => source.includes('scopedProjection'))).toBe(false);
  });

  it('retirement:ts-statements is 0 (was BEFORE=7, expected 4, now 0)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(0);
    expect(total).toBeLessThan(7);
  });
});
