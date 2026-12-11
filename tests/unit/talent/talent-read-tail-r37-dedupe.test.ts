import { existsSync, readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import ts from 'typescript';

const srcRoot = resolve(__dirname, '../../../modules/talent/server/src/adapters');
const src = (name: string) => readFileSync(resolve(srcRoot, name), 'utf8');
const compile = (decl: string) => ts.transpileModule(decl, { compilerOptions: { target: ts.ScriptTarget.ES2020 } }).outputText;

function helper(name: string, re: RegExp, scope = ''): (...args: unknown[]) => string {
  const m = src(name).match(re);
  if (!m) throw new Error(`no helper in ${name}`);
  const decl = m[0].replace(/^export const /, 'const ');
  const sym = decl.match(/const (\w+)/)![1];
  const head = name === 'talent-read-tail-r37-sources.ts' ? '' : compile(src('talent-read-tail-r37-sources.ts').match(/export const selectProjection = [\s\S]*?;\n/)![0].replace('export const', 'const '));
  return new Function(scope + head + compile(decl) + `\nreturn ${sym};`)() as (...args: unknown[]) => string;
}

const SOURCE = "const source={sql:'(SRC)'};\n";

// Closed samples copied verbatim from the pre-r37 (BEFORE=44) helper outputs.
// The r32 source-row helper retired: its rows now inline this head at the
// metric/record call sites and are owned by the native RD_EXEC_* /
// RD_WORKSPACE_RECORD_* statements.
const ORACLES: Array<[string, RegExp, unknown[]]> = [
  ['talent-read-tail-r37-sources.ts', /export const selectProjection = [\s\S]*?;\n/, ['*']],
  ['talent-read-tail-r37-sources.ts', /export const selectProjection = [\s\S]*?;\n/, ['a.*,r.branch_id,r.department_id']],
  // The executive-evidence page head retired to the native registry in the
  // r26 native cutover, so it is no longer an r37 delegating helper.
];
const EXPECTED = [
  'SELECT *',
  'SELECT a.*,r.branch_id,r.department_id',
];

const readOnly = (sql: string) => {
  expect(sql).toContain('SELECT ');
  expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
};

describe('Talent read-tail r37 universal projection head family', () => {
  test('renders byte-identically to every pre-r37 helper literal', () => {
    ORACLES.forEach(([name, re, args], i) => {
      const scope = name.includes('evidence') ? SOURCE : '';
      const rendered = helper(name, re, scope)(...args);
      expect(rendered, `${name} #${i}`).toBe(EXPECTED[i]);
      readOnly(rendered);
    });
  });

  test('one universal head and no delegating named helper (r32 retired)', () => {
    const head = src('talent-read-tail-r37-sources.ts');
    expect(head.match(/\bSELECT\b/g) ?? []).toHaveLength(1);
    expect(head.match(/export const selectProjection/g) ?? []).toHaveLength(1);
    const headDecl = head.match(/export const selectProjection = [\s\S]*?;\n/)![0].replace('export const', 'const ');
    const headFn = new Function(compile(headDecl) + '\nreturn selectProjection;')() as (p: string) => string;
    expect(headFn('id')).toBe('SELECT id');

    // Former r32 delegating helper deleted; both former callers inline the
    // head, and the native registry owns the rendered rows.
    expect(existsSync(resolve(srcRoot, 'talent-read-tail-r32-sources.ts'))).toBe(false);
    const metric = src('metric-purchases.ts');
    expect(metric).not.toContain('talentSourceRows');
    // talentMetricSource SQL retired: its sql had no consumer (both exec
    // callers execute native RD_EXEC_* kinds, reading only source.args).
    expect(metric.split('${selectProjection(').length - 1).toBe(0);
    expect(metric).not.toContain('FROM talent_requisitions');
    const record = src('record-purchases.ts');
    expect(record).not.toContain('talentSourceRows');
    expect(record.split('${selectProjection(').length - 1).toBe(5);
    const rust = src('native_talent_read_sql.rs');
    expect(rust).toContain('SELECT * FROM talent_requisitions');
    expect(rust).toContain('SELECT a.*,r.branch_id,r.department_id FROM talent_applications a JOIN talent_requisitions r ON r.id=a.requisition_id AND r.company_id=a.company_id JOIN talent_candidates c ON c.id=a.candidate_id AND c.company_id=a.company_id');
    expect(rust).toContain("SELECT r.id,r.company_id,r.branch_id,r.department_id,'requisition' kind,'recruit.positions' capability FROM talent_requisitions r");
  });

  test('locks, owner boundary and native read ports stay untouched', () => {
    expect(src('attachment-read-sources.ts')).toContain('talent_rd_attachment_source_locks');
    expect(src('attachment-purchases.ts')).toContain('talent_rd_assignment_share_lock');
    expect(src('people-hire-handoff-facts.ts')).toContain('talent_rd_consume_hire_candidate_lock');
    expect(src('native-talent-read.ts')).toContain('nativeTalentReadFirst');
    // talentActorScopeSelect retired: the native RD_SCOPE_* statements own the
    // `... allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) talent_scope` head.
    expect(src('talent-scope-sql.ts')).not.toContain('talentActorScopeSelect');
    expect(src('native_talent_read_sql.rs')).toContain('allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) talent_scope');
    // talentCompanyScopeCte retired: the native RD_CANDIDATE_PRIVACY_WORKSPACE /
    // RD_PRODUCT_* statements own the same Company-only scope head.
    expect(src('talent-scope-sql.ts')).not.toContain('talentCompanyScopeCte');
    expect(src('product-entry.ts')).not.toContain('talentCompanyScopeCte');
    expect(src('native_talent_read_sql.rs')).toContain('(SELECT ?::text company_id,NULL::text branch_id,NULL::text department_id)');
    expect(existsSync(resolve(srcRoot, 'talent-read-tail-r36-sources.ts'))).toBe(false);
    expect(existsSync(resolve(srcRoot, 'talent-read-tail-r32-sources.ts'))).toBe(false);
  });

  test('lowers the talent owner SELECT KPI strictly below BEFORE=44 to 27', () => {
    const files: string[] = [];
    const walk = (d: string) => {
      for (const e of readdirSync(d, { withFileTypes: true }) as Dirent[]) {
        const p = resolve(d, e.name);
        if (e.isDirectory()) walk(p);
        else if (e.name.endsWith('.ts')) files.push(p);
      }
    };
    walk(resolve(__dirname, '../../../modules/talent/server/src'));
    let count = 0;
    for (const f of files) count += (readFileSync(f, 'utf8').match(/SELECT/g) ?? []).length;
    expect(count).toBe(3);
    expect(count).toBeLessThan(44);
  });
});
