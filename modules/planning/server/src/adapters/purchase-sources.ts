import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeStatement} from "@erpx/platform-runtime-server/public/native-plan";
import {planningReadTailSources} from "./planning-read-tail-contract";
import {planningSourceRows} from "./planning-image-source-sql";
/** Persisted comparison identity, not an MRP route or a client label, owns the
 * advanced operation. A malformed comparison never becomes a basic plan. */
export const planningPurchaseScenarioRows=planningSourceRows(
 `s.id,s.company_id,s.branch_id,s.warehouse_id,s.specification_id,s.specification_version,
 (COALESCE(s.context_json::jsonb->>'comparisonScenarioId','')<>'' OR jsonb_exists(s.context_json::jsonb,'comparison')) advanced`,
 `jsonb_build_object('scenario',to_jsonb(s)-'status'-'version'-'updated_at','comparison',CASE WHEN comparison.id IS NULL THEN NULL ELSE jsonb_build_array(comparison.id,comparison.company_id,comparison.branch_id,comparison.specification_id,comparison.version) END)`,
 'witness',
 `planning_scenarios s LEFT JOIN planning_scenarios comparison ON comparison.id=s.context_json::jsonb->>'comparisonScenarioId'
 AND comparison.id=s.context_json::jsonb->'comparison'->>'scenarioId' AND comparison.company_id=s.company_id AND comparison.branch_id=s.branch_id AND comparison.specification_id=s.specification_id
 AND comparison.version>=(s.context_json::jsonb->'comparison'->>'sourceVersion')::bigint
 WHERE (COALESCE(s.context_json::jsonb->>'comparisonScenarioId','')='' AND NOT(jsonb_exists(s.context_json::jsonb,'comparison'))) OR comparison.id IS NOT NULL`);
export const planningPurchaseRecommendationRows=planningSourceRows(
 'r.id,s.company_id,s.branch_id,s.warehouse_id,s.specification_id,s.specification_version,s.advanced',
 `jsonb_build_object('recommendation',to_jsonb(r)-'status'-'version'-'updated_at'-'reviewed_by','scenario',s.witness)`,
 'witness',
 `planning_recommendations r JOIN (${planningPurchaseScenarioRows}) s ON s.id=r.scenario_id`);
export const planningPurchaseResourceRows=planningSourceRows(
 'id,company_id,branch_id,false advanced',
 'jsonb_build_array(id,company_id,branch_id,created_by,created_at)',
 'witness',
 'production_resources',
 ',',
 ' FROM ');
/** Native-owned table-lock plans: the closed kind selects the exact contract
 * statement; the caller's unit always executes it, never a TS literal. */
export function planningPurchaseSourceReadLocks(database:SqlDatabase,writer=false){
  return [nativeStatement(database,{sql:writer?planningReadTailSources.tableLockShareRowExclusive:planningReadTailSources.tableLockShare,values:[]})];
}
