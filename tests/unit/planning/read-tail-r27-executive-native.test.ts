import { describe, expect, test } from 'vitest';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';

const srcRoot = resolve(__dirname, '../../../modules/planning/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const pub = (name: string) => readFileSync(resolve(srcRoot, 'public', name), 'utf8');
const selectCount = (text: string) => (text.match(/SELECT /g) ?? []).length;

describe('Planning r27 executive projection native cutover', () => {
  test('both executive call sites are native-owned and emit no TS SQL', () => {
    const caller = src('production-command-sources-read.ts');
    expect(caller).toContain('nativePlanningReadFirst<Row>(PLANNING_RD_EXECUTIVE_SHORTAGE,[recordId,companyId,branchId,branchId,from,to],db)'); // executive-shortage single row is RD-transport native-owned
    expect(caller).not.toContain('nativeExecutiveShortage(');
    expect(caller).toContain('nativePlanningReadFirst<Row>(eligibilityKind==="proposed"?PLANNING_RD_EXECUTIVE_RECOMMENDATION_PROPOSED:PLANNING_RD_EXECUTIVE_RECOMMENDATION_CAPACITY,[recordId,companyId,branchId,branchId,from,to],db)'); // executive-recommendation single row is RD-transport native-owned
    expect(caller).not.toContain('nativeExecutiveRecommendation(');
    expect(caller.match(/db\.prepare/g) ?? []).toHaveLength(0);
    expect(caller).not.toContain('planningSelectFrom');
    expect(caller).not.toContain('shortageProjection');
    expect(caller).not.toContain('jsonb_path_exists');
  });

  test('the lane-36 scoped executive transport is deleted; both kinds are RD-owned', () => {
    const client = src('native-lane-36/client.ts');
    const caller = src('production-command-sources-read.ts');
    expect(caller).toContain('PLANNING_RD_EXECUTIVE_RECOMMENDATION_PROPOSED');
    expect(caller).toContain('PLANNING_RD_EXECUTIVE_RECOMMENDATION_CAPACITY');
    expect(src('native-planning-read.ts')).toContain("export const PLANNING_RD_EXECUTIVE_RECOMMENDATION_PROPOSED = 'command-sources.executive-recommendation-proposed';");
    expect(src('native-planning-read.ts')).toContain("export const PLANNING_RD_EXECUTIVE_RECOMMENDATION_CAPACITY = 'command-sources.executive-recommendation-capacity';");
    expect(client).not.toContain("'executive-recommendation'");
    expect(client).not.toContain("'executive-shortage'");
    expect(client).not.toContain('const EXECUTIVE_KEYS = [');
    expect(client).not.toContain('LaneKind');
    expect(client).not.toContain('KINDS');
    expect(client).not.toContain('isRowKind');
    expect(client).not.toContain('isExecutiveKind');
    expect(client).not.toContain('export const nativeExecutiveShortage');
    expect(client).not.toContain('export const nativeExecutiveRecommendation');
    expect(client).toContain('export async function nativePlanningPlan');
    expect(client.match(/db\.prepare/g) ?? []).toHaveLength(0);
  });

  test('the shared SELECT head is deleted and capacity keeps its single-line builder', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/planning-select-from-sql.ts'))).toBe(false);
    expect(readdirSync(resolve(srcRoot, 'adapters'))).not.toContain('planning-select-from-sql.ts');
    expect(src('capacity.ts')).toContain('PLANNING_RD_CAPACITY_OPERATIONS');
    expect(src('capacity.ts')).not.toContain('planningSelectFrom');
  });

  test('the native statements are the byte-exact registered executive plans', () => {
    const postgres = src('native_lane_36/postgres.rs');
    expect(postgres).toContain('LazyLock::new(|| positional(registered_executive::SHORTAGE_EXEC_SQL))');
    expect(postgres).toContain('LazyLock::new(|| positional(registered_executive::PROPOSED_EXEC_SQL))');
    expect(postgres).toContain('LazyLock::new(|| positional(registered_executive::CAPACITY_EXEC_SQL))');
    expect(postgres).toContain('"executive-shortage" | "executive-recommendation" => map_executive(row)');
    const registry = pub('read_source.rs');
    expect(registry).toContain('RD_EXECUTIVE_SHORTAGE\n                    | RD_EXECUTIVE_RECOMMENDATION_PROPOSED');
  });

  test('retirement:ts-statements drops to 0', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += selectCount(readFileSync(path, 'utf8'));
      }
    };
    walk(srcRoot);
    expect(total).toBe(0); // final TS SELECT builder deleted with the *-sql wrappers
    expect(total).toBeLessThan(13);
  });
});
