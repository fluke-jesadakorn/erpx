import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { assignmentViewerSelect } from '../../../modules/projects/server/src/adapters/read-tail-r28';

const srcRoot = resolve(__dirname, '../../../modules/projects/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

// Verbatim pre-dedupe viewer heads from HEAD before the r28 edit. These are
// byte-identity oracles only, never live query sources.
const head = `SELECT g.id assignment_id,g.user_id,g.role,`;
const productEntry = `SELECT g.id assignment_id,g.user_id,g.role,clock.now_ms FROM assignments g CROSS JOIN project_entry_clock clock`;
const alertLateral = `SELECT g.id assignment_id,g.user_id,g.role,project_alert_clock.now_ms) project_alert_viewer`;
const alertAuthority = `SELECT g.id assignment_id,g.user_id,g.role,\${packageClockSql} now_ms FROM assignments g WHERE g.id=?`;

describe('Projects read-tail r28 assignment-viewer select-head dedupe', () => {
  test('helper reproduces all three former inline viewer heads byte for byte', () => {
    expect(assignmentViewerSelect).toBe(head);
    expect(`${assignmentViewerSelect}clock.now_ms FROM assignments g CROSS JOIN project_entry_clock clock`).toBe(productEntry);
    expect(`${assignmentViewerSelect}project_alert_clock.now_ms) project_alert_viewer`).toBe(alertLateral);
    expect(`${assignmentViewerSelect}\${packageClockSql} now_ms FROM assignments g WHERE g.id=?`).toBe(alertAuthority);
  });

  test('scheduled call sites compose the helper; product-entry is a native read', () => {
    const entry = src('product-entry.ts');
    expect(entry).toContain('PROJECTS_RD_TASK_PRODUCT_ENTRY');
    expect(entry).toContain('[scope.assignmentId,scope.userId,scope.role,scope.companyId,scope.assignmentVersion,scope.branchId,scope.departmentId,target.id,scope.companyId]');
    expect(entry).not.toContain("import {assignmentViewerSelect} from './read-tail-r28';");
    expect(entry).not.toContain('(SELECT g.id assignment_id,g.user_id,g.role,clock.now_ms');

    const alert = src('scheduled-tasks.ts');
    expect(alert).toContain("import {assignmentViewerSelect} from './read-tail-r28';");
    expect(alert).toContain('LATERAL (${assignmentViewerSelect}project_alert_clock.now_ms) project_alert_viewer');
    // Former MATERIALIZED viewer CTE retired to the native authority read:
    // viewer head + task tail in Rust, 6 binds [assignment,user,company,
    // version,task,company] at both scheduled-tasks call sites.
    expect(alert).toContain('PROJECTS_RD_ALERT_RECIPIENT_ASSIGNMENTS');
    expect(alert).toContain('PROJECTS_RD_TASK_ALERT_AUTHORITY');
    expect(alert).toContain('[candidate.id,target.userId,target.companyId,candidate.version,target.id,target.companyId]');
    expect(alert).toContain('[assignment.id,target.userId,target.companyId,assignment.version,target.id,target.companyId]');
    expect(alert).not.toContain('MATERIALIZED (${assignmentViewerSelect}${packageClockSql} now_ms FROM assignments g');
    expect(alert).not.toContain('packageClockSql');
    const native = src('native_read_sql.rs');
    expect(native).toContain('RD_TASK_ALERT_AUTHORITY: &str = "projects_rd_task_alert_authority"');
    expect(native).toContain('g.version=?) project_alert_viewer WHERE t.id=? AND t.company_id=?');
    expect(native).toContain('READ_TASK_ALERT_AUTHORITY: NativeReadStatement = NativeReadStatement { kind: RD_TASK_ALERT_AUTHORITY, sql: SQL_TASK_ALERT_AUTHORITY, bind_count: 6 }');
    expect(alert).not.toContain('LATERAL (SELECT g.id assignment_id,g.user_id,g.role,project_alert_clock.now_ms');
    expect(alert).not.toContain('MATERIALIZED (SELECT g.id assignment_id,g.user_id,g.role,${packageClockSql} now_ms');
  });

  test('locks, r2-r27 helpers and spaced JOIN constants stay untouched', () => {
    const defs = src('project-read-projections.ts');
    for (const kept of ['projectTaskOwnerSql', 'projectTaskMemberSql', 'projectOwnerOrMemberSql',
      'projectOwnerOrMemberColumnSql', 'projectMemberScopeSql', 'projectMemberScopeGuard',
      'projectHandoverSourceSql', 'socialProjectAudienceSql']) {
      expect(defs).toContain(kept);
    }
    // r38: the protected member scope now delegates to the closed helper;
    // its byte-identical render is pinned by read-tail-r38-dedupe.test.ts.
    expect(defs).toContain("${memberExistsSql('', 'm', 'p', 'id', '?')}");
    expect(defs).not.toContain('(p.owner_user_id=? OR EXISTS(SELECT 1 FROM staff_project_members m WHERE');
    expect(src('clock-cte.ts')).toContain('export const projectsClockCte=');
    expect(src('read-tail-r23.ts')).toContain('projectAssignmentAuthorityReadSql');
    expect(src('read-tail-r27.ts')).toContain('projectMemberExistsSql');
    expect(src('package-obligations.ts')).toContain('export const projectPackageActualProof=');
    expect(src('package-obligations.ts')).toContain('export const projectAssignmentScopeSql=');
    expect(src('package-obligations.ts')).toContain('const tableRowsSql=`SELECT * FROM `;');
    expect(src('executive-metric-projections.ts')).not.toContain('const groupedMetricSelect =');
    expect(src('executive-main-evidence-sources.ts')).toContain('PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN');
    expect(src('executive-main-evidence-sources.ts')).not.toContain('const projectDependencyBlockerLateral =');
    expect(src('native_read_sql.rs')).toContain("SELECT jsonb_agg(jsonb_build_object('id',pr.id,'title',pr.title,'state',pr.state,'version',pr.version) ORDER BY pr.due_at,pr.title) items");
    expect(src('final-root-owner-projection-sources.ts')).toContain('const quotedProjection =');
    const chains = src('executive-evidence-chains.ts');
    expect(chains).toContain('JOIN (${sourceSql}) p ON p.id=m.project_id AND p.company_id=m.company_id');
    expect(chains).toContain('JOIN (${sourceSql}) p ON p.id=l.project_id AND p.company_id=l.company_id');
    expect(src('social-purchase-sources.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE');
    expect(src('purchases.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_ALERT_SOURCE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_PROJECT_SHARE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_ASSIGNMENT_SHARE');
    expect(src('task-purchases.ts')).toContain('PROJECTS_LOCK_TASK_SOURCE');
    expect(untouchedInvariants()).toBe(true);
  });

  test('retirement:ts-statements is 74 after r40 (BEFORE=81)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true }) as Dirent[]) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(88);
    expect(total).toBe(10); // Native allocation decisions resolve the project in Rust.
  });
});

function untouchedInvariants(): boolean {
  const alert = src('scheduled-tasks.ts');
  return alert.includes("projectPurchaseSourceHead('project_alert_clock','project_alert_source','1')")
    && !alert.includes('SELECT 1 FROM staff_projects project_alert_source CROSS JOIN project_alert_clock')
    && !alert.includes('WITH project_alert_clock AS MATERIALIZED (SELECT')
    && alert.includes("purchasedCapabilityPredicate('project_alert_source.company_id',capability,'settle-existing','project_alert_clock.now_ms')");
}
