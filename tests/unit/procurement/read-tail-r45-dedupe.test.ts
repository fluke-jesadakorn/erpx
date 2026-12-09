import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { attachmentVersionWitness } from '../../../modules/procurement/server/src/adapters/read-tail-r28';
import { commandReceiptMissing } from '../../../modules/procurement/server/src/adapters/read-tail-r44';

const src = (name: string) => readFileSync(
  new URL(`../../../modules/procurement/server/src/adapters/${name}`, import.meta.url), 'utf8',
);
const count = (s: string, needle: string) => s.split(needle).length - 1;
const STEPS = 'STEPS';
const SEED = "CASE WHEN command.result_json::jsonb->>'version' ~ '^[1-9][0-9]*$' THEN (command.result_json::jsonb->>'version')::bigint END";

// Byte oracles recorded verbatim from the BEFORE=99 source renderings.
const RETURNED_WITNESS =
  "  AND EXISTS(WITH RECURSIVE versions(version) AS(SELECT CASE WHEN command.result_json::jsonb->>'version' ~ '^[1-9][0-9]*$' THEN (command.result_json::jsonb->>'version')::bigint END UNION SELECT binding.next_version FROM versions\n" +
  '   JOIN (STEPS) binding ON binding.previous_version=versions.version AND binding.company_id=returned.company_id\n' +
  "   AND binding.target_type='commerce_return' AND binding.target_id=returned.id WHERE binding.next_version<=returned.version)\n" +
  '   SELECT 1 FROM versions WHERE version=returned.version)';

describe('Procurement read-tail r45 native attachment source-image cut', () => {
  test('r28 defaults still render the RFQ and supplier-bill witnesses byte-identically', () => {
    expect(attachmentVersionWitness(STEPS, 'r', 'procurement_rfq')).toBe(
      '  AND EXISTS(WITH RECURSIVE versions(version) AS(SELECT event.version UNION SELECT binding.next_version FROM versions\n' +
      '   JOIN (STEPS) binding ON binding.previous_version=versions.version AND binding.company_id=r.company_id\n' +
      "   AND binding.target_type='procurement_rfq' AND binding.target_id=r.id WHERE binding.next_version<=r.version)\n" +
      '   SELECT 1 FROM versions WHERE version=r.version)',
    );
    expect(attachmentVersionWitness(STEPS, 'bill', 'supplier_bill_match')).toBe(
      '  AND EXISTS(WITH RECURSIVE versions(version) AS(SELECT event.version UNION SELECT binding.next_version FROM versions\n' +
      '   JOIN (STEPS) binding ON binding.previous_version=versions.version AND binding.company_id=bill.company_id\n' +
      "   AND binding.target_type='supplier_bill_match' AND binding.target_id=bill.id WHERE binding.next_version<=bill.version)\n" +
      '   SELECT 1 FROM versions WHERE version=bill.version)',
    );
  });

  test('parameterized seed renders the RETURNED command-receipt witness byte-identically', () => {
    expect(attachmentVersionWitness(STEPS, 'returned', 'commerce_return', SEED)).toBe(RETURNED_WITNESS);
    expect(commandReceiptMissing('command', `command.record_id=returned.id AND ${RETURNED_WITNESS}`)).toBe(
      `NOT EXISTS(SELECT 1 FROM command_receipts command WHERE command.record_id=returned.id AND ${RETURNED_WITNESS})`,
    );
  });

  test('package-obligations RETURNED frame delegates and keeps the command alias', () => {
    const o = src('package-obligations.ts');
    expect(o).not.toContain("import {attachmentVersionWitness} from './read-tail-r28';"); // RETURNED frame now plans in Rust
    expect(count(o, '${attachmentVersionWitness(')).toBe(0);
    expect(o).not.toContain('${attachmentVersionWitness(recordAttachmentVersionSteps,"r","procurement_rfq")}');
    expect(o).not.toContain('${attachmentVersionWitness(recordAttachmentVersionSteps,"bill","supplier_bill_match")}');
    expect(o).not.toContain('${attachmentVersionWitness(recordAttachmentVersionSteps,"returned","commerce_return",');
    expect(o).not.toContain(SEED);
    expect(o).toContain('PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS');
    expect(count(o, "AND binding.target_type='commerce_return' AND binding.target_id=returned.id")).toBe(0);
    expect(count(o, '${commandReceiptMissing(')).toBe(0);
  });

  test('attachment-read-sources plans both attachment source images natively', () => {
    const a = src('attachment-read-sources.ts');
    expect(a).toContain("import {nativeProcurementReadFirst,PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE,PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE} from './native-procurement-read';");
    expect(a).toContain("target==='procurement_rfq'?PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE:PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE");
    expect(a).not.toContain('read-tail-r45');
    expect(a).not.toContain('procurementAttachmentReadOuterFrame');
    expect(a).not.toContain('arraySelectBy');
    expect(a).not.toContain('procurementCommandSourceImage');
    expect(a).not.toContain('jsonbAggBy');
    expect(a).not.toContain('db.prepare(');
  });

  test('the r45 SQL helper is deleted while writes, locks and native readers stay untouched', () => {
    expect(readdirSync(new URL('../../../modules/procurement/server/src/adapters/', import.meta.url)).includes('read-tail-r45.ts')).toBe(false);
    expect(src('read-tail-sql.ts')).toContain('SELECT 1 FROM command_receipts WHERE command_id=?');
    expect(src('read-tail-sql.ts')).toContain('export const pointRead =');
    expect(src('package-obligations.ts')).toContain('PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES');
    expect(src('purchases.ts')).toContain('PROCUREMENT_LOCK_SOURCE_');
    expect(src('bill-purchases.ts')).toContain('PROCUREMENT_LOCK_PURCHASE_RECEIPT_ROW');
    expect(src('attachment-purchases.ts')).toContain('PROCUREMENT_LOCK_ATTACHMENT_');
    expect(src('read-tail-r44.ts')).toContain('export const commandReceiptMissing =');
    expect(src('read-tail-r44.ts')).toContain('export const commandReceiptEventWitness =');
    for (const [n, e] of [
      ['r19', 'tableRead'], ['r20', 'receiptCount'], ['r21', 'jsonbAggBy'], ['r22', 'jsonbAggJoinBy'],
      ['r23', 'billReceiptBinding'], ['r24', 'eligiblePurchaseCount'], ['r25', 'foreignBillReceiptWitness'],
      ['r26', 'fulfillmentLinesBy'], ['r27', 'settingsRead'], ['r28', 'attachmentVersionWitness'],
      ['r29', 'policyVersionGuard'], ['r30', 'orderScopedAggregate'], ['r31', 'sourceImage'],
      ['r32', 'progressOrderAggregate'], ['r33', 'quotedProjection'], ['r34', 'calendarScopedListRead'],
      ['r35', 'quotedFromSource'], ['r38', 'lineSourceWitness'], ['r39', 'actualSourceExists'],
      ['r40', 'billMatchProjection'], ['r41', 'openPromiseByOrder'],
    ] as const) expect(src(`read-tail-${n}.ts`)).toContain(`export const ${e} =`);
  });

  test('worktree SELECT count is strictly lower than the recorded BEFORE=73', () => {
    const root = new URL('../../../modules/procurement/server/src/', import.meta.url);
    const files: URL[] = [];
    const walk = (dir: URL) => {
      for (const entry of readdirSync(dir, { withFileTypes: true }) as Dirent[]) {
        const p = new URL(entry.name + (entry.isDirectory() ? '/' : ''), dir);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) files.push(p);
      }
    };
    walk(root);
    const total = files.reduce((n, p) => n + (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length, 0);
    expect(total).toBeLessThan(73);
    expect(total).toBe(43); // r46 native fixed read/guard family retired seven more TS SELECT literals (62 -> 55); calendar facts + supply package-obligations native cut retired eight more (55 -> 47); executive/attachment seven-site cut retired four more (47 -> 43).
  });
});
