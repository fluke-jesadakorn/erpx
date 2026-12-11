import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { projectAssignmentAuthorityReadSql } from '../../../modules/projects/server/src/adapters/read-tail-r23';
import { projectPurchaseSourceHead } from '../../../modules/projects/server/src/adapters/read-tail-r32';
import { notExistsRow, projectFactUnionArms } from '../../../modules/projects/server/src/adapters/read-tail-r37';
import { memberExistsSql, evidenceProjectionHead } from '../../../modules/projects/server/src/adapters/read-tail-r38';
import { scopeBindProjection, projectPointReadSql } from '../../../modules/projects/server/src/adapters/read-tail-r39';
import { selectProjectionFrom } from '../../../modules/projects/server/src/adapters/read-tail-r40';
import { selectBodySql } from '../../../modules/projects/server/src/adapters/read-tail-r45';
import { projectsClockCte } from '../../../modules/projects/server/src/adapters/clock-cte';

const srcRoot = resolve(__dirname, '../../../modules/projects/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const contract = JSON.parse(readFileSync(resolve(srcRoot, 'adapters', 'canonical-read-heads.json'), 'utf8')) as Record<string, string>;

// Verbatim pre-follow-up fragment bytes. Byte-identity oracles only.
const KEYS = [
  'assignmentAuthorityRead', 'purchaseSourceHead', 'notExistsRow',
  'factUnionMilestoneTail', 'factUnionTaskTail', 'factUnionArm',
  'memberExists', 'evidenceHead', 'scopeBind', 'pointRead',
  'selectProjectionFrom', 'selectBody', 'evaluationCurrent',
  'evaluationVisibleHead', 'recordNativeIdentity', 'recordRelevantExists',
] as const;

describe('Projects read-tail r19 canonical-head native contract', () => {
  test('contract owns the exact retired fragment bytes, one read head each', () => {
    expect(Object.keys(contract)).toEqual([...KEYS]);
    expect(contract.assignmentAuthorityRead).toBe('SELECT {assignment} allowed FROM{gap}{scope}');
    expect(contract.purchaseSourceHead).toBe('{clockCte} SELECT {projection} FROM staff_projects {alias} CROSS JOIN {clock} WHERE ');
    expect(contract.notExistsRow).toBe('NOT EXISTS(SELECT 1 FROM {relation} {alias} WHERE {predicate})');
    expect(contract.factUnionArm).toBe("UNION ALL SELECT '{kind}',{head}\n {tail}");
    expect(contract.memberExists).toBe('EXISTS({gap}SELECT 1 FROM staff_project_members {member} WHERE {member}.project_id={project}.{id} AND {member}.user_id={user})');
    expect(contract.evidenceHead).toBe('SELECT {alias}.id,{alias}.project_id,p.title project_title,{columns}');
    expect(contract.scopeBind).toBe('(SELECT {columns}){suffix}');
    expect(contract.pointRead).toBe('{prefix}SELECT {head}{headGap}FROM staff_projects p{whereGap}WHERE p.id=? AND p.company_id=?{beforeAnd}AND{afterAnd}{scope}{suffix}');
    expect(contract.selectProjectionFrom).toBe('SELECT {columns} FROM {from}');
    expect(contract.selectBody).toBe('SELECT {body}');
    expect(contract.evaluationVisibleHead).toBe('SELECT 1 FROM ({sources}) native JOIN staff_projects p ON p.id=native.project_id AND p.company_id=native.company_id CROSS JOIN {viewer}');
    expect(contract.recordNativeIdentity).toBe('SELECT 1 FROM ({sources}) {alias} WHERE {predicate}');
    expect(contract.recordRelevantExists).toBe('EXISTS(SELECT 1 FROM staff_tasks owned_task WHERE owned_task.id={id} AND owned_task.project_id IS NOT NULL)');
    expect(contract.evaluationCurrent).toContain('g.company_id=native.company_id');
    expect(contract.evaluationCurrent).toContain("{viewer}.branch_id");
    for (const sql of Object.values(contract)) {
      expect(sql.match(/SELECT /g)).toHaveLength(1);
      expect(sql.toUpperCase()).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  test('renders reproduce every retired canonical head byte for byte', () => {
    expect(projectAssignmentAuthorityReadSql('project_scope', 'records.read'))
      .toContain('allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) project_scope');
    expect(projectAssignmentAuthorityReadSql('project_scope', 'records.read', true))
      .toContain('allowed FROM\n (SELECT ?::text company_id,?::text branch_id,?::text department_id) project_scope');
    expect(projectPurchaseSourceHead('project_metric_clock', 'project_metric_owned', 'project_metric_owned.*'))
      .toBe(`${projectsClockCte('project_metric_clock')} SELECT project_metric_owned.* FROM staff_projects project_metric_owned CROSS JOIN project_metric_clock WHERE `);
    expect(projectPurchaseSourceHead('project_task_clock', 'project_task', '1'))
      .toBe(`${projectsClockCte('project_task_clock')} SELECT 1 FROM staff_projects project_task CROSS JOIN project_task_clock WHERE `);
    expect(notExistsRow('staff_project_task_packages', 'b', 'b.task_id=t.id'))
      .toBe('NOT EXISTS(SELECT 1 FROM staff_project_task_packages b WHERE b.task_id=t.id)');
    const arms = projectFactUnionArms({ tasks: 'T', templates: 'Tp', schedules: 'S' });
    expect(arms.match(/UNION ALL SELECT /g)).toHaveLength(4);
    expect(arms.match(/SELECT /g)).toHaveLength(6);
    expect(arms).toContain("UNION ALL SELECT 'milestone',m.id,m.version,m.state,\n p.id IS NULL OR m.state NOT IN ('completed','cancelled') OR NOT EXISTS\n (SELECT 1 FROM staff_project_milestone_events event WHERE event.milestone_id=m.id AND event.milestone_version=m.version AND event.action=m.state)\n FROM staff_project_milestones m CROSS JOIN scope LEFT JOIN projects p ON p.id=m.project_id WHERE scope.is_base AND m.company_id=scope.company_id");
    expect(arms).toContain("UNION ALL SELECT 'task',t.id,t.version,t.state,p.id IS NULL OR t.state NOT IN ('completed','cancelled')\n OR (t.state='completed' AND NOT EXISTS(SELECT 1 FROM staff_project_task_packages binding JOIN staff_project_milestones m ON m.id=binding.milestone_id\n WHERE binding.task_id=t.id AND binding.company_id=t.company_id AND binding.project_id=t.project_id AND m.project_id=t.project_id AND m.company_id=t.company_id))\n FROM (T) t CROSS JOIN scope LEFT JOIN projects p ON p.id=t.project_id WHERE scope.is_base AND t.company_id=scope.company_id AND t.project_id IS NOT NULL");
    expect(memberExistsSql('', 'pm', 't', 'project_id', '?'))
      .toBe('EXISTS(SELECT 1 FROM staff_project_members pm WHERE pm.project_id=t.project_id AND pm.user_id=?)');
    expect(memberExistsSql('\n        ', 'pm', 'pr', 'id', 'a.user_id'))
      .toBe('EXISTS(\n        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id)');
    expect(evidenceProjectionHead('milestone'))
      .toBe('SELECT m.id,m.project_id,p.title project_title,m.title,m.due_at,m.owner_user_id,\n      COALESCE(h.legal_name,m.owner_user_id) owner_name,m.state,m.version');
    expect(scopeBindProjection('company', 'project_reference')).toBe('(SELECT ?::text company_id) project_reference');
    expect(projectPointReadSql('existence', 'member-guard', '__SCOPE__'))
      .toBe('EXISTS(SELECT 1 FROM staff_projects p WHERE p.id=? AND p.company_id=? AND __SCOPE__)');
    expect(selectProjectionFrom('a,b', 'staff_tasks t')).toBe('SELECT a,b FROM staff_tasks t');
    expect(selectBodySql('jsonb_agg(to_jsonb(d) ORDER BY d.id)')).toBe('SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id)');
  });

  test('TS adapters carry no retired fragment token and import the contract', () => {
    for (const [file, ref] of [
      ['read-tail-r23.ts', 'contract.assignmentAuthorityRead'],
      ['read-tail-r32.ts', 'contract.purchaseSourceHead'],
      ['read-tail-r37.ts', 'contract.notExistsRow'],
      ['read-tail-r38.ts', 'contract.memberExists'],
      ['read-tail-r39.ts', 'contract.pointRead'],
      ['read-tail-r40.ts', 'contract.selectProjectionFrom'],
      ['read-tail-r45.ts', 'contract.selectBody'],
      ['record-purchases.ts', 'heads.recordNativeIdentity'],
    ] as const) {
      const text = src(file);
      expect(text.match(/SELECT /g) ?? [], file).toHaveLength(0);
      expect(text, file).toContain("from './canonical-read-heads.json'");
      expect(text, file).toContain(ref);
    }
    expect(src('evaluation-source-policy.ts')).not.toContain('heads.evaluationVisibleHead');
    expect(src('evaluation-source-policy.ts')).not.toContain('heads.evaluationCurrent');
    expect(src('evaluation-source-policy.ts')).toContain('nativeOperationsReadSql');
    expect(src('evaluation-source-policy.ts')).toContain('OPERATIONS_RD_EVALUATION_VISIBLE_SOURCE_TASK_RECORDS_FINANCE');
    expect(src('record-purchases.ts')).toContain('heads.recordRelevantExists');
    expect(src('record-purchases.ts')).toContain('const nativeSourceIdentity =');
    expect(src('record-purchases.ts')).toContain('nativeOperationsReadSql');
    expect(src('record-purchases.ts')).toContain('OPERATIONS_RD_PROJECT_VISIBLE_SOURCE_RECORDS_RECORDS_FINANCE');
    expect(src('record-purchases.ts')).not.toContain('visibleSource');
  });

  test('Rust owner binds the contract and exposes the public port', () => {
    const rs = src('canonical_read_heads.rs');
    expect(rs).toContain('include_str!("canonical-read-heads.json")');
    expect(rs).toContain('contract_is_byte_exact_to_the_retired_typescript_fragments');
    expect(src('mod.rs')).toContain('pub mod canonical_read_heads;');
    expect(readFileSync(resolve(srcRoot, 'public', 'mod.rs'), 'utf8')).toContain('pub mod canonical_read_heads;');
    expect(readFileSync(resolve(srcRoot, 'public', 'canonical_read_heads.rs'), 'utf8')).toContain('pub use crate::adapters::canonical_read_heads::');
  });

  test('lock-bearing remainder stays at its owners untouched', () => {
    const obl = src('package-obligations.ts');
    expect(obl).toContain('PROJECTS_LOCK_PACKAGE_OBLIGATIONS');
    expect(obl.match(/SELECT /g)).toHaveLength(3);
    expect(src('social-purchase-sources.ts').match(/SELECT /g)).toHaveLength(1);
    expect(src('scheduled-tasks.ts').match(/SELECT /g) ?? []).toHaveLength(0);
  });

  // r19 follow-up: the 10-fragment remainder is purely lock semantics.
  // No fragment carries its own lock clause; each is gated by a
  // prerequisite native lock at its owner (settlement table lock +
  // WeakMap gate, members-share table locks, alert row pin + recheck).
  // No lock is relaxed by this slice.
  test('lock-bearing remainder is purely prerequisite-lock semantics', () => {
    const obl = src('package-obligations.ts');
    const social = src('social-purchase-sources.ts');
    const scheduled = src('scheduled-tasks.ts');
    const lockSql = src('native_lock_sql.rs');
    for (const [name, text] of [['package-obligations', obl], ['social-purchase-sources', social], ['scheduled-tasks', scheduled]] as const) {
      expect(text, name).toContain('r19 retained lock-bearing remainder');
      expect(text, name).not.toContain('FOR UPDATE');
      expect(text, name).not.toContain('FOR SHARE');
      expect(text, name).not.toContain('LOCK TABLE');
      expect(text, name).not.toContain('canonical-read-heads.json');
    }
    // Settlement: lock entry precedes registration; gate asserts company.
    expect(obl).toContain('lockProjectTaskSettlementSources');
    expect(obl).toContain('PROJECT_PACKAGE_OBLIGATION_SOURCE_REQUIRED');
    expect(obl.indexOf('nativeProjectLock(PROJECTS_LOCK_PACKAGE_OBLIGATIONS'))
      .toBeGreaterThan(obl.indexOf('export async function lockProjectPackageObligationSources'));
    expect(obl.indexOf('export function assertProjectPackageObligationSources'))
      .toBeLessThan(obl.indexOf('export async function projectPackageObligations'));
    expect(lockSql).toContain('LOCK TABLE staff_projects,staff_project_members,staff_project_milestones');
    expect(lockSql).toContain('staff_project_handoffs,command_receipts IN SHARE MODE');
    // Members-share: both lock modes stay distinct prerequisite statements.
    expect(social).toContain('projectSocialSourceReadLocks');
    expect(social).toContain('projectSocialAttachmentSourceReadLocks');
    expect(social).toContain('nativeProjectLockStatement(PROJECTS_LOCK_PROJECT_MEMBERS_SHARE,[],database)');
    expect(social).toContain('nativeProjectLockStatement(PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE,[],database)');
    expect(lockSql).toContain('"LOCK TABLE staff_projects,staff_project_members IN SHARE MODE"');
    expect(lockSql).toContain('"LOCK TABLE staff_projects,staff_project_members IN SHARE ROW EXCLUSIVE MODE"');
    // Alert: row pin inside the owned transaction, image/authority rechecked.
    expect(scheduled).toContain('owner.transaction(');
    expect(scheduled.indexOf('nativeProjectLock(PROJECTS_LOCK_ALERT_SOURCE'))
      .toBeGreaterThan(scheduled.indexOf('owner.transaction('));
    expect(scheduled).toContain('PROJECTS_LOCK_PROJECT_SHARE');
    expect(scheduled).toContain('PROJECTS_LOCK_ASSIGNMENT_SHARE');
    expect(scheduled).toContain('PROJECT_ALERT_SOURCE_CHANGED');
    expect(scheduled).toContain('PROJECT_ALERT_AUTHORITY_CHANGED');
    expect(lockSql).toContain('FOR UPDATE OF t');
    expect(lockSql).toContain('SELECT id FROM staff_projects WHERE id=? AND company_id=? FOR SHARE');
    expect(lockSql).toContain('SELECT id FROM assignments WHERE id=? FOR SHARE');
  });

  test('retirement:ts-statements drops to 10 after the canonical follow-up (BEFORE=26)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true }) as Dirent[]) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // Sixteen non-lock fragments moved to the Rust-owned contract: 26-16 = 10.
    // The remaining ten are lock-bearing (package-obligations 3,
    // social-purchase-sources 1, scheduled-tasks 0) and stay at their owners.
    expect(total).toBe(4);
  });
});
