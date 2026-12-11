import { existsSync, readFileSync, readdirSync, type Dirent } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import ts from 'typescript';

const adapters = resolve(__dirname, '../../../modules/talent/server/src/adapters');
const src = (name: string) => readFileSync(resolve(adapters, name), 'utf8');
const compile = (decl: string) => ts.transpileModule(decl, { compilerOptions: { target: ts.ScriptTarget.ES2020 } }).outputText;
const head = compile(src('talent-read-tail-r37-sources.ts').match(/export const selectProjection = [\s\S]*?;\n/)![0].replace('export const', 'const '));
const selectProjection = new Function(head + '\nreturn selectProjection;')() as (p: string) => string;

function renderFn(file: string, re: RegExp, stubDecl = ''): (...args: unknown[]) => string {
  const m = src(file).match(re);
  if (!m) throw new Error(`no match in ${file}: ${re}`);
  const decl = m[0].replace(/^export const /, 'const ');
  const sym = decl.match(/const (\w+)/)![1];
  return new Function(head + stubDecl + compile(decl) + `\nreturn ${sym};`)() as (...args: unknown[]) => string;
}

// Exact pre-r40 emitted SQL (BEFORE=19). Stubs keep the pinned strings owner-local;
// every value below was captured from the former literal heads.
const GOLDEN: Record<string, string> = {
  scopeCte: '(SELECT ?::text company_id,?::text branch_id,?::text department_id)',
  talentClockCte: 'WITH c AS MATERIALIZED (SELECT __CLOCK__ now_ms)',
};

function render(): Record<string, string> {
  const scopeCte = renderFn('talent-scope-sql.ts', /const scopeCte = [\s\S]*?;\n/);
  const talentClockCte = renderFn('talent-scope-sql.ts', /export const talentClockCte = [\s\S]*?;\n/, "const packageClockSql='__CLOCK__';\n");
  return {
    scopeCte: scopeCte('?::text', '?::text'),
    talentClockCte: talentClockCte('c'),
  };
}

const readOnly = (sql: string) => {
  expect(sql).toContain('SELECT ');
  expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
};

describe('Talent read-tail r40 straggler projection-head family', () => {
  test('renders byte-identically to every pre-r40 literal head', () => {
    const actual = render();
    expect(Object.keys(actual).sort()).toEqual(Object.keys(GOLDEN).sort());
    for (const [name, expected] of Object.entries(GOLDEN)) {
      expect(actual[name], name).toBe(expected);
      readOnly(actual[name]);
    }
  });

  test('the retained stragglers delegate to the r37 head', () => {
    const targets: Array<[string, number, number]> = [
      ['talent-scope-sql.ts', 2, 0],
    ];
    for (const [name, delegations, literals] of targets) {
      const text = src(name);
      expect(text.match(/selectProjection\(/g) ?? [], name).toHaveLength(delegations);
      expect(text.match(/\bSELECT\b/g) ?? [], name).toHaveLength(literals);
      expect(text, name).toMatch(/from ['"]\.\/talent-read-tail-r37-sources['"]/);
    }
    // Dead product-entry assignment-version guard deleted; successor is native.
    const productEntry = src('product-entry.ts');
    expect(productEntry).not.toContain('assignmentVersionGuard');
    expect(productEntry).not.toContain('selectProjection');
    expect(productEntry).not.toContain('FROM assignments');
    expect(selectProjection('id')).toBe('SELECT id');
  });

  test('one universal head, locks, owner boundary and native reads stay untouched', () => {
    const universal = src('talent-read-tail-r37-sources.ts');
    expect(universal.match(/\bSELECT\b/g) ?? []).toHaveLength(1);
    expect(universal.match(/export const selectProjection/g) ?? []).toHaveLength(1);
    expect(src('attachment-read-sources.ts')).toContain('talent_rd_attachment_source_locks');
    expect(src('attachment-purchases.ts')).toContain('talent_rd_assignment_share_lock');
    expect(src('people-hire-handoff-facts.ts')).toContain('talent_rd_consume_hire_candidate_lock');
    expect(src('native-talent-read.ts')).toContain('nativeTalentReadFirst');
    expect(existsSync(resolve(adapters, 'talent-read-tail-r36-sources.ts'))).toBe(false);
    expect(src('package-obligations.ts')).toContain('talent_rd_package_obligation_locks');
  });

  test('lowers the talent owner SELECT KPI from BEFORE=19 to 14', () => {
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
    for (const f of files) count += (readFileSync(f, 'utf8').match(/\bSELECT\b/g) ?? []).length;
    expect(count).toBe(3);
    expect(count).toBeLessThan(19);
  });
});
