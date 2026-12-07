import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {planIdentityGuard,PC_STAFF_TASK_CONFIGURE_GUARD} from "./native-control-read-plan";
export function StaffTasksIdentityAccessFacts(database: SqlDatabase) {
    return { guard11(key: string, value: "task-configure", id: string, companyId: string, userId: string, userId2: string) {
            return planIdentityGuard(database, companyId, key, value, PC_STAFF_TASK_CONFIGURE_GUARD, [id, companyId, userId, userId2]);
        } };
}
