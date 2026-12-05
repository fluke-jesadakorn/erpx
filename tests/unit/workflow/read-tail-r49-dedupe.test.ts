import { readFile, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));
import { commandReceiptsProjectionSql } from '../../../modules/workflow/server/src/adapters/closed-projection-sources';
import {
  commandReceiptByCommandSql,
  receiptRecordIdSql,
  exportReceiptResultSql,
} from '../../../modules/workflow/server/src/adapters/receipt-sql';

const srcRoot = resolve(__dirname, '../../../modules/workflow/server/src');
const src = (rel: string) => readFile(resolve(srcRoot, rel), 'utf8');

/** Byte oracle captured from HEAD 0146e08219e796645b1706246be7c86eeacc42d6 before the r49 dedupe. */
const exportResultOracle = 'SELECT result_json FROM command_receipts WHERE command_id=? AND operation=?';
const recordIdOracle = 'SELECT record_id FROM command_receipts WHERE command_id=?';

describe('command-receipt read-tail dedupe (r49)', () => {
  it('keeps every rendered receipt source byte-identical to the HEAD literal', () => {
    expect(commandReceiptsProjectionSql(['result_json'], ',', ' WHERE command_id=? AND operation=?')).toBe(exportResultOracle);
    expect(commandReceiptsProjectionSql(['record_id'], ',', ' WHERE command_id=?')).toBe(recordIdOracle);
    expect(commandReceiptByCommandSql('result_json')).toBe('SELECT result_json FROM command_receipts WHERE command_id=?');
    expect(receiptRecordIdSql).toBe(recordIdOracle);
    expect(exportReceiptResultSql).toBe(exportResultOracle);
  });

  it('retires the literal SELECT head and adds no writes, locks or native kinds', async () => {
    const receipt = await src('adapters/receipt-sql.ts');
    expect(receipt.match(/SELECT/g) ?? []).toHaveLength(0);
    expect(receipt.match(/commandReceiptsProjectionSql\(/g) ?? []).toHaveLength(2);
    expect(receipt).toContain("commandReceiptsProjectionSql(['result_json'], ',', ' WHERE command_id=? AND operation=?')");
    expect(exportReceiptResultSql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|nativeWorkflow/i);
  });

  it('anchors the remaining floor singles (no byte-identical r1-r48 helper partner)', async () => {
    const [flow, inbox, aiRequest, hospitality, worker, aiRevision] = await Promise.all([
      src('adapters/flow-planning-ports.ts'),
      src('adapters/collaboration-inbox-sources.ts'),
      src('adapters/finance-ai-request-sources.ts'),
      src('adapters/hospitality-owner-projection-sources.ts'),
      src('adapters/project-worker-startup-evidence.ts'),
      src('adapters/finance-ai-revision-sources.ts'),
    ]);
    // approvalIndex + expense/payroll subqueries now render from the native contract.
    expect(flow).toContain('const approvalIndex = fragments.approvalIndex');
    expect(flow).toContain('fill(fragments.expensePolicyExists');
    expect(flow).toContain('fill(fragments.payrollPaymentBatch');
    // Collaboration dead-letter count moved to the lane-32 native reader; the
    // switched owner adapter now carries no SQL. Finance request-AI month head
    // and the hospitality decision projection render from the native contract.
    expect(inbox).not.toContain('SELECT count(*)::int count FROM outbox_events');
    expect(inbox).toContain("from './native-lane-32/client'");
    expect(aiRequest).toContain('fill(fragments.financeAiRequestUsage');
    expect(hospitality).toContain('approval_decisions: fragments.approvalDecisions');
    // Inventory history head moved to the native read in r39; project-worker
    // audit/outbox evidence and finance source revision render from the contract.
    expect(worker).toContain('audit:fragments.projectWorkerAudit');
    expect(worker).toContain('outbox:fragments.projectWorkerOutbox');
    expect(aiRevision).toContain('fragments.financeSourceRevision');
  });

  it('pins an empty per-file SELECT-head distribution after the r55 consumer move', async () => {
    const seen: Record<string, number> = {};
    const walk = async (dir: string) => {
      for (const entry of await readdir(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) await walk(p);
        else if (entry.name.endsWith('.ts')) {
          const rel = p.slice(srcRoot.length + 1);
          const n = ((await readFile(p, 'utf8')).match(/SELECT /g) ?? []).length;
          if (n) seen[rel] = n;
        }
      }
    };
    await walk(srcRoot);
    expect(seen).toEqual({});
    expect(Object.keys(seen)).toHaveLength(0);
  });

  it('retirement:ts-statements is 0 after the r55 consumer move', async () => {
    let total = 0;
    const walk = async (dir: string) => {
      for (const entry of await readdir(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) await walk(p);
        else if (entry.name.endsWith('.ts')) total += ((await readFile(p, 'utf8')).match(/SELECT/g) ?? []).length;
      }
    };
    await walk(srcRoot);
    expect(total).toBeLessThan(30);
    expect(total).toBe(0);
  });
});
