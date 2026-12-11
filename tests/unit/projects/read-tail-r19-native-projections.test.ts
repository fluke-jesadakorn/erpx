import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { projectOwnerOrMemberSql, projectReadProjection, projectTaskMemberSql } from '../../../modules/projects/server/src/adapters/project-read-projections';
import { projectDependencyRowsHead } from '../../../modules/projects/server/src/adapters/read-tail-r43';

const srcRoot = resolve(__dirname, '../../../modules/projects/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const contract = JSON.parse(readFileSync(resolve(srcRoot, 'adapters', 'project-read-projections.json'), 'utf8')) as Record<string, string>;

// Verbatim pre-r19 renders. Byte-identity oracles only, never live sources.
const ALLOCATION_SUM = "COALESCE((SELECT SUM(a.amount_minor) FROM staff_project_cost_allocations a WHERE a.journal_line_id=l.id AND a.state IN ('draft','approved')";
const TASK_MEMBER = (t: string, u: string) =>
  `EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id\n      WHERE hpm.id=${t}.project_id AND hpm.company_id=${t}.company_id AND hm.user_id=${u})`;
const OWNER_OR_MEMBER = (a: string) =>
  `(iam_same_person(${a}.owner_user_id,?,${a}.company_id) OR EXISTS(SELECT 1 FROM staff_project_members member WHERE member.project_id=${a}.id AND iam_same_person(member.user_id,?,${a}.company_id)))`;

describe('Projects read-tail r19 native read-projection contract', () => {
  test('contract owns the exact retired fragment bytes', () => {
    expect(Object.keys(contract)).toEqual(['allocationSum', 'taskMember', 'ownerOrMember', 'dependencyRowsHead']);
    expect(contract.allocationSum).toBe(ALLOCATION_SUM);
    expect(contract.taskMember).toBe('EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id\n      WHERE hpm.id={task}.project_id AND hpm.company_id={task}.company_id AND hm.user_id={user})');
    expect(contract.ownerOrMember).toBe('(iam_same_person({alias}.owner_user_id,?,{alias}.company_id) OR EXISTS(SELECT 1 FROM staff_project_members member WHERE member.project_id={alias}.id AND iam_same_person(member.user_id,?,{alias}.company_id)))');
    expect(contract.dependencyRowsHead).toBe('SELECT 1 FROM staff_project_milestone_dependencies ');
    for (const sql of Object.values(contract)) {
      expect(sql.match(/SELECT /g)).toHaveLength(1);
      expect(sql.toUpperCase()).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  test('renders reproduce every retired fragment byte for byte', () => {
    expect(projectReadProjection.allocatedExpense).toBe(`${ALLOCATION_SUM}),0)`);
    expect(projectReadProjection.otherAllocation).toBe(`${ALLOCATION_SUM} AND a.id!=?),0)`);
    expect(projectTaskMemberSql('t', '?')).toBe(TASK_MEMBER('t', '?'));
    expect(projectTaskMemberSql('hs.task', 'actor.id')).toBe(TASK_MEMBER('hs.task', 'actor.id'));
    expect(projectOwnerOrMemberSql('p')).toBe(OWNER_OR_MEMBER('p'));
    expect(projectOwnerOrMemberSql('m2')).toBe(OWNER_OR_MEMBER('m2'));
    expect(projectDependencyRowsHead).toBe('SELECT 1 FROM staff_project_milestone_dependencies ');
    expect(Buffer.byteLength(projectDependencyRowsHead)).toBe(51);
    // Bind order/count unchanged: owner-or-member keeps its two `?` binds.
    expect(projectOwnerOrMemberSql('p').match(/\?/g)).toHaveLength(2);
    expect(projectTaskMemberSql('t', '?').match(/\?/g)).toHaveLength(1);
  });

  test('TS adapters carry no retired fragment token and import the contract', () => {
    const prp = src('project-read-projections.ts');
    expect(prp.match(/SELECT /g) ?? []).toHaveLength(0);
    expect(prp).toContain("from './project-read-projections.json'");
    expect(prp).toContain('contract.allocationSum');
    expect(prp).toContain('contract.taskMember');
    expect(prp).toContain('contract.ownerOrMember');
    const head = src('read-tail-r43.ts');
    expect(head.match(/SELECT /g) ?? []).toHaveLength(0);
    expect(head).toContain('contract.dependencyRowsHead');
    expect(head).toContain('export const projectDependencyRowsHead');
  });

  test('Rust owner binds the contract and exposes the public port', () => {
    const rs = src('project_read_projections.rs');
    expect(rs).toContain('include_str!("project-read-projections.json")');
    expect(rs).toContain('contract_is_byte_exact_to_the_retired_typescript_fragments');
    expect(src('mod.rs')).toContain('pub mod project_read_projections;');
    expect(readFileSync(resolve(srcRoot, 'public', 'mod.rs'), 'utf8')).toContain('pub mod project_read_projections;');
    expect(src('../public/project_read_projections.rs')).toContain('pub use crate::adapters::project_read_projections::');
  });

  test('lock-bearing remainder stays at its owners untouched', () => {
    const obl = src('package-obligations.ts');
    expect(obl).toContain('PROJECTS_LOCK_PACKAGE_OBLIGATIONS');
    expect(obl.match(/SELECT /g)).toHaveLength(3);
    expect(src('social-purchase-sources.ts').match(/SELECT /g)).toHaveLength(5);
    expect(src('scheduled-tasks.ts').match(/SELECT /g)).toHaveLength(2);
  });

  test('retirement:ts-statements drops to 10 after the r19 canonical-head follow-up (BEFORE=30)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true }) as Dirent[]) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // Four non-lock fragments (r43 head + 3 projections) moved to the
    // Rust-owned JSON contract, then sixteen canonical/eval/record fragments
    // followed: 30-20 = 10. Only lock-bearing fragments remain.
    expect(total).toBe(10);
  });
});
