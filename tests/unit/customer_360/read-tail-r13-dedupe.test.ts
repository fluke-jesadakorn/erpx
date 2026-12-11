import { existsSync, readFileSync, readdirSync } from 'node:fs';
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

    // The TS timeline transport is deleted; the retained bridge imports only
    // the scope binds and Rust owns every events statement.
    expect(existsSync(resolve(srcRoot, 'adapters/timeline.ts'))).toBe(false);
    const bridge = src('native-customer-360-read.ts');
    expect(bridge).not.toContain('scopedProjection');
    expect(bridge).not.toContain('const eventSelect=');
    expect(bridge).not.toContain('const eventRow=');
    expect(bridge).not.toContain('customerTimelineEvents');
    expect(bridge).toContain("import { timelinePurchasedSupport, timelineScope, timelineSupportVisible } from './customer-read-sources';");
    expect(bridge).not.toContain('export const RD_TIMELINE_EVENTS'); // retired export; Rust owns the kind family
    expect(src('native_360_read_sql.rs')).toContain('pub const RD_TIMELINE_EVENTS_32: &str = "c360_rd_timeline_events_32";');
  });

  it('r3-r12 helpers, locks, native reads and cross-owner pins stay untouched', () => {
    const reads = src('customer-read-sources.ts');
    expect(reads).not.toContain('customerVisiblePredicate('); // retired: Rust-owned visibility kinds
    expect(reads).not.toContain('export const companyScopeSource ='); // r18: native read plan
    const obligations = src('package-obligations.ts');
    expect(obligations).toContain("nativeC360ReadStatement('c360_rd_portal_package_obligations',[input.companyId])"); // r20: whole fact UNION is native
    expect(obligations).not.toContain('RD_PORTAL_PACKAGE_OBLIGATIONS');
    expect(obligations).toContain('nativeC360LockStatement(LK_PORTAL_ACTIONS_SOURCE,[])'); // r20: lock kind
    expect(obligations).toContain('assertPortalAuthorityPackageObligationSources');
    expect(obligations).not.toContain('const supportConclusionExists=');
    expect(obligations).not.toContain('LOCK TABLE customer_portal_actions');
    expect(obligations).not.toContain('${actionHead.sql}');
    expect(obligations).not.toContain('${ackHead.sql}');
    // The TS portal transport is deleted; its action reads are Rust-owned
    // native-plan kinds and the retained bridge plans them without caller SQL.
    expect(existsSync(resolve(srcRoot, 'adapters/portal.ts'))).toBe(false);
    const rustPortal = src('native_360_read_sql.rs');
    expect(rustPortal).toContain('const SQL_PORTAL_ACTION_BY_KEY: &str = "SELECT id,binding_id,order_id,action,status,created_at,request_hash,user_id FROM customer_portal_actions WHERE request_key=?"'); // r15: planned natively
    expect(src('native-customer-360-read.ts')).toContain('export function nativeC360ReadStatement(');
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
