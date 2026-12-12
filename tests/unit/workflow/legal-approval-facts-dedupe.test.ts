import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));
import { selectHeadSql } from '../../../modules/workflow/server/src/adapters/closed-projection-sources';
const approvalStepByOrdinalSql = (columns: string) => `${selectHeadSql}${columns} FROM approval_steps WHERE instance_id=? AND ordinal=?`;
import { legalApprovalFacts } from '../../../modules/workflow/server/src/adapters/legal-approval-facts';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';

const pointReadSql = (columns: string) => `SELECT ${columns} FROM approval_steps WHERE instance_id=? AND ordinal=?`;

function capture() {
  const calls: { sql: string; binds: unknown[] }[] = [];
  const stmt = (sql: string) => ({
    bind(...values: unknown[]) { calls.push({ sql, binds: values }); return this; },
    first() { return undefined; },
    all() { return { results: [] as unknown[] }; },
  });
  const db = { prepare: (sql: string) => stmt(sql) } as unknown as SqlDatabase;
  return { db, calls };
}

describe('legal approval ordinal point-read generator family (r30)', () => {
  it('emits byte-identical SQL for both projections', () => {
    expect(approvalStepByOrdinalSql('*')).toBe(pointReadSql('*'));
    expect(approvalStepByOrdinalSql('approver_user_id')).toBe(pointReadSql('approver_user_id'));
  });
  it('routeSteps prepares the instance-ordered star read with unchanged binds', () => {
    const { db, calls } = capture();
    legalApprovalFacts(db).routeSteps({ instanceId: 'inst-0' });
    expect(calls).toEqual([{ sql: 'SELECT * FROM approval_steps WHERE instance_id=? ORDER BY ordinal', binds: ['inst-0'] }]);
  });
  it('currentStep prepares the * projection with unchanged binds', () => {
    const { db, calls } = capture();
    legalApprovalFacts(db).currentStep({ instanceId: 'inst-1', currentStep: 3 });
    expect(calls).toEqual([{ sql: pointReadSql('*'), binds: ['inst-1', 3] }]);
  });
  it('nextReviewer prepares the approver_user_id projection with unchanged binds', () => {
    const { db, calls } = capture();
    legalApprovalFacts(db).nextReviewer({ instanceId: 'inst-2', nextStep: 4 });
    expect(calls).toEqual([{ sql: pointReadSql('approver_user_id'), binds: ['inst-2', 4] }]);
  });
  it('keeps one generator definition and moves the point reads onto the native contract (r52)', async () => {
    const { readFile } = await import('node:fs/promises');
    const [sources, facts, contract] = await Promise.all([
      readFile(new URL('../../../modules/workflow/server/src/adapters/approval-projection-sources.ts', import.meta.url), 'utf8'),
      readFile(new URL('../../../modules/workflow/server/src/adapters/legal-approval-facts.ts', import.meta.url), 'utf8'),
      readFile(new URL('../../../modules/workflow/server/src/adapters/native-workflow-read-sources.json', import.meta.url), 'utf8'),
    ]);
    expect(sources.match(/`SELECT \$\{columns\} FROM approval_steps WHERE instance_id=\? AND ordinal=\?`/g) ?? []).toHaveLength(0);
    expect(sources.match(/`\$\{selectHeadSql\}\$\{columns\} FROM approval_steps WHERE instance_id=\? AND ordinal=\?`/g) ?? []).toHaveLength(0);
    expect(facts).not.toContain('FROM approval_steps WHERE instance_id=? AND ordinal=?');
    expect(facts).not.toContain('approvalStepByOrdinalSql(');
    expect(facts).toContain("import contract from './native-workflow-read-sources.json'");
    expect(facts).toContain('contract.approvalStepsByInstance');
    expect(facts).toContain('contract.approvalStepByOrdinal');
    expect(facts).toContain('contract.approvalStepApproverByOrdinal');
    const keys = JSON.parse(contract) as Record<string, string>;
    expect(keys.approvalStepsByInstance).toBe('SELECT * FROM approval_steps WHERE instance_id=? ORDER BY ordinal');
    expect(keys.approvalStepByOrdinal).toBe(pointReadSql('*'));
    expect(keys.approvalStepApproverByOrdinal).toBe(pointReadSql('approver_user_id'));
  });
});
