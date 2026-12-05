import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeFirst } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_SAME_PERSON_PROBE, planIdentityControlRead } from "./native-control-read-plan";
export function peopleEvaluationIdentityAccessFacts(database: SqlDatabase) {
    return { async readTransitionEvaluationAssessmentEffect(userId: string, created_by: string, companyId: string) { return executeNativeFirst<boolean>(database, await planIdentityControlRead(PC_SAME_PERSON_PROBE, [userId, created_by, companyId]), "same"); },
        async readTransitionEvaluationAssessmentEffect2(userId: string, reviewed_by: string, companyId: string) { return executeNativeFirst<boolean>(database, await planIdentityControlRead(PC_SAME_PERSON_PROBE, [userId, reviewed_by, companyId]), "same"); },
        async readApproveEvaluationCompensationEffect(userId: string, created_by: unknown, companyId: string) { return executeNativeFirst<boolean>(database, await planIdentityControlRead(PC_SAME_PERSON_PROBE, [userId, created_by as string, companyId]), "same"); } };
}
