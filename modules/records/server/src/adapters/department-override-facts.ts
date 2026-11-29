import "server-only";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import type {RecordScope} from '@erpx/operations-server/public/staff-policy';
import type {RequestKind} from '@erpx/people-payroll-ui/lib/employee-services';
export type EmployeeRequest = RecordScope & {
    engagement_id?: string | null;
    id: string;
    kind: RequestKind;
    category: string;
    title: string;
    description: string;
    location: string;
    impact: string;
    needed_date: string | null;
    items_json: string;
    currency: string;
    requester_user_id: string;
    created_by: string;
    parent_request_id: string | null;
    state: string;
    team_id: string | null;
    assignee_user_id: string | null;
    routing_json: string;
    approval_json: string;
    blocked_reason: string | null;
    resolution: string;
    purchase_order_id: string | null;
    handover_json: string;
    version: number;
    evidence_version: number;
    created_at: number;
    updated_at: number;
};
import {nativeEmployeeRequestReadRepository} from './employee-requests-read';
import {employeeRequestsProjectionSql} from './platform-owner-projection-sources';
/** Switch to the owner's canonical native read repository; no local TS SQL. */
export const departmentOverrideRequest = (db: SqlDatabase, companyId: string, id: string): Promise<EmployeeRequest | null> => nativeEmployeeRequestReadRepository(db).readReadRequestForOverrideRow(id, companyId);
/** Reuse the owner's canonical employee-request projection (the same fixed
 * selection the native owner states); only the admitted predicates are local. */
const pendingDepartmentRowsSql = `${employeeRequestsProjectionSql} WHERE company_id=? AND state='awaiting_approval' AND approval_json::jsonb->'route'->'steps'->COALESCE((approval_json::jsonb->>'currentStep')::integer,0)->>'stage'='department_approval' ORDER BY updated_at DESC LIMIT 150`;
export async function departmentOverridePendingRequests(db: SqlDatabase, companyId: string) { return (await db.prepare(pendingDepartmentRowsSql).bind(companyId).all<EmployeeRequest>()).results; }
