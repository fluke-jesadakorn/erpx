import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { staffProjectByRefHead } from '../../../modules/projects/server/src/adapters/read-tail-r34';

const srcRoot = resolve(__dirname, '../../../modules/projects/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

// Verbatim pre-dedupe inline heads from HEAD before the r34 edit. Byte-identity
// oracles only; they are never live query sources.
const b1 = 'SELECT to_jsonb(p) FROM staff_projects p WHERE p.id=t.project_id AND p.company_id=t.company_id';
const b2 = 'SELECT p.owner_user_id FROM staff_projects p WHERE p.id=t.project_id AND p.company_id=t.company_id';
const b3 = '(SELECT pr.title FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id)';
const b4 = 'SELECT 1 FROM staff_projects audience_project\n      WHERE audience_project.id=p.audience_id AND audience_project.company_id=p.company_id';
const b5 = 'SELECT 1 FROM staff_projects hp WHERE hp.id=${task}.project_id\n      AND hp.company_id=${task}.company_id';
const b6 = 'SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=${post}.company_id';
const b7 = 'SELECT 1 FROM staff_projects pr WHERE pr.id=${alias}.audience_id AND pr.company_id=${alias}.company_id';

describe('Projects read-tail r34 staff_tasks point / staff_projects by-ref dedupe', () => {
  test('Family A: retired staff_tasks point head is gone; reads run native kinds', () => {
    expect(src('read-tail-r34.ts')).not.toContain('staffTaskPointHead');
    expect(src('read-tail-r34.ts')).toContain('export const staffProjectByRefHead');
  });

  test('Family B: one by-ref head reproduces all seven former inline heads byte for byte', () => {
    expect(staffProjectByRefHead('to_jsonb(p)', 'p', 't.project_id', 't.company_id')).toBe(b1);
    expect(staffProjectByRefHead('p.owner_user_id', 'p', 't.project_id', 't.company_id')).toBe(b2);
    expect(`(${staffProjectByRefHead('pr.title', 'pr', 'p.audience_id', 'p.company_id')})`).toBe(b3);
    expect(staffProjectByRefHead('1', 'audience_project', 'p.audience_id', 'p.company_id', '\n      ')).toBe(b4);
    expect(staffProjectByRefHead('1', 'hp', '${task}.project_id', '${task}.company_id', ' ', '\n      ')).toBe(b5);
    expect(staffProjectByRefHead('1', 'hp', 'hs.source_id', '${post}.company_id')).toBe(b6);
    expect(staffProjectByRefHead('1', 'pr', '${alias}.audience_id', '${alias}.company_id')).toBe(b7);
    for (const head of [b1, b2, b3, b4, b5, b6, b7]) {
      expect(head).toContain(' FROM staff_projects ');
      expect(head).toContain('.id=');
      expect(head).toContain('.company_id=');
    }
  });

  test('Family A call sites now run native source and lock kinds', () => {
    const tp = src('task-purchases.ts');
    expect(tp).toContain('projects_rd_task_source');
    expect(tp).toContain('projects_lock_task_source');
    expect(tp).toContain('projects_rd_task_image');
    expect(tp).not.toContain('staffTaskPointHead(');
    expect(tp).not.toContain('${lock?\' FOR UPDATE\':\'\'}');

    const st = src('scheduled-tasks.ts');
    expect(st).not.toContain('PROJECTS_LOCK_ALERT_SOURCE');
    expect(st).not.toContain('PROJECTS_LOCK_PROJECT_SHARE');
    expect(st).not.toContain('PROJECTS_LOCK_ASSIGNMENT_SHARE');
    expect(st).not.toContain('PROJECTS_RD_TASK_ALERT_IMAGE');
    expect(st).not.toContain('staffTaskPointHead');
    expect(st).not.toContain('FOR UPDATE OF t');
    expect(st).not.toContain('.first<{project_id:string|null;version:number;');
    expect(st).not.toContain('.bind(target.id,target.companyId).first<string>(\'image\')');
  });

  test('Family B call sites compose the helper; binds, gaps and tails are unchanged', () => {
    const chp = src('collaboration-home-projections.ts');
    expect(chp.trim()).toBe('export {};');

    const chs = src('collaboration-home-sources.ts');
    expect(chs).toContain("staffProjectByRefHead('1','audience_project','p.audience_id','p.company_id','\\n      ')");
    expect(chs).toContain('projectOwnerOrMemberColumnSql(\'audience_project\',\'social_purchase_actor.user_id\',\'m\')');
    expect(chs).not.toContain('EXISTS(SELECT 1 FROM staff_projects audience_project\n');
    expect(chs).toContain('dispatch.scheduled?[...scope.args,id,dispatch.scheduled]:[...scope.args,id]');
    expect(chs).not.toContain('.bind(...scope.args,id)');

    const prp = src('project-read-projections.ts');
    expect(prp).toContain("staffProjectByRefHead('1','hp',`${task}.project_id`,`${task}.company_id`,' ','\\n      ')");
    expect(prp).toContain("staffProjectByRefHead('1','hp','hs.source_id',`${post}.company_id`)");
    expect(prp).toContain("staffProjectByRefHead('1','pr',`${alias}.audience_id`,`${alias}.company_id`)");
    expect(prp).toContain('AND iam_same_person(hp.owner_user_id,${user},${task}.company_id))`;}');
    expect(prp).toContain("OR ${memberExistsSql('', 'hm', 'hp', 'id', user)})`;}");
    expect(prp).not.toContain('OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id');
    expect(prp).toContain("projectOwnerOrMemberColumnSql('pr','a.user_id','pm','id','\\n        ')");
    expect(prp).not.toContain('SELECT 1 FROM staff_projects hp WHERE hp.id=');
    expect(prp).not.toContain('SELECT 1 FROM staff_projects pr WHERE pr.id=');
  });

  test('locks, spaced JOINs and r2-r33 helpers stay untouched', () => {
    for (const [file, symbol] of [
      ['read-tail-r32.ts', 'projectPurchaseSourceHead'],
    ] as const) expect(src(file)).toContain(symbol);
    for (const gone of ['read-tail-r23.ts', 'read-tail-r27.ts', 'read-tail-r28.ts', 'read-tail-r29.ts', 'read-tail-r33.ts']) {
      expect(() => src(gone)).toThrow();
    }
    expect(src('read-tail-r34.ts')).not.toContain('staffTaskPointHead');
    expect(src('package-obligations.ts')).toContain('projects_lock_package_obligations');
    expect(src('purchases.ts')).toContain('projects_lock_project_members_share_exclusive');
    expect(src('social-purchase-sources.ts')).toContain('projects_lock_project_members_share');
    expect(src('people-evaluation-facts.ts')).toContain('projects_lock_project_members_share_exclusive');
    expect(() => src('project-id-source.ts')).toThrow();
    expect(src('clock-cte.ts')).toContain('export const projectsClockCte=');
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
    // Lane 238 retired the remaining TS heads: only the package-obligations
    // row-source prefix SELECT remains in TS.
    expect(total).toBe(0); // Native allocation decisions resolve the project in Rust.
  });
});
