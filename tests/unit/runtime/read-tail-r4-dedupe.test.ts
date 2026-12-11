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
// kind. No SELECT-bearing TypeScript remains: the dev-only ezze demo and
// the dynamic metric-source drilldown over caller-supplied owner SQL both
// delegate their reads to the native Executive endpoints and carry no SQL.
describe('Runtime read-tail r4 closure: no runtime-owned TS read remains', () => {
  test('no file carries SELECT (0)', () => {
    const carriers = tsFiles()
      .map(file => [file.slice(srcRoot.length + 1), selectCount(readFileSync(file, 'utf8'))] as const)
      .filter(([, count]) => count > 0)
      .sort();
    expect(carriers).toEqual([]);
  });

  test('ezze-demo is native-only (no local gate) and delegates its reads to the native Executive endpoints', () => {
    const ezze = src('executive/ezze-demo.ts');
    expect(ezze).not.toContain('canViewEzzeDemo');
    expect(ezze).not.toContain('EZZE_DEMO_ACCESS_REQUIRED');
    expect(ezze).not.toContain('hasPermission');
    expect(ezze).not.toContain('process.env.NODE_ENV');
    expect(ezze).toContain('nativeEzzeMetrics');
    expect(ezze).toContain('nativeEzzeDocuments');
    expect(ezze).toContain('nativeEzzeNarrative');
    expect(selectCount(ezze)).toBe(0);
    const tables = [...ezze.matchAll(/\b(?:FROM|JOIN)\s+([a-z_]+)/g)].map(m => m[1]).sort();
    expect(tables).toEqual([]);
    for (const owned of ['holding_bindings', 'executive_', 'runtime_health', 'erpx_migrations']) {
      expect(ezze).not.toContain(owned);
    }
    expect(ezze).not.toMatch(writePattern);
    expect(ezze).not.toMatch(/FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('ezze consumers delegate access to native Executive reads (no local TS gate)', async () => {
    const root = resolve(srcRoot, '../../../..');
    const route = readFileSync(resolve(root, 'products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/executive/[[...path]]/route.ts'), 'utf8');
    const screen = readFileSync(resolve(root, 'platform/workplace/src/routes/holdings/[holdingSlug]/_presenters/home/screen.tsx'), 'utf8');
    for (const consumer of [route, screen]) {
      expect(consumer).not.toContain('canViewEzzeDemo');
      expect(consumer).not.toContain('ezze-dev.jesadakorn.com');
      expect(consumer).not.toContain('EZZE_DEMO_ACCESS_REQUIRED');
      expect(selectCount(consumer)).toBe(0);
    }
    expect(route).not.toContain('process.env.NODE_ENV');
    expect(route).toContain('readEzzeMetrics(actor');
    expect(route).toContain('generateEzzeNarrative(actor');
    expect(screen).toContain('readEzzeMetrics(actor, host)');
    // Single shared read: screen probe result is passed to both presenters
    // (like EzzeReport initial={metrics}); ezze-demo.tsx reads no metrics.
    const presenter = readFileSync(resolve(root, 'platform/workplace/src/routes/holdings/[holdingSlug]/_presenters/home/ezze-demo.tsx'), 'utf8');
    expect(presenter).not.toContain('readEzzeMetrics');
    expect(presenter).toContain('EzzeFeedRail({ metrics }');
    expect(presenter).toContain('EzzeExecutivePage({ metrics }');
    expect(screen).toContain('<EzzeExecutivePage metrics={metrics}');
    expect(screen).toContain('<EzzeFeedRail metrics={metrics}');
    // Native deny arrives as coded Error (native-reads fail(code)); http.ts maps it to 403, not 500.
    const http = src('http.ts');
    expect(http).toContain('message === "EZZE_DEMO_ACCESS_REQUIRED"');
    expect(http).toContain('new ApiError(403, "EZZE_DEMO_ACCESS_REQUIRED", "Select the Ezze Demo Owner work role.")');
    const { errorResponse } = await import('@erpx/platform-runtime-server/adapters/http');
    const denied = errorResponse(new Error('EZZE_DEMO_ACCESS_REQUIRED'));
    expect(denied.status).toBe(403);
    expect((await denied.json()).error).toMatchObject({ code: 'EZZE_DEMO_ACCESS_REQUIRED', message: 'Select the Ezze Demo Owner work role.' });
  });

  test('metric-sources delegates caller-supplied owner SQL to the native endpoint and owns no table read', () => {
    const metric = src('executive/metric-sources.ts');
    // Field-service trio is dispatched to readFieldExecutiveMetric (native
    // report sources) in adapters/executive/metrics.ts, never to
    // readMetricSources; its projection entry was unreachable and is deleted.
    for (const dead of ['open-service-orders', 'service-billing-releases', 'field-visit-completion', 'field_service'])
      expect(metric).not.toContain(dead);
    expect(metric).toContain('export async function readMetricSources(actor: WorkContext');
    expect(metric).toContain('nativeMetricSources(actor');
    expect(metric).not.toContain('metricSourceQuery');
    expect(selectCount(metric)).toBe(0);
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
  // The Rust successor (adapters/executive_reads.rs + public facade) is now
  // exposed over composition HTTP (`executive_reads_ezze_router` mounted
  // beside `executive_reads_router`) with a TS native client in
  // native-reads.ts; the ezze and metric-source carriers delegate to it
  // and carry no SQL.
  test('retention audit: Rust successor exists; live consumers block deletion pending TS transport', () => {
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
    const symbols = ['readEzzeMetrics', 'generateEzzeNarrative',
      'readEzzeExampleDocuments', 'metricSourceQuery', 'readMetricSources', 'metricSourceSelection',
      'can_view_ezze_demo', 'read_ezze_metrics', 'generate_ezze_narrative',
      'read_ezze_example_documents', 'metric_source_query', 'read_metric_sources',
      'metric_source_selection', 'EzzeDemo', 'EzzeMetrics'];
    const successor = readFileSync(resolve(srcRoot, 'adapters/executive_reads.rs'), 'utf8');
    for (const s of symbols.filter(s => s.includes('_'))) expect(successor, s).toContain(s);
    expect(readFileSync(resolve(srcRoot, 'public/executive_reads.rs'), 'utf8'))
      .toContain('read_metric_sources');
    const ezzeConsumers = [...walkFiles(resolve(root, 'platform/workplace/src'), ['.ts', '.tsx']),
      ...walkFiles(resolve(root, 'products/apps/ui/src'), ['.ts', '.tsx'])]
      .filter(f => readFileSync(f, 'utf8').includes('public/executive/ezze-demo'));
    expect(ezzeConsumers.length).toBe(4);
    const metricConsumers = walkFiles(resolve(root, 'modules'), ['.ts'])
      .filter(f => readFileSync(f, 'utf8').includes('public/executive/metric-sources'));
    expect(metricConsumers.length).toBe(30);
    const pkg = JSON.parse(readFileSync(
      resolve(root, 'platform/runtime/server/package.json'), 'utf8')) as { exports: Record<string, string> };
    for (const key of ['./adapters/executive/metric-sources', './domain/executive/metric-sources',
      './public/executive/ezze-demo', './public/executive/metric-sources']) {
      expect(pkg.exports[key], key).toBeDefined();
    }
  }, 30_000);

  test('retirement:ts-statements records BEFORE=54 strictly lower to 0', () => {
    let total = 0;
    for (const file of tsFiles()) total += selectCount(readFileSync(file, 'utf8'));
    expect(total).toBe(0);
    expect(total).toBeLessThan(54);
  });
});
