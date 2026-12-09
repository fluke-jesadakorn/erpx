import {identitySnapshotSources as organizationSnapshotSources} from '@erpx/organization-server/public/identity-snapshot-sources';
import {identitySnapshotSources as peoplepayrollSnapshotSources} from '@erpx/people-payroll-server/public/identity-snapshot-sources';
const organizationSources=organizationSnapshotSources();
const peoplepayrollSources=peoplepayrollSnapshotSources();
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { type PreviewAssignmentRow } from '@erpx/platform-runtime-server/public/executive/report-contract';
import { executeNativeAll, executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_EXEC_ACTIVE_CONTEXT_ASSIGNMENTS_JSON, PC_EXEC_RECIPIENT_ACTIVE_CONTEXTS, PC_EXEC_RECIPIENT_CONTEXT, PC_EXEC_RECIPIENT_PREVIEW_ASSIGNMENTS, PC_EXEC_REPORT_TARGET_GUARD, planIdentityAssertion, planIdentityControlRead } from './native-control-read-plan';

export function executiveReportSources(database: SqlDatabase) {
    return { async readRecipientPreviewAssignmentsRows(companyId: string, recipientId: string, now: number, now2: number, now3: number, now4: number) {
            return executeNativeAll<PreviewAssignmentRow>(database, await planIdentityControlRead(PC_EXEC_RECIPIENT_PREVIEW_ASSIGNMENTS, [companyId, recipientId, now, now2, now3, now4]));
        }, async readRecipientPreviewAssignmentsCurrentRows(companyId: string, recipientId: string, now: number) {
            return executeNativeAll<{ assignment_id: string }>(database, await planIdentityControlRead(PC_EXEC_RECIPIENT_ACTIVE_CONTEXTS, [companyId, recipientId, now]));
        }, async readRecipientPreviewContextActiveContext(companyId: string, recipientId: string, assignmentId: string, now: number) {
            return executeNativeFirst<{ session_id: string; revision: number; assignment_version: number }>(database, await planIdentityControlRead(PC_EXEC_RECIPIENT_CONTEXT, [companyId, recipientId, assignmentId, now]));
        }, async readOwnershipCandidatesActiveContexts(companyId: string, now: number, value: string[], rows: (PreviewAssignmentRow & {
            user_id: string;
            legal_name: string;
        })[]) {
            return executeNativeAll<{
                assignment_id: string;
            }>(database, await planIdentityControlRead(PC_EXEC_ACTIVE_CONTEXT_ASSIGNMENTS_JSON, [companyId, now, JSON.stringify(value)]));
        }, guard33(key: string, value: "transfer-target", id: string, companyId: string, userId: string, role: string, value2: number, assignmentScope: import("@erpx/identity-access-server/public/authorization").AssignmentScopeKind, scopeNodeId: string | null, now: number, now2: number, now3: number, now4: number, value3: number, value4: number, assignmentScope2: import("@erpx/identity-access-server/public/authorization").AssignmentScopeKind) { return planIdentityAssertion(database, key, value, PC_EXEC_REPORT_TARGET_GUARD, [id, companyId, userId, role, value2, assignmentScope, scopeNodeId, now, now2, now3, now4, value3, value4, assignmentScope2]); } };
}
