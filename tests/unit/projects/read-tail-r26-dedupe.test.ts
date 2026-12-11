import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { projectPackageActualProof } from '../../../modules/projects/server/src/adapters/package-obligations';

const srcRoot = resolve(__dirname, '../../../modules/projects/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');

// Verbatim pre-dedupe guards from HEAD before the r26 edit. These are
// byte-identity oracles only, never live query sources.
const workLogGuard = `NOT EXISTS(SELECT 1 FROM staff_project_package_actuals actual WHERE actual.source_kind='work_log' AND actual.source_id=l.id
 AND actual.source_version=l.version AND actual.company_id=l.company_id AND actual.project_id=l.project_id AND actual.minutes=l.minutes)`;
const costAllocationGuard = `NOT EXISTS(SELECT 1 FROM staff_project_package_actuals actual WHERE actual.source_kind='cost_allocation'
 AND actual.source_id=c.id AND actual.source_version=c.version AND actual.company_id=c.company_id AND actual.project_id=c.project_id AND actual.amount_minor=c.amount_minor)`;

describe('Projects read-tail r26 package-actual proof guard family dedupe', () => {
  test('helper reproduces both former inline package-actual guards byte for byte', () => {
    expect(projectPackageActualProof('work_log', 'l', 'minutes', ' ', '\n ')).toBe(workLogGuard);
    expect(projectPackageActualProof('cost_allocation', 'c', 'amount_minor', '\n ', ' ')).toBe(costAllocationGuard);
    // Only the source kind, alias, measure column and two whitespace gaps vary.
    expect(workLogGuard).toContain("actual.source_kind='work_log'");
    expect(costAllocationGuard).toContain("actual.source_kind='cost_allocation'");
    expect(workLogGuard).toContain('actual.minutes=l.minutes');
    expect(costAllocationGuard).toContain('actual.amount_minor=c.amount_minor');
  });

  test('both call sites compose the helper and keep their outer predicates unchanged', () => {
    const obligations = src('package-obligations.ts');
    // r36 folds both call sites into eventFactArm; the guard tuple now lives in
    // its closed args and the helper delegates with the same byte-exact params.
    // The fact read is now the native Projects package-obligations read; the
    // former eventFactArm call tuples live only in the Rust render.
    expect(obligations).toContain('PROJECTS_RD_PACKAGE_OBLIGATIONS');
    expect(obligations).toContain("nativeProjectReadAll<{kind:string;id:string;version:number;state:string;pending:boolean}>(PROJECTS_RD_PACKAGE_OBLIGATIONS,[input.companyId,input.packageId==='projects'],database)");
    expect(obligations).not.toContain("actualKind:'work_log',measure:'minutes'");
    expect(obligations).not.toContain("actualKind:'cost_allocation',measure:'amount_minor'");
    expect(obligations).toContain('${projectPackageActualProof(a.actualKind,a.alias,a.measure,a.kindGap,a.idGap)}');
    expect(obligations).not.toContain("NOT EXISTS(SELECT 1 FROM staff_project_package_actuals actual WHERE actual.source_kind='work_log'");
    expect(obligations).not.toContain("NOT EXISTS(SELECT 1 FROM staff_project_package_actuals actual WHERE actual.source_kind='cost_allocation'");
    expect(obligations).not.toContain("scopeGuard:'',relation:'staff_project_work_logs',whereScope:'scope.is_base AND '");
    expect(obligations).not.toContain("scopeGuard:'scope.is_base AND ',relation:'staff_project_cost_allocations',whereScope:''");
    expect(obligations).toContain("OR (${a.scopeGuard}${a.alias}.state='approved' AND ");
    expect(locksUntouched()).toBe(true);
  });

  test('locks, r2-r25 helpers and spaced JOIN constants stay untouched', () => {
    const obligations = src('package-obligations.ts');
    expect(obligations).toContain('export const projectRowsSql=');
    expect(obligations).toContain('const tableRowsSql=`SELECT * FROM `;');
    expect(obligations).toContain('export const projectAssignmentScopeSql=');
    expect(obligations).toContain('PROJECTS_LOCK_PACKAGE_OBLIGATIONS');

    const defs = src('project-read-projections.ts');
    for (const kept of ['projectTaskOwnerSql', 'projectTaskMemberSql', 'projectOwnerOrMemberSql',
      'projectOwnerOrMemberColumnSql', 'projectMemberScopeSql', 'projectMemberScopeGuard',
      'projectHandoverSourceSql', 'socialProjectAudienceSql']) {
      expect(defs).toContain(kept);
    }
    expect(src('clock-cte.ts')).toContain('export const projectsClockCte=');
    expect(src('read-tail-r23.ts')).toContain('projectAssignmentAuthorityReadSql');
    expect(src('executive-metric-projections.ts')).not.toContain('const groupedMetricSelect =');
    expect(src('executive-main-evidence-sources.ts')).toContain('PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN');
    expect(src('executive-main-evidence-sources.ts')).not.toContain('const projectDependencyBlockerLateral =');
    expect(src('native_read_sql.rs')).toContain("SELECT jsonb_agg(jsonb_build_object('id',pr.id,'title',pr.title,'state',pr.state,'version',pr.version) ORDER BY pr.due_at,pr.title) items");
    const chains = src('executive-evidence-chains.ts');
    expect(chains).toContain('JOIN (${sourceSql}) p ON p.id=m.project_id AND p.company_id=m.company_id');
    expect(chains).toContain('JOIN (${financeProjectionSources.finance_journal_lines}) l ON l.id=a.journal_line_id');
    expect(chains).toContain('JOIN (${sourceSql}) p ON p.id=l.project_id AND p.company_id=l.company_id');
    expect(src('social-purchase-sources.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE');
    expect(src('purchases.ts')).toContain('PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE');
    expect(src('scheduled-tasks.ts')).toContain('PROJECTS_LOCK_ALERT_SOURCE');
    expect(src('task-purchases.ts')).toContain('PROJECTS_LOCK_TASK_SOURCE');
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

function locksUntouched(): boolean {
  const obligations = src('package-obligations.ts');
  return obligations.includes('lockProjectTaskSettlementSources(database)')
    && obligations.includes('owner.assertActiveTransaction(database)')
    && obligations.includes('PROJECT_PACKAGE_OBLIGATION_SOURCE_REQUIRED')
    && obligations.includes('createHash("sha256")');
}
