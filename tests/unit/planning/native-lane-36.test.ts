import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
vi.mock('server-only', () => ({}));
const incomingHeaders = vi.hoisted(() => ({ value: new Headers() }));
vi.mock('next/headers', () => ({ headers: async () => incomingHeaders.value }));
const nativeRequestMock = vi.hoisted(() => ({ request: vi.fn() }));
vi.mock('@erpx/platform-runtime-server/public/native-http', () => ({ nativeRequest: nativeRequestMock.request }));

import {
  nativePlanningPlan,
} from '../../../modules/planning/server/src/adapters/native-lane-36/client';
import { nativePlanningGuard } from '../../../modules/planning/server/src/adapters/native-planning-read';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import {
  PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION,
  PLANNING_RD_ATTACHMENT_SCENARIO_DESCRIPTOR,
  PLANNING_RD_ATTACHMENT_SCENARIO_OPERATIONAL,
  PLANNING_RD_CAPACITY_ALLOCATED_MINUTES,
  PLANNING_RD_CAPACITY_CALENDAR,
  PLANNING_RD_CAPACITY_OPERATIONS,
  PLANNING_RD_PACKAGE_OBLIGATIONS,
  PLANNING_RD_PURCHASE_SCENARIO_SOURCE,
  PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP,
  nativePlanningReadAll,
  nativePlanningSourceSql,
  nativePlanningWrite,
} from '../../../modules/planning/server/src/adapters/native-planning-read';

const ENV = 'ERPX_NATIVE_PLANNING_LANE36_CONFIG';
/** Exact development configuration pin: three registered Holdings. */
const DEV_CONFIG = {
  privateBaseUrl: 'http://127.0.0.1:3198',
  timeoutMs: 10000,
  holdings: [
    {
      origin: 'https://acme.jesadakorn.com',
      host: 'acme.jesadakorn.com',
      holdingId: 'h001',
      holdingSlug: 'acme',
    },
    {
      origin: 'https://northstar.jesadakorn.com',
      host: 'northstar.jesadakorn.com',
      holdingId: 'h002',
      holdingSlug: 'northstar',
    },
    {
      origin: 'https://erpx-internal.jesadakorn.com',
      host: 'erpx-internal.jesadakorn.com',
      holdingId: 'h003',
      holdingSlug: 'erpx',
    },
  ],
} as const;
const config = (mutate: (value: Record<string, any>) => void = () => undefined) => {
  const value = JSON.parse(JSON.stringify(DEV_CONFIG));
  mutate(value);
  return JSON.stringify(value);
};
const incoming = (host: string) => new Headers({ host, cookie: 'session=abc' });

beforeEach(() => {
  process.env[ENV] = config();
  incomingHeaders.value = incoming('acme.jesadakorn.com');
  nativeRequestMock.request.mockReset();
});
afterEach(() => {
  delete process.env[ENV];
  vi.unstubAllGlobals();
});

const srcRoot = resolve(__dirname, '../../../modules/planning/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const guardSql = 'EXISTS(SELECT 1 FROM production_resources WHERE id=? AND company_id=? AND branch_id=? AND version=?)';
const guardValues = ['resource', 'company-acme', 'branch-1', 2];
const ownerReply = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

describe('Planning r3 native guard plan transport', () => {
  it('resolves a registered guard only through the owner read-plan route', async () => {
    nativeRequestMock.request.mockResolvedValue(ownerReply({ data: { statements: [{ sql: guardSql, values: guardValues }] } }));
    await expect(nativePlanningPlan('resources.guard-resource-version', guardValues))
      .resolves.toEqual({ sql: guardSql, values: guardValues });
    const [url, init] = nativeRequestMock.request.mock.calls[0];
    expect(new URL(url).pathname).toBe('/api/v1/holdings/acme/planning/read-plan');
    expect(init.method).toBe('POST');
    expect(init.headers.host).toBe('acme.jesadakorn.com');
    expect(JSON.parse(init.body)).toEqual({ kind: 'resources.guard-resource-version', values: guardValues });
  });

  it('resolves the Holding by exact Host only, with no actor branch', () => {
    const client = src('native-lane-36/client.ts');
    expect(client).not.toContain('ScopedActor');
    expect(client).not.toContain('actor?');
    expect(client).not.toContain('WorkContext');
    expect(client).not.toContain('companyId');
    expect(client).toContain('async function targetFor(config: Config): Promise<Holding>');
    expect(client).toContain('await targetFor(config)');
  });

  it('fails closed on invalid kinds, bind shapes and owner replies', async () => {
    expect(() => nativePlanningGuard({} as never, 'key', 'step', 'bogus.read', []))
      .toThrow(/Review the Planning owner read plan./);
    await expect(nativePlanningPlan('resources.guard-resource-version', [{ nested: true }]))
      .rejects.toThrow(/unavailable/);
    nativeRequestMock.request.mockResolvedValue(ownerReply({ data: { statements: [{ sql: guardSql, values: guardValues.slice(1) }] } }));
    await expect(nativePlanningPlan('resources.guard-resource-version', guardValues))
      .rejects.toThrow(/unavailable/);
    nativeRequestMock.request.mockResolvedValue(ownerReply({ data: { statements: [{ sql: guardSql, values: guardValues }, { sql: guardSql, values: guardValues }] } }));
    await expect(nativePlanningPlan('resources.guard-resource-version', guardValues))
      .rejects.toThrow(/unavailable/);
  });

  it('retires every command-source and resource guard call site to the owner plan', () => {
    const commands = src('production-command-sources-read.ts');
    const resources = src('resources-read.ts');
    for (const name of ['production-command-sources-read.ts', 'resources-read.ts']) {
      const text = src(name);
      expect(text).not.toMatch(/\bassertion\(/);
      expect(text).not.toMatch(/productionResourcesExists\(|planningCommandExistsGuard\(|planningAllocatedMinutes|calendarVersionGuard/);
      expect(text).toContain('nativePlanningGuard(');
    }
    expect(commands.match(/nativePlanningGuard\(/g)).toHaveLength(5);
    expect(resources.match(/nativePlanningGuard\(/g)).toHaveLength(7);
    for (const kind of [
      'PLANNING_GUARD_ROUTING_RESOURCE',
      'PLANNING_GUARD_COMPARISON',
      'PLANNING_GUARD_UNRELEASED_SCENARIO',
      'PLANNING_GUARD_INDEPENDENT_RECOMMENDATION',
      'PLANNING_GUARD_CAPACITY_RESERVATION',
    ]) expect(commands).toContain(kind);
    for (const kind of [
      'PLANNING_GUARD_RESOURCE_VERSION',
      'PLANNING_GUARD_NO_ACTIVE_ALLOCATION',
      'PLANNING_GUARD_ACTIVE_RESOURCE_VERSION',
      'PLANNING_GUARD_CALENDAR_VERSION',
      'PLANNING_GUARD_RELEASED_CAPACITY',
      'PLANNING_GUARD_ALLOCATED_RESOURCE_VERSION',
      'PLANNING_GUARD_ALLOCATED_CALENDAR_VERSION',
    ]) expect(resources).toContain(kind);
  });

  it('moves the package table lock onto the native lock plan contract', () => {
    const purchase = src('purchase-sources.ts');
    expect(purchase).not.toContain('LOCK TABLE');
    expect(purchase).toContain('planningReadTailSources.tableLockShare');
    expect(purchase).toContain('planningReadTailSources.tableLockShareRowExclusive');
    expect(purchase).toContain('nativeStatement(database');
    const contract = JSON.parse(src('planning-read-tail-sources.json')) as Record<string, string>;
    expect(contract.tableLockShare).toBe('LOCK TABLE planning_scenarios,planning_recommendations,planning_scenario_events,planning_resource_allocations,production_resources,production_resource_calendar IN SHARE MODE');
    expect(contract.tableLockShareRowExclusive).toBe('LOCK TABLE planning_scenarios,planning_recommendations,planning_scenario_events,planning_resource_allocations,production_resources,production_resource_calendar IN SHARE ROW EXCLUSIVE MODE');
    let locks = 0;
    for (const entry of readdirSync(resolve(srcRoot, 'adapters'))) {
      if (entry.endsWith('.ts')) locks += (src(entry).match(/LOCK TABLE/g) ?? []).length;
    }
    expect(locks).toBe(0);
  });
});

const rust = readFileSync(resolve(srcRoot, 'public/read_source.rs'), 'utf8');
const selectCount = (text: string) => (text.match(/SELECT /g) ?? []).length;

/** Reassemble one Rust `concat!` string constant exactly as the owner route
 * returns it, so the TS byte oracle and the native registry cannot drift. */
const rustConst = (name: string): string => {
  const decl = `const ${name}: &str =`;
  const at = rust.indexOf(decl);
  expect(at).toBeGreaterThan(-1);
  const body = rust.slice(at + decl.length).trimStart();
  if (!body.startsWith('concat!(')) {
    const match = body.match(/^"((?:[^"\\]|\\.)*)";/);
    expect(match).not.toBeNull();
    return JSON.parse(`"${match![1]}"`) as string;
  }
  const start = rust.indexOf(`${decl} concat!(`);
  expect(start).toBeGreaterThan(-1);
  const end = rust.indexOf('\n);', start);
  expect(end).toBeGreaterThan(start);
  const parts = [...rust.slice(start, end).matchAll(/"((?:[^"\\]|\\.)*)"/g)]
    .map(match => JSON.parse(`"${match[1]}"`) as string);
  return parts.join('');
};

const RUST_KIND: Record<string, string> = {
  [PLANNING_RD_ATTACHMENT_SCENARIO_DESCRIPTOR]: 'RD_ATTACHMENT_SCENARIO_DESCRIPTOR',
  [PLANNING_RD_ATTACHMENT_SCENARIO_OPERATIONAL]: 'RD_ATTACHMENT_SCENARIO_OPERATIONAL',
  [PLANNING_RD_CAPACITY_OPERATIONS]: 'RD_CAPACITY_OPERATIONS',
  [PLANNING_RD_CAPACITY_CALENDAR]: 'RD_CAPACITY_CALENDAR',
  [PLANNING_RD_CAPACITY_ALLOCATED_MINUTES]: 'RD_CAPACITY_ALLOCATED_MINUTES',
  [PLANNING_RD_PACKAGE_OBLIGATIONS]: 'RD_PACKAGE_OBLIGATIONS',
  [PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP]: 'WR_ATTACHMENT_SCENARIO_VERSION_STEP',
  [PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION]: 'RD_GUARD_ATTACHMENT_SCENARIO_VERSION',
};

const planBinds = (kind: string): string => {
  const name = RUST_KIND[kind] ?? kind;
  const at = rust.indexOf(`plan!(${name}`) >= 0
    ? rust.indexOf(`plan!(${name}`)
    : rust.indexOf(`\n    ${name},`);
  expect(at).toBeGreaterThan(-1);
  const start = rust.lastIndexOf('plan!(', at);
  expect(start).toBeGreaterThan(-1);
  const open = rust.indexOf('[', start);
  const close = rust.indexOf(']', open);
  expect(close).toBeGreaterThan(open);
  return rust.slice(open, close + 1);
};

/** Byte-identity oracle for the retired TS scenario fragment, now owned by the
 * Rust registry as SQL_PURCHASE_SCENARIO_SOURCE; never a live query source. */
const PURCHASE_SCENARIO_SOURCE = `SELECT s.id,s.company_id,s.branch_id,s.warehouse_id,s.specification_id,s.specification_version,
 (COALESCE(s.context_json::jsonb->>'comparisonScenarioId','')<>'' OR jsonb_exists(s.context_json::jsonb,'comparison')) advanced,
 jsonb_build_object('scenario',to_jsonb(s)-'status'-'version'-'updated_at','comparison',CASE WHEN comparison.id IS NULL THEN NULL ELSE jsonb_build_array(comparison.id,comparison.company_id,comparison.branch_id,comparison.specification_id,comparison.version) END) witness
 FROM planning_scenarios s LEFT JOIN planning_scenarios comparison ON comparison.id=s.context_json::jsonb->>'comparisonScenarioId'
 AND comparison.id=s.context_json::jsonb->'comparison'->>'scenarioId' AND comparison.company_id=s.company_id AND comparison.branch_id=s.branch_id AND comparison.specification_id=s.specification_id
 AND comparison.version>=(s.context_json::jsonb->'comparison'->>'sourceVersion')::bigint
 WHERE (COALESCE(s.context_json::jsonb->>'comparisonScenarioId','')='' AND NOT(jsonb_exists(s.context_json::jsonb,'comparison'))) OR comparison.id IS NOT NULL`;

const PACKAGE_OBLIGATIONS = `WITH scope AS(SELECT ?::text company_id,?::boolean full),scenarios AS MATERIALIZED(SELECT s.*,valid.id IS NOT NULL source_valid FROM planning_scenarios s LEFT JOIN (${PURCHASE_SCENARIO_SOURCE}) valid ON valid.id=s.id AND valid.company_id=s.company_id,scope WHERE s.company_id=scope.company_id AND (scope.full OR COALESCE(s.context_json::jsonb->>'comparisonScenarioId','')<>'' OR jsonb_exists(s.context_json::jsonb,'comparison') OR valid.id IS NULL))
 SELECT 'scenario' kind,s.id,to_jsonb(s)::text fact FROM scenarios s WHERE s.status NOT IN ('released','cancelled') OR NOT s.source_valid
 UNION ALL SELECT 'recommendation',r.id,to_jsonb(r)::text FROM planning_recommendations r JOIN scenarios s ON s.id=r.scenario_id WHERE r.status NOT IN ('approved','rejected')
 UNION ALL SELECT 'capacity',a.id,to_jsonb(a)::text FROM planning_resource_allocations a JOIN scenarios s ON s.id=a.scenario_id WHERE a.released_at IS NULL
 ORDER BY kind,id`;

const CAPACITY_OPERATIONS = 'SELECT o.*,r.version resource_version,r.status,r.daily_minutes,r.work_weekdays_json,r.branch_id FROM manufacturing_specification_operations o JOIN production_resources r ON r.id=o.resource_id WHERE o.specification_id=? AND r.company_id=? ORDER BY o.ordinal';

describe('Planning r3 fixed tail native retirement', () => {
  it('keeps the retired owner statements byte-identical in the native registry', () => {
    const statements: Array<[string, string]> = [
      ['SQL_ATTACHMENT_SCENARIO_DESCRIPTOR', 'SELECT company_id,branch_id AS branch_id,NULL AS department_id,version AS version FROM planning_scenarios WHERE id=? AND company_id=?'],
      ['SQL_ATTACHMENT_SCENARIO_OPERATIONAL', 'SELECT company_id,branch_id branch_id,NULL::text department_id,version FROM planning_scenarios WHERE id=? AND company_id=?'],
      ['SQL_CAPACITY_OPERATIONS', CAPACITY_OPERATIONS],
      ['SQL_CAPACITY_CALENDAR', 'SELECT available_minutes,version FROM production_resource_calendar WHERE resource_id=? AND work_date=?'],
      ['SQL_CAPACITY_ALLOCATED_MINUTES', 'SELECT COALESCE(sum(minutes),0) minutes FROM planning_resource_allocations WHERE resource_id=? AND work_date=? AND released_at IS NULL'],
      ['SQL_PACKAGE_OBLIGATIONS', PACKAGE_OBLIGATIONS],
      ['SQL_PURCHASE_SCENARIO_SOURCE', PURCHASE_SCENARIO_SOURCE],
    ];
    for (const [name, expected] of statements) expect(rustConst(name)).toBe(expected);
    expect(rustConst('SQL_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP'))
      .toBe('UPDATE planning_scenarios SET version=version+1,updated_at=? WHERE id=? AND version=?');
    expect(rustConst('SQL_GUARD_ATTACHMENT_SCENARIO_VERSION'))
      .toBe('EXISTS(SELECT 1 FROM planning_scenarios WHERE id=? AND company_id=? AND version=?)');
    for (const gone of ['planning-package-fact-sql.ts', 'planning-calendar-source-sql.ts', 'planning-resource-allocation-sql.ts', 'planning-guard-sql.ts', 'planning-command-guard-sql.ts', 'planning-attachment-target-sql.ts'])
      expect(existsSync(resolve(srcRoot, 'adapters', gone))).toBe(false);
  });

  it('keeps the retired bind order in the closed kind set', () => {
    expect(planBinds(PLANNING_RD_ATTACHMENT_SCENARIO_DESCRIPTOR)).toBe('[BindField::RecordId, BindField::CompanyId]');
    expect(planBinds(PLANNING_RD_ATTACHMENT_SCENARIO_OPERATIONAL)).toBe('[BindField::RecordId, BindField::CompanyId]');
    expect(planBinds(PLANNING_RD_CAPACITY_OPERATIONS)).toBe('[BindField::SpecificationId, BindField::CompanyId]');
    expect(planBinds(PLANNING_RD_CAPACITY_CALENDAR)).toBe('[BindField::ResourceId, BindField::WorkDate]');
    expect(planBinds(PLANNING_RD_CAPACITY_ALLOCATED_MINUTES)).toBe('[BindField::ResourceId, BindField::WorkDate]');
    expect(planBinds(PLANNING_RD_PACKAGE_OBLIGATIONS)).toBe('[BindField::CompanyId, BindField::Full]');
    expect(planBinds(PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP)).toBe('[BindField::Now, BindField::RecordId, BindField::Version]');
    expect(PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION).toBe('attachments.planning-scenario-version-guard');
    expect(planBinds(PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION)).toBe('[BindField::RecordId, BindField::CompanyId, BindField::Version]');
  });

  it('moves every fixed adapter call site onto owner kinds', () => {
    const capacity = src('capacity.ts');
    expect(capacity).toContain('nativePlanningReadAll<CapacityOperation>(PLANNING_RD_CAPACITY_OPERATIONS, [specificationId, companyId], db)');
    expect(capacity).toContain('nativePlanningReadFirst<{ available_minutes: number; version: number }>(PLANNING_RD_CAPACITY_CALENDAR, [resourceId, date], db)');
    expect(capacity).toContain('nativePlanningReadFirst<{ minutes: number }>(PLANNING_RD_CAPACITY_ALLOCATED_MINUTES, [resourceId, date], db)');
    expect(capacity).not.toMatch(/\.prepare\(|SELECT |planningPackageFactRows|resourceCalendarByKey|planningResourceAllocationRows/);

    const packages = src('package-obligations.ts');
    expect(packages).toContain('nativePlanningReadAll<Record<string,unknown>>(PLANNING_RD_PACKAGE_OBLIGATIONS,[input.companyId,input.packageId==="manufacturing"],database)');
    expect(packages).toContain('planningPurchaseSourceReadLocks(database)');
    expect(packages).not.toMatch(/\.prepare\(|SELECT |planningPackageFactRows/);

    const operational = src('attachments-operational-facts.ts');
    expect(operational).toContain('PLANNING_RD_ATTACHMENT_SCENARIO_OPERATIONAL');
    expect(operational).toContain('[facts.targetId,facts.companyId]');
    expect(operational).not.toMatch(/versionOwners|allowedTargets|planningAttachmentTarget|\.prepare\(/);

    const policy = src('attachments-policy-facts.ts');
    expect(policy).toContain('PLANNING_RD_ATTACHMENT_SCENARIO_DESCRIPTOR');
    expect(policy).toContain('[facts.targetId,facts.companyId]');
    expect(policy).not.toMatch(/descriptors|planningAttachmentTarget|\.prepare\(/);

    const service = src('attachments-service-facts.ts');
    expect(service).toContain('PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION');
    expect(service).toContain('PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP');
    expect(service).toContain('[targetId, actor.companyId, version]');
    expect(service).toContain('[now, targetId, expectedVersion]');
    expect(service).not.toMatch(/allowedTargets|recordVersionTables|planningAttachmentTarget|\.prepare\(|assertion\(/);
  });

  it('leaves no TS prepare in the planning adapters', () => {
    let prepares = 0;
    let assertions = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) {
          const text = readFileSync(path, 'utf8');
          prepares += (text.match(/\.prepare\(/g) ?? []).length;
          assertions += (text.match(/\bassertion\(/g) ?? []).length;
        }
      }
    };
    walk(srcRoot);
    expect(prepares).toBe(0);
    expect(assertions).toBe(0);
    expect(src('executive-metric-projections.ts')).not.toContain('.prepare(');
    expect(src('executive-metric-projections.ts')).toContain('execMetricKind');
    expect(src('executive-metric-projections.ts')).toContain('nativePlanningPlan(kind, values)');
  });

  it('fails closed on unknown kinds before any owner call', async () => {
    expect(() => nativePlanningWrite('bogus.write', [], {} as never))
      .toThrow(/Review the Planning owner read plan./);
    await expect(nativePlanningReadAll('bogus.read', [], {} as never))
      .rejects.toThrow(/Review the Planning owner read plan./);
    await expect(nativePlanningSourceSql('bogus.read'))
      .rejects.toThrow(/Review the Planning owner read plan./);
    expect(selectCount(rustConst('SQL_ATTACHMENT_SCENARIO_DESCRIPTOR'))).toBe(1);
    expect(selectCount(rustConst('SQL_CAPACITY_OPERATIONS'))).toBe(1);
  });

  it('resolves a bindless source fragment only through the owner route', async () => {
    nativeRequestMock.request.mockResolvedValue(ownerReply({ data: { statements: [{ sql: PURCHASE_SCENARIO_SOURCE, values: [] }] } }));
    await expect(nativePlanningSourceSql(PLANNING_RD_PURCHASE_SCENARIO_SOURCE)).resolves.toBe(PURCHASE_SCENARIO_SOURCE);
    const [, init] = nativeRequestMock.request.mock.calls[0];
    expect(JSON.parse(init.body)).toEqual({ kind: 'purchases.planning-scenario-rows', values: [] });
    expect(PLANNING_RD_PURCHASE_SCENARIO_SOURCE).toBe('purchases.planning-scenario-rows');
  });
});
