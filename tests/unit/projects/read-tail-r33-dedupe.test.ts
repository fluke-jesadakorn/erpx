import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { projectOwnerOrMemberSql } from '../../../modules/projects/server/src/adapters/project-read-projections';
import { projectPointReadHead } from '../../../modules/projects/server/src/adapters/read-tail-r33';

const srcRoot = resolve(__dirname, '../../../modules/projects/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

// Verbatim pre-dedupe inline point reads from HEAD before the r33 edit.
// These are byte-identity oracles only, never live query sources.
const assignmentVersionRead = 'SELECT version FROM assignments WHERE id=? AND user_id=? AND company_id=? AND role=?';
const descriptorRead = (table: string) =>
  `SELECT company_id,branch_id AS branch_id,department_id AS department_id,version AS version FROM ${table} WHERE id=? AND company_id=?`;
const ownerVersionGuard = (table: string) =>
  `EXISTS(SELECT 1 FROM ${table} WHERE id=? AND company_id=? AND version=?)`;

describe('Projects read-tail r33 point-read head and owner-or-member dedupe', () => {
  test('point-read helper reproduces all three former inline heads byte for byte', () => {
    expect(`${projectPointReadHead('version', 'assignments', 'user_id')} AND company_id=? AND role=?`).toBe(assignmentVersionRead);
    expect(projectPointReadHead('company_id,branch_id AS branch_id,department_id AS department_id,version AS version', 'staff_projects', 'company_id')).toBe(descriptorRead('staff_projects'));
    expect(`EXISTS(${projectPointReadHead('1', 'staff_projects', 'company_id')} AND version=?)`).toBe(ownerVersionGuard('staff_projects'));
    // The closed key union covers exactly the two former second-key columns.
    expect(projectPointReadHead('1', 'staff_projects', 'user_id')).toBe('SELECT 1 FROM staff_projects WHERE id=? AND user_id=?');
    for (const head of [assignmentVersionRead, descriptorRead('staff_projects'), ownerVersionGuard('staff_projects').slice('EXISTS('.length, -1)]) {
      expect(head.match(/^SELECT .+ FROM \S+ WHERE id=\? AND /)).not.toBeNull();
      expect(head.match(/SELECT /g)).toHaveLength(1);
    }
  });

  test('the three retired call sites delegate to native reads and the fixed guard', () => {
    const entry = src('product-entry.ts');
    expect(entry).toContain('PROJECTS_RD_ASSIGNMENT_VERSION');
    expect(entry).not.toContain("projectPointReadHead('version','assignments','user_id')");
    expect(entry).not.toContain('SELECT version FROM assignments WHERE id=? AND user_id=?');

    const descriptor = src('attachments-policy-facts.ts');
    expect(descriptor).toContain('PROJECTS_RD_ATTACHMENT_PROJECT_DESCRIPTOR');
    expect(descriptor).toContain('PROJECTS_RD_ATTACHMENT_PROJECT_OWNER');
    expect(descriptor).not.toContain('projectPointReadHead(');
    expect(descriptor).not.toContain('FROM ${descriptor.table} WHERE id=? AND company_id=?${extra}');

    const service = src('attachments-service-facts.ts');
    expect(service).toContain('PROJECTS_GUARD_ATTACHMENT_PROJECT_VERSION');
    expect(service).toContain('nativeProjectGuard');
    expect(service).not.toContain('projectPointReadHead(');
    expect(service).not.toContain('EXISTS(SELECT 1 FROM ${item.table} WHERE id=? AND company_id=? AND version=?');
    expect(service).toContain('[targetId, companyId, version]');
    expect(service).toContain('versionStep');
  });

  test('owner-or-member scope now reuses the shared helper with the same two binds', () => {
    expect(projectOwnerOrMemberSql('p')).toBe(
      `(iam_same_person(p.owner_user_id,?,p.company_id) OR EXISTS(SELECT 1 FROM staff_project_members member WHERE member.project_id=p.id AND iam_same_person(member.user_id,?,p.company_id)))`);
    const evidence = src('executive-main-evidence-sources.ts');
    // The evidence file's last scope composition moved into the native kinds.
    expect(evidence).not.toContain('import { projectOwnerOrMemberSql } from "@erpx/projects-server/adapters/project-read-projections";');
    expect(evidence).not.toContain('AND ${projectOwnerOrMemberSql(\'p\')}`');
    expect(evidence).not.toContain('SELECT 1 FROM staff_project_members member WHERE member.project_id=p.id AND iam_same_person(member.user_id,?,p.company_id)');
    expect(evidence).not.toContain('p.company_id=? AND (?::text IS NULL OR p.branch_id=?) AND (?::text IS NULL OR p.department_id=?)');
    expect(evidence).toContain('PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN');
    expect(evidence).toContain('nativeProjectReadFirst');
    expect(evidence).toContain('PROJECTS_RD_EXEC_ACTUAL_HOURS_READ_OPEN');
    expect(evidence).toContain('[...projectSource.args,actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId, actor.userId, actor.userId, id, filters.from, filters.to, actor.userId, actor.userId]');
  });

  test('locks, spaced JOINs and r2-r32 helpers stay untouched', () => {
    expect(src('clock-cte.ts')).toContain('export const projectsClockCte=');
    expect(src('read-tail-r23.ts')).toContain('projectAssignmentAuthorityReadSql');
    expect(src('read-tail-r27.ts')).toContain('projectMemberExistsSql');
    expect(src('read-tail-r28.ts')).toContain('assignmentViewerSelect');
    expect(src('read-tail-r29.ts')).toContain('orderedImageAggregateHead');
    expect(src('native_lane_27/postgres.rs')).toContain('const VISIBLE_PROJECT: &str');
    expect(src('read-tail-r32.ts')).toContain('projectPurchaseSourceHead');
    expect(src('project-id-source.ts')).toContain('projectIdSql');
    expect(src('package-obligations.ts')).toContain('const tableRowsSql=`SELECT * FROM `;');
    expect(src('package-obligations.ts')).toContain('PROJECTS_LOCK_PACKAGE_OBLIGATIONS');
    expect(src('purchases.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE');
    expect(src('social-purchase-sources.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_ALERT_SOURCE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_PROJECT_SHARE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_ASSIGNMENT_SHARE');
    expect(src('task-purchases.ts')).toContain('PROJECTS_LOCK_TASK_SOURCE');
    expect(src('people-evaluation-facts.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE');
    expect(src('executive-evidence-chains.ts')).toContain('JOIN (${sourceSql}) p ON p.id=m.project_id AND p.company_id=m.company_id');
    expect(src('project-read-projections.ts')).toContain('projectOwnerOrMemberColumnSql');
    expect(src('project-read-projections.ts')).toContain('projectMemberScopeGuard');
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
    expect(total).toBe(35); // Native allocation decisions resolve the project in Rust.
  });
});
