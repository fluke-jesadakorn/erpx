import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeFirst } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_ATTACHMENT_ASSIGNMENT_SHARE, PC_ATTACHMENT_WORKSPACE_LOCK, planIdentityControlRead } from "./native-control-read-plan";
export function attachmentServiceIdentityAccessFacts(db: SqlDatabase) {
    return { readActiveWorkContexts2: async (facts: {
            sessionId: string;
            companyId: string;
        }) => await executeNativeFirst<{
                assignment_id: string | null;
                assignment_version: number | null;
                revision: number;
                expires_at: number;
                user_id: string;
            }>(db, await planIdentityControlRead(PC_ATTACHMENT_WORKSPACE_LOCK, [facts.sessionId, facts.companyId])),
        readAssignments3: async (facts: {
            assignmentId: string;
            assignmentVersion: number;
            userId: string;
            role: string;
            companyId: string;
            branchId: string | null;
            departmentId: string | null;
        }) => await executeNativeFirst<{
                id: string;
            }>(db, await planIdentityControlRead(PC_ATTACHMENT_ASSIGNMENT_SHARE, [facts.assignmentId, facts.assignmentVersion, facts.userId, facts.role, facts.companyId, facts.branchId, facts.departmentId])) };
}
