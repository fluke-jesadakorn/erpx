import { readFile } from 'node:fs/promises';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));
import { finalRootOwnerProjectionSources as collaborationProjectionSources } from '@erpx/collaboration-server/public/final-root-owner-projection-sources';
import { projectHandoverSourceSql } from '@erpx/projects-server/public/project-read-projections';
import { operationsTableExists, operationsOwnerVersionExists } from '../../../modules/operations/server/src/adapters/identity-policy-version-guard';
import { operationsSocialTaskOriginExists } from '../../../modules/operations/server/src/adapters/social-task-origin-exists';
import { handoverTaskAccessSql, handoverSourcesReadableSql } from '../../../modules/operations/server/src/adapters/handover-policy';

const src = (name: string) => readFile(new URL(`../../../modules/operations/server/src/adapters/${name}`, import.meta.url), 'utf8');

describe('operations read-tail r48 thin-alias retirement', () => {
  it('operationsTableExists renders both handbook_articles probes byte-identically', () => {
    // (R1-a) retired original-handbook probe.
    expect(operationsTableExists('handbook_articles original_handbook', 'original_handbook.id=workspace_records.id'))
      .toBe('EXISTS(SELECT 1 FROM handbook_articles original_handbook WHERE original_handbook.id=workspace_records.id)');
    // (R1-b) retired visible probe: the embedded handbook_editors EXISTS stays verbatim in the predicate.
    const predicate = `a.id=workspace_records.id AND a.company_id=workspace_records.company_id AND SCOPE AND ((a.archived=0 AND a.published_revision IS NOT NULL) OR ?::text='holding_owner' OR EXISTS(SELECT 1 FROM handbook_editors editor WHERE editor.company_id=a.company_id AND editor.user_id=?))`;
    const expected = `EXISTS(SELECT 1 FROM handbook_articles a WHERE ${predicate})`;
    expect(operationsTableExists('handbook_articles a', predicate)).toBe(expected);
    // Zero new definition: the alias delegates straight to the existing guard.
    expect(operationsTableExists('handbook_articles a', predicate))
      .toBe(operationsOwnerVersionExists('handbook_articles a', '', predicate));
  });

  it('the Rust work-record project-exists kind keeps the r44 caller byte-identical', async () => {
    const [native, purchases] = await Promise.all([src('native_operations_read_sql.rs'), src('record-purchases.ts')]);
    const frag = native.match(/const SQL_WORK_RECORD_PROJECT_EXISTS_RECORDS: &str = r#"([^"]*)"#;/)?.[1] ?? '';
    expect(frag).toBe('EXISTS(SELECT 1 FROM staff_tasks work_record_project WHERE work_record_project.id=workspace_records.id AND work_record_project.company_id=workspace_records.company_id AND work_record_project.project_id IS NOT NULL)');
    expect(purchases).toContain('nativeOperationsReadSql(OPERATIONS_RD_WORK_RECORD_PROJECT_EXISTS_RECORDS)');
    expect(purchases).not.toContain('operationsStaffTaskExists(');
  });

  it('renders the r48 handover probe and the full readability literal byte-identically', async () => {
    const handover = await src('handover-policy.ts');
    expect(handover).toContain('SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=${post}.company_id');
    expect(handover).not.toContain('operationsStaffTaskExists(');
    // Exact retired literal from before r48; only the widened inner probe changed.
    const expected = `(hp.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (${collaborationProjectionSources.social_post_sources}) hs WHERE hs.post_id=hp.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=hp.company_id
          AND NOT ${operationsSocialTaskOriginExists('ho','ht.id')}
          AND ${handoverTaskAccessSql('ht', 'hu')}))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(${projectHandoverSourceSql('hp', 'hu')}))
    )))`;
    expect(handoverSourcesReadableSql('hp', 'hu')).toBe(expected);
  });

  it('retires every inline copy and leaves LOCK TABLE / command_receipts untouched', async () => {
    const [purchases, obligations, handover, guard] = await Promise.all([
      src('record-purchases.ts'), src('work-package-obligations.ts'),
      src('handover-policy.ts'),
      src('identity-policy-version-guard.ts'),
    ]);
    expect(purchases.match(/operationsTableExists\(/g)).toHaveLength(4); // r49 added the embedded handbook_editors probe
    expect(purchases).not.toContain('EXISTS(SELECT 1 FROM handbook_articles');
    expect(obligations).not.toContain('MATERIALIZED(SELECT t.* FROM (${operations.tasks})t');
    expect(obligations).not.toContain('MATERIALIZED(SELECT t.* FROM (${operations.templates}) t');
    expect(obligations).not.toContain('MATERIALIZED(SELECT s.* FROM (${operations.schedules})s');
    expect(obligations).not.toContain('obligationSourceHead');
    expect(handover.match(/operationsStaffTaskExists\(/g) ?? []).toHaveLength(0);
    expect(handover).toContain('SELECT 1 FROM staff_tasks ht WHERE');
    expect(purchases).toContain('nativeOperationsReadSql(OPERATIONS_RD_WORK_RECORD_PROJECT_EXISTS_RECORDS)');
    await expect(src('operations-staff-task-exists.ts')).rejects.toThrow();
    expect(guard.match(/export const operationsOwnerVersionExists/g)).toHaveLength(1);
    expect(obligations).toContain('OPERATIONS_LOCK_COMMAND_RECEIPTS');
    expect(obligations).toContain('OPERATIONS_RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS');
  });
});
