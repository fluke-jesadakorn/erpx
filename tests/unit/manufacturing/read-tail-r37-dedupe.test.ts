import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const srcRoot = resolve(__dirname, '../../../modules/manufacturing/server/src');
const adapter = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const publicSrc = (name: string) => readFileSync(resolve(srcRoot, 'public', name), 'utf8');
const sha256 = (text: string) => createHash('sha256').update(text).digest('hex');

/** Cutover: the r37 projection-from-source emitter (relocated into purchases.ts
 * in round 17) is deleted with every other TS purchased-source emitter; the
 * frozen Rust plans in public/native_command.rs carry those heads and
 * metric-purchases is a native-gate shim (cf. r24 suite). */
const NATIVE_COMMAND_SHA256 = '0a3bcfed70df2dc8db900eb4927a7aaf45c06083166280ffb3131cf4f9a9c2cb';
const FINANCE_RECORD_SHA256 = 'd4cc5df2ac4b77f15712a1209e1129108b75b284e39a780d342436d813ae1acc';
const COMMAND_CALLER_SHA256 = '90886072aa1c57a02fc2c43b0a5ac11b0454736ad4cc7c37cd94cae5952ac153';
const OBLIGATIONS_CALLER_SHA256 = 'c6b528409cd8e39d53c5eb1f3baa6a84277bd2853e5f30d4c1963616273eb657';

describe('manufacturing read-tail r37 purchased-source emitter cutover', () => {
  it('deletes every TS emitter and the spec/order/record row builders from purchases.ts', () => {
    const purchases = adapter('purchases.ts');
    for (const emitter of [
      'manufacturingProjectionFromSelect',
      'manufacturingPurchaseScopedRows',
      'manufacturingIdSelect',
      'manufacturingClockCte',
      'manufacturingJsonbAggSql',
      'manufacturingPurchaseRecordBranchSelect',
      'manufacturingPurchaseRecordRows',
      'manufacturingPurchaseSpecificationRows',
      'manufacturingPurchaseOrderRows',
      'packageClockSql',
    ]) expect(purchases).not.toContain(emitter);
    expect(purchases).not.toContain('SELECT');
    expect(purchases).toContain('MANUFACTURING_RD_PURCHASE_WORKSPACE_RECORDS');
    expect(purchases).toContain('MANUFACTURING_RD_PURCHASE_SOURCE_SPECIFICATION');
    expect(purchases).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES_ROW_SHARE');
    expect(purchases).toContain('manufacturingPurchaseSourceReadLocks');
    const publicPurchases = publicSrc('purchases.ts');
    expect(publicPurchases).not.toContain('manufacturingPurchaseSpecificationRows');
    expect(publicPurchases).not.toContain('manufacturingPurchaseOrderRows');
    expect(publicPurchases).not.toContain('manufacturingPurchaseRecordRows');
  });

  it('cuts metric-purchases to the native gate and keeps retired fragment files absent', () => {
    const metric = adapter('metric-purchases.ts');
    expect(metric).toContain('requireManufacturingPurchasedRead');
    expect(metric).not.toContain('manufacturingPurchaseScopedRows(');
    expect(metric).not.toContain('manufacturingProjectionFromSelect(');
    expect(metric).not.toContain('manufacturingClockCte(');
    expect(adapter('executive-metric-projections.ts')).toContain('MANUFACTURING_RD_METRIC_ORDERS_MONTH_ENFORCED');
    expect(adapter('attachment-purchases.ts')).toContain('MANUFACTURING_GUARD_ATTACHMENT_PURCHASE_SOURCE');
    expect(adapter('attachment-purchases.ts')).not.toContain('manufacturingPurchaseScopedRows(');
    for (const retired of ['manufacturing-read-tail-r17-sql.ts', 'manufacturing-read-tail-r24-sql.ts', 'manufacturing-read-tail-r37-sql.ts']) {
      expect(existsSync(resolve(srcRoot, 'adapters', retired)), retired).toBe(false);
    }
    expect(existsSync(resolve(srcRoot, 'adapters/record-purchases.ts'))).toBe(false);
  });

  it('keeps settlement/obligation sources retired to the native RD plan', () => {
    const obligations = adapter('package-obligations.ts');
    expect(obligations).not.toContain('manufacturingPackageSettlementOrdersCte');
    expect(obligations).not.toContain('manufacturingPackageSettlementSources');
    expect(obligations).not.toContain('manufacturingSettlementFactSelect(');
    expect(obligations.split('SELECT').length - 1).toBe(0);
    expect(obligations).toContain('MANUFACTURING_RD_PACKAGE_OBLIGATIONS_FACTS');
    expect(obligations).toContain('MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS');
  });

  it('leaves locks/native/cross-owner witnesses untouched', () => {
    expect(sha256(publicSrc('native_command.rs'))).toBe(NATIVE_COMMAND_SHA256);
    expect(sha256(adapter('finance-record-sources.ts'))).toBe(FINANCE_RECORD_SHA256);
    expect(sha256(adapter('production-command-sources.ts'))).toBe(COMMAND_CALLER_SHA256);
    expect(sha256(adapter('package-obligations.ts'))).toBe(OBLIGATIONS_CALLER_SHA256);
    expect(adapter('finance-record-sources.ts')).toContain('MANUFACTURING_LOCK_PLANNING_SOURCES');
    expect(adapter('production-command-sources.ts')).toContain('MANUFACTURING_LOCK_ORDER');
  });

  it('keeps the manufacturing owner SELECT KPI at the post-cutover baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBe(15); // cutover: purchases.ts emitter SELECTs (6) deleted, metric shim re-adds 1 (cf. r24)
  });
});
