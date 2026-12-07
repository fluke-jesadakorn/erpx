import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { planIdentityStatement, PC_PROJECT_CURRENT_AUTHORITY, PC_PROJECT_CURRENT_WORK_AUTHORITY } from './native-control-read-plan';
export function projectStructureSources(db: SqlDatabase) {
    return { async currentProjectAuthority(assignmentId: string, companyId: string, userId: string, role: string, now: number, now2: number) { return planIdentityStatement(db, PC_PROJECT_CURRENT_AUTHORITY, [assignmentId, companyId, userId, role, now, now2]).first(); },
        async currentWorkAuthority(assignmentId: string, companyId: string, userId: string, role: string, now: number, now2: number) { return planIdentityStatement(db, PC_PROJECT_CURRENT_WORK_AUTHORITY, [assignmentId, companyId, userId, role, now, now2]).first(); } };
}
