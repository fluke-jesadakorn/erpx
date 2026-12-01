import { describe, it, expect, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
vi.mock('../../../modules/quality/server/src/adapters/native-quality-read', () => ({
  RD_ALERT_HOLD_ID: 'quality_rd_alert_hold_id',
  nativeQualityPlanFirst: vi.fn(),
}));
import { qualityAlertHoldId } from '../../../modules/quality/server/src/adapters/purchases';
import { nativeQualityPlanFirst, RD_ALERT_HOLD_ID } from '../../../modules/quality/server/src/adapters/native-quality-read';

const src = (path: string) => resolve(process.cwd(), path);
const literal = /SELECT hold_id FROM inventory_quality_alerts WHERE id=\?/g;

describe('quality alert hold id lookup dedupe', () => {
  it('owns no TypeScript SELECT; the statement lives in the native owner registry', () => {
    const purchases = readFileSync(src('modules/quality/server/src/adapters/purchases.ts'), 'utf8');
    const record = readFileSync(src('modules/quality/server/src/adapters/record-purchases.ts'), 'utf8');
    const plans = readFileSync(src('modules/quality/server/src/adapters/native_quality_read_sql.rs'), 'utf8');
    expect(purchases.match(literal) ?? []).toHaveLength(0);
    expect(record.match(literal) ?? []).toHaveLength(0);
    expect(plans.match(literal) ?? []).toHaveLength(1);
  });

  it('keeps the transaction-bound lookup on the caller unit and the committed lookup on the owner', () => {
    const purchases = readFileSync(src('modules/quality/server/src/adapters/purchases.ts'), 'utf8');
    const record = readFileSync(src('modules/quality/server/src/adapters/record-purchases.ts'), 'utf8');
    expect(purchases).toContain('nativeQualityPlanFirst<{hold_id:string}>(RD_ALERT_HOLD_ID,[id],database)');
    expect(purchases).toContain('target.kind==="alert"?await qualityAlertHoldId(database,target.id)');
    expect(record).toContain('nativeQualityReadFirst<{hold_id:string}>(RD_ALERT_HOLD_ID,[id],holding)');
    expect(record).not.toContain('qualityAlertHoldId(database,id)');
  });

  it('resolves the hold id through the native plan with one unscoped bind', async () => {
    const db = { native: true } as never;
    vi.mocked(nativeQualityPlanFirst).mockResolvedValueOnce({ hold_id: 'hold-1' });
    await expect(qualityAlertHoldId(db, 'alert-1')).resolves.toBe('hold-1');
    expect(nativeQualityPlanFirst).toHaveBeenCalledWith(RD_ALERT_HOLD_ID, ['alert-1'], db);
  });
});
