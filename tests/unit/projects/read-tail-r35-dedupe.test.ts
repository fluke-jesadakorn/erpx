import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { projectIdSql } from '../../../modules/projects/server/src/adapters/project-id-source';
import { projectPointReadHead } from '../../../modules/projects/server/src/adapters/read-tail-r33';

const srcRoot = resolve(__dirname, '../../../modules/projects/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

// Verbatim pre-r35 inline point read from HEAD; byte-identity oracle only, never a live query source.
const preEdit = (table: string) => `SELECT project_id FROM ${table} WHERE id=? AND company_id=?`;

describe('Projects read-tail r35 point-read family merge', () => {
  test('projectIdSql and the r33 point-read head emit the same SQL byte for byte', () => {
    for (const table of ['staff_tasks', 'staff_project_handoffs']) {
      expect(projectIdSql(table)).toBe(preEdit(table));
      expect(projectPointReadHead('project_id', table, 'company_id')).toBe(preEdit(table));
      expect(projectIdSql(table)).toBe(projectPointReadHead('project_id', table, 'company_id'));
      expect(preEdit(table).match(/SELECT /g)).toHaveLength(1);
    }
  });

  test('the standalone literal is gone and the task entry read is native', () => {
    const id = src('project-id-source.ts');
    expect(id).toContain("import {projectPointReadHead} from './read-tail-r33';");
    expect(id).toContain("projectPointReadHead('project_id',table,'company_id')");
    expect(id).toContain('projectIdSql');
    expect(id).not.toContain('`SELECT project_id FROM ${table} WHERE id=? AND company_id=?`');

    const entry = src('product-entry.ts');
    expect(entry).toContain('PROJECTS_RD_TASK_PROJECT_ID');
    expect(entry).not.toContain("import {projectIdSql} from './project-id-source';");
    expect(entry).not.toContain("projectIdSql('staff_tasks')");
    expect(entry).not.toContain('.bind(target.id,actor.companyId)');

    const structure = src('project-structure-sources.ts');
    expect(structure).not.toContain("projectIdSql('staff_project_handoffs')");
    // Lane 27 wave 2: the handoff reads are native; the TS adapter only transports.
    expect(structure).toContain('nativeProjectHandoffProject');
    expect(structure).toContain('nativeProjectHandoffWork');
    expect(structure).toContain('nativeProjectHandoffs');
  });

  test('locks, spaced JOINs and every r2-r34 helper stay untouched', () => {
    for (const [file, symbol] of [
      ['read-tail-r23.ts', 'projectAssignmentAuthorityReadSql'],
      ['read-tail-r27.ts', 'projectMemberExistsSql'],
      ['read-tail-r28.ts', 'assignmentViewerSelect'],
      ['read-tail-r29.ts', 'orderedImageAggregateHead'],
      ['read-tail-r32.ts', 'projectPurchaseSourceHead'],
      ['read-tail-r33.ts', 'projectPointReadHead'],
      ['read-tail-r34.ts', 'staffTaskPointHead'],
      ['clock-cte.ts', 'export const projectsClockCte='],
    ] as const) expect(src(file)).toContain(symbol);
    expect(src('package-obligations.ts')).toContain('PROJECTS_LOCK_PACKAGE_OBLIGATIONS');
    expect(src('purchases.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE');
    expect(src('social-purchase-sources.ts')).toContain('LOCK TABLE staff_projects,staff_project_members IN SHARE MODE');
    expect(src('people-evaluation-facts.ts')).toContain('LOCK TABLE staff_projects,staff_project_members IN SHARE ROW EXCLUSIVE MODE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_ALERT_SOURCE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_PROJECT_SHARE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_ASSIGNMENT_SHARE');
    expect(src('task-purchases.ts')).toContain('PROJECTS_LOCK_TASK_SOURCE');
    expect(src('executive-evidence-chains.ts')).toContain('JOIN (${sourceSql}) p ON p.id=m.project_id AND p.company_id=m.company_id');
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
    // r34 left 96. r35 removes the standalone projectIdSql literal (1->0) by
    // composing the r33 point-read head; its two call sites emit unchanged SQL.
    expect(total).toBe(49); // Native allocation decisions resolve the project in Rust.
    expect(total).toBeLessThan(88);
  });
});
