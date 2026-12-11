import { describe, expect, test } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const srcRoot = resolve(__dirname, '../../../platform/runtime/server/src');
const adapterDir = resolve(srcRoot, 'adapters');
const src = (name: string) => readFileSync(resolve(adapterDir, name), 'utf8');
const tails = () =>
  JSON.parse(readFileSync(resolve(adapterDir, 'read-tail-sources.json'), 'utf8')) as Record<string, string>;
const selectCount = (text: string) => (text.match(/SELECT /g) ?? []).length;
const writePattern = /INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET/i;

const tsFiles = () => {
  const found: string[] = [];
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = resolve(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith('.ts')) found.push(path);
    }
  };
  walk(srcRoot);
  return found;
};

// r4 (BEFORE=54, blocked with evidence at e4cc41bc3: 58 distinct literals, no
// safe family) is closed by the later rounds: every runtime-owned read now
// composes the native-bound read-tail contract or plans a native control-plane
// kind. The only SELECT-bearing TypeScript left is two excluded families:
// the dev-only ezze demo over cross-owner tables, and the dynamic
// metric-source wrapper over caller-supplied owner SQL (pinned by r18).
describe('Runtime read-tail r4 closure: no runtime-owned TS read remains', () => {
  test('exactly two files carry SELECT, both recorded exclusions (4 + 4)', () => {
    const carriers = tsFiles()
      .map(file => [file.slice(srcRoot.length + 1), selectCount(readFileSync(file, 'utf8'))] as const)
      .filter(([, count]) => count > 0)
      .sort();
    expect(carriers).toEqual([
      ['adapters/executive/ezze-demo.ts', 4],
      ['adapters/executive/metric-sources.ts', 4],
    ]);
  });

  test('ezze-demo is dev-gated and reads only cross-owner tables, read-only', () => {
    const ezze = src('executive/ezze-demo.ts');
    expect(ezze).toContain('process.env.NODE_ENV === "development"');
    expect(ezze).toContain('export function canViewEzzeDemo');
    const tables = [...ezze.matchAll(/\b(?:FROM|JOIN)\s+([a-z_]+)/g)].map(m => m[1]).sort();
    expect([...new Set(tables)]).toEqual([
      'finance_invoice_line_versions',
      'finance_invoices',
      'finance_parties',
      'hr_engagements',
      'pos_sales',
    ]);
    for (const owned of ['holding_bindings', 'executive_', 'runtime_health', 'erpx_migrations']) {
      expect(ezze).not.toContain(owned);
    }
    expect(ezze).not.toMatch(writePattern);
    expect(ezze).not.toMatch(/FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('metric-sources wraps caller-supplied owner SQL and owns no table read', () => {
    const metric = src('executive/metric-sources.ts');
    // Field-service trio is dispatched to readFieldExecutiveMetric (native
    // report sources) in adapters/executive/metrics.ts, never to
    // readMetricSources; its projection entry was unreachable and is deleted.
    for (const dead of ['open-service-orders', 'service-billing-releases', 'field-visit-completion', 'field_service'])
      expect(metric).not.toContain(dead);
    expect(metric).toContain('export function metricSourceQuery(metric:MetricId,sql:string');
    expect(metric).toContain('FROM (${query}) sources');
    expect(metric).not.toMatch(writePattern);
    for (const owned of ['holding_bindings', 'executive_generation_jobs', 'runtime_health']) {
      expect(metric).not.toContain(owned);
    }
  });

  test('no runtime TypeScript file carries a write statement', () => {
    for (const file of tsFiles()) {
      expect(readFileSync(file, 'utf8'), file).not.toMatch(writePattern);
    }
  });

  test('the native-bound read-tail contract is intact and authors no SQL in TS', () => {
    expect(Object.keys(tails()).sort()).toEqual([
      'executiveExternalTokens',
      'executiveGenerationJobs',
      'executiveReportRevisions',
      'executiveReportShares',
      'executiveReports',
      'holdingBindings',
      'reportLock',
      'reportVersionGuard',
      'runtimeHealth',
    ]);
    const shared = src('read-tail-sql.ts');
    expect(shared).toContain('read-tail-sources.json');
    expect(shared).not.toMatch(/SELECT |INSERT |DELETE |UPDATE /);
    expect(readFileSync(resolve(adapterDir, 'read_tail.rs'), 'utf8'))
      .toContain('include_str!("read-tail-sources.json")');
  });

  // Retention audit (deletion trial at c9f2af6d9): moving both carriers out
  // of src made runtime tsc exit 1 with 33 TS2307 errors (32 public +
  // 1 domain metric-sources). Restored byte-identical (sha256 verified).
  // Retained only because: no runtime Rust successor exists, live consumers
  // sit outside this slice's claimed paths, and the package exports that
  // expose them live outside platform/runtime/server/src/**.
  test('retention audit: no Rust successor and live out-of-scope consumers block deletion', () => {
    const root = resolve(srcRoot, '../../../..');
    const walkFiles = (dir: string, exts: string[]) => {
      const found: string[] = [];
      const walk = (d: string) => {
        for (const e of readdirSync(d, { withFileTypes: true })) {
          if (e.name === 'node_modules') continue;
          const p = resolve(d, e.name);
          if (e.isDirectory()) walk(p);
          else if (exts.some(x => e.name.endsWith(x))) found.push(p);
        }
      };
      walk(dir);
      return found;
    };
    const symbols = ['canViewEzzeDemo', 'readEzzeMetrics', 'generateEzzeNarrative',
      'readEzzeExampleDocuments', 'metricSourceQuery', 'readMetricSources', 'metricSourceSelection',
      'can_view_ezze_demo', 'read_ezze_metrics', 'generate_ezze_narrative',
      'read_ezze_example_documents', 'metric_source_query', 'read_metric_sources',
      'metric_source_selection', 'EzzeDemo', 'EzzeMetrics'];
    for (const file of walkFiles(srcRoot, ['.rs'])) {
      for (const s of symbols) expect(readFileSync(file, 'utf8'), `${file} ${s}`).not.toContain(s);
    }
    const ezzeConsumers = [...walkFiles(resolve(root, 'platform/workplace/src'), ['.ts', '.tsx']),
      ...walkFiles(resolve(root, 'products/apps/ui/src'), ['.ts', '.tsx'])]
      .filter(f => readFileSync(f, 'utf8').includes('public/executive/ezze-demo'));
    expect(ezzeConsumers.length).toBe(4);
    const metricConsumers = walkFiles(resolve(root, 'modules'), ['.ts'])
      .filter(f => readFileSync(f, 'utf8').includes('public/executive/metric-sources'));
    expect(metricConsumers.length).toBe(31);
    const pkg = JSON.parse(readFileSync(
      resolve(root, 'platform/runtime/server/package.json'), 'utf8')) as { exports: Record<string, string> };
    for (const key of ['./adapters/executive/metric-sources', './domain/executive/metric-sources',
      './public/executive/ezze-demo', './public/executive/metric-sources']) {
      expect(pkg.exports[key], key).toBeDefined();
    }
  }, 30_000);

  test('retirement:ts-statements records BEFORE=54 strictly lower to 8', () => {
    let total = 0;
    for (const file of tsFiles()) total += selectCount(readFileSync(file, 'utf8'));
    expect(total).toBe(8);
    expect(total).toBeLessThan(54);
  });
});
