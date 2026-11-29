import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkSnapshot } from "@erpx/work-projection-server/domain/work-items";
import { createDailyPlan, type DailyPlanUnit, type DailyPlanResult } from "@erpx/work-projection-server/application/daily-plan";
import type { PlanRow } from "@erpx/work-projection-server/domain/daily-plan";
import type { SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import { nativeOwnerWrite, nativeOwnerWriteRow } from "./native-owner-write";
import { noopSql } from "./read-tail-sql";
const service = createDailyPlan<SqlStatement>({ clock: { now: () => Date.now() }, error: (status, code, message) => new ApiError(status, code, message) });
export function dailyPlanUnit(db: SqlDatabase): DailyPlanUnit<SqlStatement> {
    return {
        // The owner-authored read executes in the mounted native owner-read
        // route; no TypeScript SQL or fallback remains for this read.
        read: (companyId, userId, date) => nativeOwnerWriteRow<PlanRow>('wp_daily_plan_read', [companyId, userId, date], `wp-daily-plan-read:${companyId}:${userId}:${date}`, { companyId }),
        // Native axum owner write executes the version-guarded upsert and its ledger.
        write: async (companyId, userId, date, items, version, key, now, expected) => nativeOwnerWrite('wp_daily_plan_write',[companyId,userId,date,items,version,key,now,expected],`wp-daily-plan:${key}`,{companyId,now},()=>db.prepare(noopSql)),
        replay: (actor, key, id, input) => replayCommand<DailyPlanResult>(db, actor, key, "daily.plan.save", id, input)
    };
}
export function readDailyPlan(db: SqlDatabase, actor: Pick<WorkContext, "companyId" | "userId">, date: string, snapshot: WorkSnapshot) { return service.readDailyPlan(dailyPlanUnit(db), actor, date, snapshot); }
export function saveDailyPlan(db: SqlDatabase, actor: WorkContext, raw: unknown, commandKey: string, snapshot: WorkSnapshot) { return service.saveDailyPlan(dailyPlanUnit(db), actor, raw, commandKey, snapshot); }
export { dailyPlanSaveSchema, dailyPlanReferenceKey } from "@erpx/work-projection-server/domain/daily-plan";
export type { DailyPlanSave, DailyPlanReference, DailyPlanWork, DailyPlanView } from "@erpx/work-projection-server/domain/daily-plan";
