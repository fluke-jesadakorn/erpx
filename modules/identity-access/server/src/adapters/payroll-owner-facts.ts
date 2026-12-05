import { nativePrepare } from '@erpx/identity-access-server/public/native-identity-write';
import {stagePayrollAdvanceNotification,stagePayrollCorrectionNotification} from "@erpx/collaboration-server/public/native/native-payroll-notification";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {identitySnapshotSources as peoplepayrollSnapshotSources} from '@erpx/people-payroll-server/public/identity-snapshot-sources';
const peoplepayrollSources=peoplepayrollSnapshotSources();
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {PC_PAYROLL_BATCH_REVIEW, PC_PAYROLL_MAPPING_REVIEW, PC_PAYROLL_RUN_REVIEW, planIdentityGuard} from './native-control-read-plan';
export function payrollIdentityFacts(database: SqlDatabase, actor?: WorkContext) {
    return { stageTransitionEngagementEffect3(now: number, user_id: string, companyId: string, person_id: string) { return nativePrepare("w_owner_revoke_engagement").bind(now, user_id, companyId, person_id); },
        async stageRequestPayrollAdvanceEffect3(id:string,companyId:string,id2:string,now:number,companyId2:string,now2:number,userId:string) {if(!actor)throw new Error("PAYROLL_NOTICE_ACTOR_REQUIRED");return stagePayrollAdvanceNotification(database,actor,id,now);},
        readPayrollAdvanceAlertTargetEffect(advanceId: string, companyId: string, userId: string, userId2: string, now: number) {
            return database.prepare(`SELECT a.id ${peoplepayrollSources.payroll_owner_facts_hr_payroll_advances_a_from} ${peoplepayrollSources.payroll_owner_facts_hr_people_p_join} ON p.id=a.person_id
    WHERE a.id=? AND a.company_id=? AND (p.user_id=? OR EXISTS(
      SELECT 1 FROM assignments x WHERE x.company_id=a.company_id AND x.user_id=? AND x.scope_kind='holding' AND x.revoked_at IS NULL
      AND iam_assignment_active(x.id,?) AND iam_role_allows(x.role,x.company_id,'payroll.read')
    )) LIMIT 1`).bind(advanceId, companyId, userId, userId2, now).first<string>("id");
        },
        guard141(key: string, value: "mapping-review", mappingId: string, companyId: string, expectedVersion: number, userId: string) { return planIdentityGuard(database, companyId, key, value, PC_PAYROLL_MAPPING_REVIEW, [mappingId, companyId, expectedVersion, userId]); },
        guard155(key: string, value: "run", runId: string, companyId: string, expectedVersion: number, userId: string) { return planIdentityGuard(database, companyId, key, value, PC_PAYROLL_RUN_REVIEW, [runId, companyId, expectedVersion, userId]); },
        async stageRequestPayrollCorrectionEffect3(id:string,companyId:string,id2:string,now:number,companyId2:string,now2:number,userId:string) {if(!actor)throw new Error("PAYROLL_NOTICE_ACTOR_REQUIRED");return stagePayrollCorrectionNotification(database,actor,id,now);},
        readPayrollCorrectionAlertTargetEffect(userId: string, correctionId: string, companyId: string, now: number) {
            return database.prepare(`SELECT c.run_id ${peoplepayrollSources.payroll_owner_facts_hr_payroll_corrections_c_from} JOIN assignments a ON a.company_id=c.company_id AND a.user_id=?
    WHERE c.id=? AND c.company_id=? AND a.scope_kind='holding' AND a.revoked_at IS NULL AND iam_assignment_active(a.id,?) AND iam_role_allows(a.role,a.company_id,'payroll.read') LIMIT 1`).bind(userId, correctionId, companyId, now).first<string>("run_id");
        },
        guard195(commandId: string, value: "batch-version", batchId: string, companyId: string, expectedVersion: number, userId: string) { return planIdentityGuard(database, companyId, commandId, value, PC_PAYROLL_BATCH_REVIEW, [batchId, companyId, expectedVersion, userId]); } };
}
