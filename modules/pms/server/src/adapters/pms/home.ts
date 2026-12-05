import "server-only";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { holdingResources } from "../../../../../../platform/runtime/server/src/public/runtime";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { readListPage } from "@erpx/work-projection-server/public/list-page";
import {homePosts,postView} from '@erpx/collaboration-server/public/social-home';
import { readablePmsHomePosts } from "@erpx/collaboration-server/public/pms-home-read-facts";
import { pmsSourceRecipients } from "@erpx/pms-server/adapters/pms/source";
import { pmsSourcesSql, pmsSourceReadableSql } from "@erpx/pms-server/adapters/pms/source-policy";
import { PMS_RECIPIENT_CROSS_JOIN_SQL } from '../pms-read-tail-r21-sql';
import type { TaskRow } from "@erpx/pms-server/domain/home";
import { createPmsHomeApplication, type PmsHomeRepository, type PmsTaskPageOptions } from "@erpx/pms-server/application/home";
import { pmsCompanyHistoryAllowed, requirePmsCompanyHistory } from "@erpx/pms-server/adapters/read-purchase-boundary";
import { requirePmsFinancialRead } from "@erpx/pms-server/adapters/property-purchase-boundary";
import { nativePmsReadAll, PMS_RD_HOTEL_SOURCES, PMS_RD_HOTEL_MONEY, PMS_RD_HOME_TASK_COUNTS, PMS_RD_HOME_TASKS } from "../native-pms-read";
import { nativeHomeMetrics } from "../native-home-metrics/client";
export type { PmsHomeView, PmsHomeTask, PmsHotelOverview } from "@erpx/pms-server/domain/home";
const taskFlags = (actor: WorkContext) => [
    hasPermission(actor, "finance.approve"), hasPermission(actor, "pms.cashier"), hasPermission(actor, "pms.approve"), hasPermission(actor, "pms.audit"),
    hasPermission(actor, "pms.frontdesk"), hasPermission(actor, "pms.housekeeping"), hasPermission(actor, "pms.inspect"), hasPermission(actor, "pms.maintenance"),
];
export function taskQuery(actor: WorkContext, propertyId?: string, mine = false, selectedLabel?: string) {
    const can = (permission: string) => hasPermission(actor, permission) ? "TRUE" : "FALSE";
    const finance = can("finance.approve"), cashier = can("pms.cashier"), approve = can("pms.approve"), audit = can("pms.audit");
    const own = `iam_same_person(pr.data->>'userId',recipient.user_id,pr.company_id)`;
    const requestOwn = `iam_same_person(pr.data->>'requestedBy',recipient.user_id,pr.company_id)`;
    const recordedOwn = `iam_same_person(pr.data->>'recordedBy',recipient.user_id,pr.company_id)`;
    const actionable = `(CASE WHEN pr.kind='transfer' THEN ${finance} AND NOT ${recordedOwn}
    WHEN pr.kind='refund' AND pr.data->>'state'='approved' THEN ${cashier}
    WHEN pr.kind IN ('refund','correction') THEN ${approve} AND NOT ${requestOwn}
    WHEN pr.kind='shift' AND pr.data->>'state'='closed' THEN ${approve}
    WHEN pr.kind='task' AND pr.data->>'state'='clean' THEN ${can("pms.inspect")} AND NOT iam_same_person(pr.data->>'completedBy',recipient.user_id,pr.company_id)
    ELSE TRUE END)`;
    const label = `CASE WHEN pr.kind='stay' THEN CASE WHEN pr.data->>'state'='reserved' THEN 'arrivals' ELSE 'departures' END
    WHEN pr.kind='task' THEN CASE WHEN pr.data->>'state'='clean' THEN 'inspection' ELSE 'housekeeping' END
    WHEN pr.kind='room' THEN CASE WHEN pr.data->>'cleanliness'='clean' THEN 'inspection' ELSE 'housekeeping' END
    WHEN pr.kind='transfer' THEN 'transfers' WHEN pr.kind='correction' THEN 'corrections' WHEN pr.kind='refund' THEN 'refunds'
    WHEN pr.kind='shift' THEN CASE WHEN pr.data->>'state'='closed' THEN 'variance' ELSE 'shift' END ELSE 'night' END`;
    const urgent = `(pr.kind='night' OR (pr.kind='shift' AND pr.data->>'state'='closed') OR pr.data->>'priority'='urgent'
    OR (pr.kind='stay' AND pr.data->>'state'='in_house' AND pr.data->>'departure'<pr.business_date))`;
    return { sql: `WITH operational AS MATERIALIZED (
    SELECT pr.*
    FROM (${pmsSourcesSql}) pr ${PMS_RECIPIENT_CROSS_JOIN_SQL}
    WHERE pr.company_id=? AND (?::text IS NULL OR pr.branch_id=?) AND (?::text IS NULL OR pr.property_id=?)
      AND (
      (pr.kind='stay' AND ${can("pms.frontdesk")} AND ((pr.data->>'state'='reserved' AND pr.data->>'arrival'<=pr.business_date)
        OR (pr.data->>'state'='in_house' AND pr.data->>'departure'<=pr.business_date)))
      OR (pr.kind='task' AND pr.data->>'state' NOT IN ('done','superseded')
        AND (${can("pms.housekeeping")} OR ${can("pms.inspect")} OR ${can("pms.maintenance")}))
      OR (pr.kind='room' AND pr.data->>'active'='true' AND pr.data->>'cleanliness' IN ('dirty','clean')
        AND NOT EXISTS(SELECT 1 FROM pms_records t WHERE t.property_id=pr.property_id AND t.kind='task'
          AND t.data_json::jsonb->>'roomId'=pr.id AND t.data_json::jsonb->>'state' NOT IN ('done','superseded'))
        AND ((${can("pms.housekeeping")} AND pr.data->>'cleanliness'='dirty') OR (${can("pms.inspect")} AND pr.data->>'cleanliness'='clean')))
      OR (pr.kind='transfer' AND pr.data->>'state'='pending' AND ((${finance} AND NOT ${recordedOwn}) OR (${cashier} AND ${recordedOwn})))
      OR (pr.kind IN ('refund','correction') AND pr.data->>'state' IN ('requested','pending')
        AND ((${approve} AND NOT ${requestOwn}) OR (${cashier} AND ${requestOwn})))
      OR (pr.kind='refund' AND pr.data->>'state'='approved' AND ${cashier})
      OR (pr.kind='shift' AND ((pr.data->>'state'='open' AND ${cashier} AND ${own})
        OR (pr.data->>'state'='closed' AND (pr.data->>'variance')::bigint<>0 AND (${approve} OR ${audit}))))
      OR (pr.kind='night' AND pr.data->>'state'='blocked' AND ${audit})
    )) SELECT pr.*,${label} label,COALESCE(${urgent},FALSE) urgent,${actionable} actionable,
      rr.data_json::jsonb->>'number' room_number,
      CASE WHEN COALESCE(${urgent},FALSE) THEN '0' ELSE '1' END || lpad(pr.updated_at::text,16,'0') page_key
    FROM operational pr ${PMS_RECIPIENT_CROSS_JOIN_SQL}
    LEFT JOIN pms_records rr ON rr.property_id=pr.property_id AND rr.id=pr.data->>'roomId' AND rr.kind='room'
    WHERE ${pmsSourceReadableSql("pr", "recipient.user_id", "?::text")}
    ${mine ? `AND (${actionable}) AND (pr.kind<>'task' OR pr.data->>'state'='clean' OR pr.data->>'assigneeId'=recipient.user_id OR COALESCE(pr.data->>'assigneeId','')='')` : ""}
    AND (?::text IS NULL OR (${label})=?)`,
        args: [actor.userId, actor.companyId, actor.branchId, actor.branchId, propertyId ?? null, propertyId ?? null,actor.userId, actor.assignmentId, selectedLabel ?? null, selectedLabel ?? null] };
}
function repository(db: SqlDatabase): PmsHomeRepository {
    return {
        // The mounted axum owner executes the retained statement and returns the
        // complete twelve-field payload. No SQL is planned or run in TypeScript.
        hotelMetrics: (facts: {
            companyId: string;
            branchId: string | null;
            branchId2: string | null;
            propertyId: string | null;
            propertyId2: string | null;
        }) => nativeHomeMetrics({
            companyId: facts.companyId,
            branchId: facts.branchId,
            propertyId: facts.propertyId,
        }).then(results => ({ results: results.map(row => ({ ...row, currency: row.currency ?? "" })) })),
        hotelMoney: (facts: {
            companyId: string;
            branchId: string | null;
            branchId2: string | null;
            companyId2: string;
            branchId3: string | null;
            branchId4: string | null;
            propertyId: string | null;
            propertyId2: string | null;
        }) => nativePmsReadAll<{
            id: string;
            room_revenue: number;
            receivable: number;
            advance: number;
            deposit: number;
        }>(PMS_RD_HOTEL_MONEY, [facts.companyId, facts.branchId, facts.branchId2, facts.companyId2, facts.branchId3, facts.branchId4, facts.propertyId, facts.propertyId2], db),
        hotelSources: (facts: {
            id: string;
            id2: string;
            id3: string;
            metric: "occupancy" | "adr" | "revpar" | "room_revenue";
            businessDate: string;
            metric2: "occupancy" | "adr" | "revpar" | "room_revenue";
            businessDate2: string;
            businessDate3: string;
            metric3: "occupancy" | "adr" | "revpar" | "room_revenue";
            businessDate4: string;
            offset: number;
        }) => nativePmsReadAll<{
            id: string;
            kind: string;
            version: number;
            data_json: string;
        }>(PMS_RD_HOTEL_SOURCES, [facts.id, facts.id2, facts.id3, facts.metric, facts.businessDate, facts.metric2, facts.businessDate2, facts.businessDate3, facts.metric3, facts.businessDate4, facts.offset], db),
        taskPage: (actor, options) => { const query = taskQuery(actor, options.propertyId, options.mine, options.label); return readListPage<TaskRow>(db, { ...query, scope: [actor.companyId, actor.branchId, actor.userId, actor.assignmentId, options.propertyId, options.mine, options.label], cursor: options.cursor, limit: options.limit ?? 12 }); }, tasks: async (actor) => { const query = taskQuery(actor); return (await nativePmsReadAll<TaskRow>(PMS_RD_HOME_TASKS, [...taskFlags(actor), ...query.args], db)).results; }, readablePosts: (actor, loadedIds, now) => readablePmsHomePosts(db, actor, loadedIds, now), counts: (actor, propertyId, mine) => {
            const taskSql = taskQuery(actor, propertyId, mine);
            return nativePmsReadAll<{
                label: string;
                count: number;
                urgent: number;
            }>(PMS_RD_HOME_TASK_COUNTS, [...taskFlags(actor), ...taskSql.args], db);
        }, post: (actor, id) => postView(db, actor, id), posts: (actor, options) => homePosts(db, actor, options), recipients: actor => pmsSourceRecipients(db, actor),
    };
}
const application = createPmsHomeApplication({ resource: async (holdingId) => ({ write: repository((await holdingResources(holdingId)).write) }), clock: { now: () => Date.now() }, require: requirePermission, error: (status, code, message) => new ApiError(status, code, message) });
export async function pmsTaskPage(db: SqlDatabase, actor: WorkContext, options: PmsTaskPageOptions = {}) { await requirePmsCompanyHistory(db, actor); return application.pmsTaskPage(repository(db), actor, options); }
export async function pmsOperationalWork(db: SqlDatabase, actor: WorkContext) { if (!await pmsCompanyHistoryAllowed(db, actor)) return []; await requirePmsCompanyHistory(db, actor); return application.pmsOperationalWork(repository(db), actor); }
export async function pmsHotelOverview(db: SqlDatabase, actor: WorkContext, propertyId?: string) { await requirePmsCompanyHistory(db, actor); if (hasPermission(actor, "pms.reports")) await requirePmsCompanyHistory(db, actor, "pms.reports"); return application.pmsHotelOverview(repository(db), actor, propertyId); }
/** Finance-owned source view keeps full accounting/included Hotel licensing and
 * its original Finance plus Hotel-report authority, independent of PMS UI entry. */
export async function pmsFinancialHotelOverview(db: SqlDatabase, actor: WorkContext, propertyId?: string) { await requirePmsFinancialRead(db, actor, true); return application.pmsHotelOverview(repository(db), actor, propertyId); }
export async function pmsHome(actor: WorkContext, options: Parameters<typeof application.pmsHome>[1] = {}) { const db=(await holdingResources(actor.holdingId)).write; await requirePmsCompanyHistory(db, actor); if (hasPermission(actor, "pms.reports")) await requirePmsCompanyHistory(db, actor, "pms.reports"); return application.pmsHome(actor, options); }
export type PmsHome = Awaited<ReturnType<typeof pmsHome>>;
export async function pmsHotelSources(actor: WorkContext, id: string, metric: "occupancy" | "adr" | "revpar" | "room_revenue", businessDate: string, page = 1) { const db=(await holdingResources(actor.holdingId)).write; await requirePmsCompanyHistory(db, actor, metric === "occupancy" ? "pms.read" : "pms.reports"); return application.pmsHotelSources(actor, id, metric, businessDate, page); }
