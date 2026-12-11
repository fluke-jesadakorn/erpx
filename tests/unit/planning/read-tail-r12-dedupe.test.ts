import { describe, expect, test } from 'vitest';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { planningJsonbRowByKey } from '../../../modules/planning/server/src/adapters/planning-jsonb-row-sql';

const srcRoot = resolve(__dirname, '../../../modules/planning/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const selectCount = (text: string) => (text.match(/SELECT /g) ?? []).length;
const contract = JSON.parse(src('planning-read-tail-sources.json')) as Record<string, string>;
const rust = readFileSync(resolve(srcRoot, 'public/read_source.rs'), 'utf8');
const rustConst = (name: string): string => {
  const decl = `const ${name}: &str =`;
  const at = rust.indexOf(decl);
  expect(at).toBeGreaterThan(-1);
  const body = rust.slice(at + decl.length).trimStart();
  if (!body.startsWith('concat!(')) return JSON.parse(`"${body.match(/^"((?:[^"\\]|\\.)*)";/)![1]}"`) as string;
  const start = rust.indexOf(`${decl} concat!(`);
  const end = rust.indexOf('\n);', start);
  return [...rust.slice(start, end).matchAll(/"((?:[^"\\]|\\.)*)"/g)].map(m => JSON.parse(`"${m[1]}"`) as string).join('');
};

// Verbatim pre-dedupe subqueries from HEAD for the two attachment-lineage
// single-JSON-row lookups. Byte-identity oracles only, never live query sources.
const COMPARISON_ROW = "(SELECT to_jsonb(comparison) FROM planning_scenarios comparison WHERE comparison.id=CASE WHEN scenario.context_json IS JSON OBJECT THEN scenario.context_json::jsonb->>'comparisonScenarioId' END AND comparison.company_id=scenario.company_id)";
const RECOMMENDATION_ROW = '(SELECT to_jsonb(recommendation) FROM planning_recommendations recommendation WHERE recommendation.scenario_id=scenario.id)';

const generated = [
  planningJsonbRowByKey('planning_scenarios', 'comparison', "comparison.id=CASE WHEN scenario.context_json IS JSON OBJECT THEN scenario.context_json::jsonb->>'comparisonScenarioId' END AND comparison.company_id=scenario.company_id"),
  planningJsonbRowByKey('planning_recommendations', 'recommendation', 'recommendation.scenario_id=scenario.id'),
];

const EXPECTED_SCENARIO_SOURCE = `SELECT scenario.id,scenario.company_id,scenario.specification_id,scenario.warehouse_id,
 jsonb_build_object('scenario',to_jsonb(scenario),
 'comparison',${COMPARISON_ROW},
 'recommendation',${RECOMMENDATION_ROW},
 'resources',(SELECT jsonb_agg(jsonb_build_object('allocation',to_jsonb(allocation),'resource',to_jsonb(resource),
 'calendar',(SELECT jsonb_agg(to_jsonb(calendar) ORDER BY calendar.work_date) FROM production_resource_calendar calendar WHERE calendar.resource_id=resource.id)) ORDER BY allocation.id)
 FROM planning_resource_allocations allocation LEFT JOIN production_resources resource ON resource.id=allocation.resource_id AND resource.company_id=scenario.company_id WHERE allocation.scenario_id=scenario.id)) image
 FROM planning_scenarios scenario`;

describe('Planning read-tail r12 parameterized attachment-lineage JSON-row family', () => {
  test('builder reproduces both originals byte-identically', () => {
    expect(generated).toEqual([COMPARISON_ROW, RECOMMENDATION_ROW]);
  });

  test('attachment sources are native bindless kinds over the byte-identical registry SQL', () => {
    expect(rustConst('SQL_ATTACHMENT_SCENARIO_SOURCE')).toBe(EXPECTED_SCENARIO_SOURCE);
    expect(rustConst('SQL_ATTACHMENT_RECOMMENDATION_SOURCE')).toBe(`SELECT recommendation.id,recommendation.scenario_id,scenario.company_id,
 jsonb_build_object('recommendation',to_jsonb(recommendation),'scenario',scenario.image) image
 FROM planning_recommendations recommendation LEFT JOIN (${EXPECTED_SCENARIO_SOURCE}) scenario ON scenario.id=recommendation.scenario_id`);
    const bridge = src('native-planning-read.ts');
    expect(bridge).toContain("export const PLANNING_RD_ATTACHMENT_SCENARIO_SOURCE = 'attachments.planning-scenario-source-rows';");
    expect(bridge).toContain("export const PLANNING_RD_ATTACHMENT_RECOMMENDATION_SOURCE = 'attachments.planning-recommendation-source-rows';");
    expect(bridge).toContain('export async function nativePlanningSourceSql');
    const attachment = src('attachment-read-sources.ts');
    expect(attachment.trim()).toBe("import 'server-only';");
    expect(attachment).not.toContain(COMPARISON_ROW);
    expect(attachment).not.toContain(RECOMMENDATION_ROW);
  });

  test('native read-tail contract owns the retired literal and stays read-only', () => {
    const shared = src('planning-jsonb-row-sql.ts');
    expect(selectCount(shared)).toBe(0);
    expect(shared).toContain("from './planning-read-tail-contract'");
    expect(src('planning-read-tail-contract.ts')).toContain("planning-read-tail-sources.json");
    expect(shared).toContain('planningReadTailSources.jsonbRowByKey');
    expect(contract.jsonbRowByKey).toBe('(SELECT to_jsonb({alias}) FROM {table} {alias} WHERE {predicate})');
    expect(shared).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    for (const sql of generated) {
      expect(sql.toUpperCase()).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  test('r4-r11 helpers, native consumers and all lock statements stay untouched', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/planning-guard-sql.ts'))).toBe(false);
    expect(readdirSync(resolve(srcRoot, 'adapters'))).not.toContain('planning-guard-sql.ts');
    expect(existsSync(resolve(srcRoot, 'adapters/planning-command-guard-sql.ts'))).toBe(false);
    expect(existsSync(resolve(srcRoot, 'adapters/planning-attachment-target-sql.ts'))).toBe(false);
    expect(readdirSync(resolve(srcRoot, 'adapters'))).not.toContain('planning-attachment-target-sql.ts');
    expect(existsSync(resolve(srcRoot, 'adapters/planning-scoped-list-sql.ts'))).toBe(false);
    expect(existsSync(resolve(srcRoot, 'adapters/planning-scoped-row-sql.ts'))).toBe(false);
    expect(existsSync(resolve(srcRoot, 'adapters/planning-calendar-source-sql.ts'))).toBe(false);
    expect(existsSync(resolve(srcRoot, 'adapters/planning-resource-allocation-sql.ts'))).toBe(false);
    expect(src('executive-metric-projections.ts')).not.toContain('planningBranchDisplayLabelSql');
    expect(src('executive-metric-projections.ts')).not.toContain('metricLabelCountProjection');
    expect(src('executive-metric-projections.ts')).toContain('execMetricKind');
    expect(src('purchase-sources.ts')).toContain('planningReadTailSources.tableLockShare');
    expect(src('attachment-read-sources.ts')).not.toMatch(/LOCK TABLE|FOR UPDATE|FOR SHARE|pg_advisory/i);

    const publicBarrel = readFileSync(resolve(srcRoot, 'public/attachment-read-sources.ts'), 'utf8');
    expect(publicBarrel).toContain('nativePlanningSourceSql');
    expect(publicBarrel).toContain('PLANNING_RD_ATTACHMENT_SCENARIO_SOURCE');
    expect(publicBarrel).toContain('PLANNING_RD_ATTACHMENT_RECOMMENDATION_SOURCE');

    const nativeRead = readFileSync(resolve(srcRoot, 'adapters/planning_read.rs'), 'utf8');
    expect(nativeRead).toContain('pub async fn workspace');
    expect(nativeRead).toContain('pub fn parse_shortages');
  });

  test('retirement:ts-statements stays strictly below the r12 BEFORE=30 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += selectCount(readFileSync(path, 'utf8'));
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(30);
    expect(total).toBeLessThanOrEqual(29);
  });
});
