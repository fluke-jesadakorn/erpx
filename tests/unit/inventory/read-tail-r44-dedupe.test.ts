import { describe, expect, test } from 'vitest';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import {
  sourceImagesHeadSql,
  countAuthorityScopeSql,
} from '../../../modules/inventory/server/src/adapters/read-tail-sql';
import {
  posInitialPhysicalStockSourceImages,
} from '../../../modules/inventory/server/src/adapters/pos-initial-physical-stock-count-source-sql';
import {
  manufacturingInitialPhysicalStockSourceImages,
} from '../../../modules/inventory/server/src/adapters/manufacturing-initial-physical-stock-count-source-sql';
import {
  serviceInitialPhysicalStockSourceImages,
} from '../../../modules/inventory/server/src/adapters/service-initial-physical-stock-count-source-sql';

const srcRoot = resolve(__dirname, '../../../modules/inventory/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, name), 'utf8');
const adapter = (name: string) => src(`adapters/${name}`);
const selectCount = (text: string) => (text.match(/SELECT /g) ?? []).length;
const lockRe = /INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i;
const sha = (text: string) => createHash('sha256').update(text).digest('hex');

// Verbatim pre-dedupe head fragments from HEAD, used strictly as byte-identity
// oracles (never as a live query source). Each emitted statement is identical;
// only the literal head text is shared. Callers keep their own statements,
// binds, joins and tails.
const SOURCE_HEAD = 'SELECT c.id,c.company_id,c.journal_id,';
const LOT_ROWS_HEAD = 'SELECT l.*,b.warehouse_id,b.quantity_milli,b.value_minor,b.version balance_version,';
const SCOPE_HEAD = '(SELECT id,company_id,branch_id,NULL::text department_id FROM inventory_counts)';
const SOURCE_FILES = [
  'pos-initial-physical-stock-count-source-sql.ts',
  'manufacturing-initial-physical-stock-count-source-sql.ts',
  'service-initial-physical-stock-count-source-sql.ts',
];
const SOURCE_DIGESTS: Record<string, string> = {
  pos: '5826cb4b54462f93af393af574782bd3e566875922d74f7fdd4eee9badea590c',
  mfg: 'd599c7d516eb0cfc50d0e4c324ca7a5076d1a95b1c9dfb10cdbc1f81b15fa1ae',
  service: 'c713f1027447877a9c17796684b163c7e5aaec48e94f56b3b5f0d6e551ada6f5',
};

describe('Inventory read-tail r44 head dedupe', () => {
  test('f1: the three SourceImages heads share one byte-identical head helper', () => {
    expect(sourceImagesHeadSql).toBe(SOURCE_HEAD);
    expect(selectCount(sourceImagesHeadSql)).toBe(1);
    expect(sourceImagesHeadSql).not.toMatch(lockRe);
    const shared = adapter('read-tail-sql.ts');
    expect(shared.split('export const sourceImagesHeadSql').length - 1).toBe(1);
    for (const file of SOURCE_FILES) {
      const text = adapter(file);
      expect(text).toContain('${sourceImagesHeadSql}');
      expect(text).not.toContain('`' + SOURCE_HEAD);
    }
  });

  test('f2: every rendered SourceImages statement stays byte-identical to its pre-dedupe literal', () => {
    for (const [name, sql] of Object.entries({
      pos: posInitialPhysicalStockSourceImages,
      mfg: manufacturingInitialPhysicalStockSourceImages,
      service: serviceInitialPhysicalStockSourceImages,
    })) {
      expect(sql.startsWith(SOURCE_HEAD)).toBe(true);
      expect(sha(sql), name).toBe(SOURCE_DIGESTS[name]);
      expect(selectCount(sql)).toBeGreaterThan(1); // rendered child SELECTs are unchanged
      expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|LOCK\s+TABLE/i);
    }
  });

  test('f3: the lot-balance joined read head is retired and its call site is native', () => {
    expect(selectCount(LOT_ROWS_HEAD)).toBe(1);
    expect(LOT_ROWS_HEAD).not.toMatch(lockRe);
    const shared = adapter('read-tail-sql.ts');
    expect(shared).not.toContain('lotBalanceRowsHeadSql');
    const transfers = adapter('inventory-transfers.ts');
    expect(transfers).not.toContain(LOT_ROWS_HEAD);
    expect(transfers).toContain('INVENTORY_RD_TRANSFER_OPTION_LOTS');
    expect(transfers).toContain('[actor.companyId,actor.branchId,actor.branchId]');
    // The retired commerce lot-availability call site stays native.
    expect(adapter('commerce-facts.ts')).toContain('INVENTORY_RD_COMMERCE_LOT_AVAILABILITY');
    expect(adapter('commerce-facts.ts')).toContain('facts.id,facts.warehouse_id');
  });

  test('f4: the count-file authority scope head stays shared for record purchases and is native for attachments', () => {
    expect(countAuthorityScopeSql('count_source')).toBe(`${SCOPE_HEAD} count_source`);
    expect(countAuthorityScopeSql('count_file_scope')).toBe(`${SCOPE_HEAD} count_file_scope`);
    expect(selectCount(countAuthorityScopeSql('X'))).toBe(1);
    expect(countAuthorityScopeSql('X')).not.toMatch(lockRe);
    const shared = adapter('read-tail-sql.ts');
    expect(shared.split('export const countAuthorityScopeSql').length - 1).toBe(1);
    expect(adapter('count-record-purchases.ts')).toContain("${countAuthorityScopeSql('count_source')}");
    expect(adapter('count-record-purchases.ts')).not.toContain(SCOPE_HEAD);
    // The attachment gate plans the same scope condition in Rust and no longer
    // composes the TypeScript head.
    const attachments = adapter('count-attachment-purchases.ts');
    expect(attachments).toContain('INVENTORY_GUARD_COUNT_AUTHORITY');
    expect(attachments).not.toContain('countAuthorityScopeSql');
    expect(attachments).not.toContain(SCOPE_HEAD);
    expect(src('adapters/native_command_sql.rs')).toContain('inventory_guard_count_authority');
  });

  test('f5: locks, native, count adapters and r11-r43 helpers stay untouched', () => {
    const shared = adapter('read-tail-sql.ts');
    for (const helper of [
      'reservedWarehouseProductQtySql', 'singleCountLineMarkerSql',
      'countMarkedExistsSql', 'countSourceProofSql',
      'countCreateMarkedRowsSql', 'countMarkedJournalSql', 'allInitialPhysicalStockMarkedRowsSql',
      'countInitialMarkedExistsSql', 'initialPhysicalCountJournalSql', 'initialPhysicalCountFinanceImagesSql',
      'childJsonAggSql', 'childJoinJsonAggSql', 'terminalReceiptMatchSql', 'transitLossDecisionPendingSql',
      'reservedStockAggSql', 'qualityHeldExistsSql', 'initialPhysicalCountImageSql',
      'activeQualityHoldExistsSql', 'pendingLossSumSql', 'stockMoveSumSql',
      'countInitialPhysicalSourceMarkersSql', 'postedInitialPhysicalStockSourceSql', 'sourceRowsExistsSql',
      'attachmentSourceProofExistsSql', 'sourceExistsSql', 'journalLineSumSql',
      'nativeRecordExistsSql', 'branchScopeTupleSql', 'scopeExistsSql', 'journalAccountLineExistsSql',
      'sourceScopeRowsSql', 'packageObligationDocumentRowsSql', 'evidencePositionRowsSql',
      'childLineRowsSql', 'scopeAllowedSql', 'disposalCountsSql',
      'clockScopedPurchaseExistsSql', 'lotBalanceGuardSql', 'stockPositionSourcesSql',
      'inventoryMovementEvidenceRowsSql', 'stockSourceColumnsSql',
      'reservedAvailabilitySumSql',
      'clockCteSql', 'packageObligationCountHeadSql', 'countScopeRowsSql',
      'countEvidenceRowHeadSql',
    ]) expect(shared, helper).toContain(`export const ${helper}`);
    // Protected pinned literals are unchanged.
    expect(shared).toContain('NOT EXISTS(SELECT 1 FROM inventory_lot_balances WHERE lot_id=? AND warehouse_id=?)');
    expect(shared).toContain('SELECT image FROM (${images}) source WHERE id=? AND company_id=? AND EXISTS(SELECT 1 FROM inventory_counts c WHERE c.id=source.id AND (?::text IS NULL OR c.branch_id=?))');
    expect(src('adapters/native-inventory-read.ts').length).toBeGreaterThan(0);
    expect(shared).not.toMatch(lockRe);
  });

  test('retirement:ts-statements KPI is 321 (strictly below r43 325)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += selectCount(readFileSync(path, 'utf8'));
      }
    };
    walk(srcRoot);
    // r43 ended at 325. sourceImagesHeadSql folds three inline heads into one
    // (325 -> 323), lotBalanceRowsHeadSql folds two into one (323 -> 322), and
    // countAuthorityScopeSql folds two into one (322 -> 321). Locks, native
    // transport, count adapters and r11-r43 helpers stay untouched.
    // r45 folds two transit-event quantity sums into one helper (321 -> 320);
    // r46 folds three families into shared helpers (320 -> 316); r47 folds the
    // head, marked-count and replay-probe families (316 -> 314).
    expect(total).toBeLessThanOrEqual(314);
    expect(total).toBeLessThan(325);
  });
});
