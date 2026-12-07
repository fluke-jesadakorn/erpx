import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {planIdentityStatement,PC_DIRECTORY_ASSIGNMENT_FACTS} from "./native-control-read-plan";
export function peopleDirectoryAssignmentFacts(database: SqlDatabase) {
    return { readDirectoryFacts1(assignmentId: string, userId: string, role: string, companyId: string, assignmentScope: WorkContext["assignmentScope"], now: number, now2: number) {
            return planIdentityStatement(database,PC_DIRECTORY_ASSIGNMENT_FACTS,[assignmentId, userId, role, companyId, assignmentScope, now, now2]).first();
        } };
}
