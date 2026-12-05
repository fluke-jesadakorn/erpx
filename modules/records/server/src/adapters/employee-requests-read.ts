

import { EmployeeRequestsSupportOwnedFacts } from '@erpx/support-server/public/records-employee-requests-owned-facts';
import { EmployeeRequestsFilesOwnedFacts } from '@erpx/files-server/public/records-employee-requests-owned-facts';

import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";

import type { WorkContext } from "@erpx/identity-access-server/public/authorization";

import { resourceRequestRoute, spendingStepCandidates } from "@erpx/people-payroll-server/public/expense-routing";
import { departmentStepEligible } from '@erpx/organization-server/public/department-authority-reads';
import { canOverrideStaffStep } from '@erpx/workflow-server/public/approval-planning';
import { inServiceWorkspace, serviceMember, serviceOwner } from "@erpx/support-server/public/service-access";
import { teamHandlers } from '@erpx/support-server/public/service-team-reads';

import { ApiError as NativeApiError } from '@erpx/platform-runtime-server/public/http';
import { type EmployeeRequest } from '@erpx/records-server/domain/employee-requests';

import { BusinessRuleError } from '@erpx/platform-shared-server/index';

import{createEmployeeRequestRead,type createEmployeeRequestReadPorts}from '@erpx/records-server/application/employee-requests';
import { nativeRecordsReadAll, nativeRecordsReadFirst, RECORDS_RD_EMPLOYEE_REQUEST_CHILDREN, RECORDS_RD_EMPLOYEE_REQUEST_EVENTS, RECORDS_RD_EMPLOYEE_REQUEST_ROW } from './native-records-read';

/** Records-owned canonical native employee-request read. Every fixed SELECT
 * is planned by the owner registry and executed on the caller's already-open
 * unit; no duplicate TypeScript SQL is retained. */
export function nativeEmployeeRequestReadRepository(database:SqlDatabase):createEmployeeRequestReadPorts<SqlStatement>['repository']{
    const readRow = (id: string, companyId: string) => nativeRecordsReadFirst<EmployeeRequest>(RECORDS_RD_EMPLOYEE_REQUEST_ROW, [id, companyId], companyId, database);
    return{readReadRequestForOverrideRow: readRow,readReadEmployeeRequestRow: readRow,readRequestAttachmentsEffect(...args) { return EmployeeRequestsFilesOwnedFacts(database).readRequestAttachmentsEffect(...args); },readEmployeeRequestDetailEvents(id: string, companyId: string) {
            return nativeRecordsReadAll<{
                id: string;
                action: string;
                actor_id: string;
                actor_name: string;
                note: string;
                evidence_json: string;
                request_version: number;
                created_at: number;
            }>(RECORDS_RD_EMPLOYEE_REQUEST_EVENTS, [id, companyId], companyId, database);
        },readEmployeeRequestDetailTeam(...args) { return EmployeeRequestsSupportOwnedFacts(database).readEmployeeRequestDetailTeam(...args); },readEmployeeRequestDetailChildren(id: string, companyId: string) {
            return nativeRecordsReadAll<{
                id: string;
                title: string;
                kind: string;
                state: string;
            }>(RECORDS_RD_EMPLOYEE_REQUEST_CHILDREN, [id, companyId], companyId, database);
        }};}
function application(provided?: SqlDatabase){const database=provided!;return createEmployeeRequestRead({repository:{readReadRequestForOverrideRow:(...args)=>nativeEmployeeRequestReadRepository(database).readReadRequestForOverrideRow(...args),readReadEmployeeRequestRow:(...args)=>nativeEmployeeRequestReadRepository(database).readReadEmployeeRequestRow(...args),readRequestAttachmentsEffect:(...args)=>nativeEmployeeRequestReadRepository(database).readRequestAttachmentsEffect(...args),readEmployeeRequestDetailEvents:(...args)=>nativeEmployeeRequestReadRepository(database).readEmployeeRequestDetailEvents(...args),readEmployeeRequestDetailTeam:(...args)=>nativeEmployeeRequestReadRepository(database).readEmployeeRequestDetailTeam(...args),readEmployeeRequestDetailChildren:(...args)=>nativeEmployeeRequestReadRepository(database).readEmployeeRequestDetailChildren(...args)},resourceRequestRoute: (...args) => fromNative(() => resourceRequestRoute(database, ...args)),spendingStepCandidates: (...args) => fromNative(() => spendingStepCandidates(database, ...args)),departmentStepEligible: (...args) => fromNative(() => departmentStepEligible(database, ...args)),canOverrideStaffStep: (...args) => fromNative(() => canOverrideStaffStep(database, ...args)),inServiceWorkspace: (...args) => inServiceWorkspace(...args),serviceMember: (...args) => fromNative(() => serviceMember(database, ...args)),serviceOwner: (...args) => fromNative(() => serviceOwner(database, ...args)),teamHandlers: (...args) => fromNative(() => teamHandlers(database, ...args))});}
async function fromNative<Result>(run: () => Promise<Result> | Result): Promise<Result> {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof NativeApiError)
            throw new BusinessRuleError(error.status, error.code, error.message);
        throw error;
    }
}
async function invoke<Result>(run: () => Promise<Result>) {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof BusinessRuleError)
            throw new NativeApiError(error.status, error.code, error.message);
        throw error;
    }
}

export async function getEmployeeRequest(db: SqlDatabase, actor: WorkContext, id: string, override = false) { return invoke(() => application(db).getEmployeeRequest(actor, id, override)); }
export async function requestAttachments(db: SqlDatabase, id: string) { return invoke(() => application(db).requestAttachments(id)); }
export async function employeeRequestDetail(db: SqlDatabase, actor: WorkContext, id: string, includeEvidence = true, override = false) { return invoke(() => application(db).employeeRequestDetail(actor, id, includeEvidence, override)); }
export async function employeeRequestUpload(db: SqlDatabase, actor: WorkContext, id: string, purpose?: string) { return invoke(() => application(db).employeeRequestUpload(actor, id, purpose)); }
