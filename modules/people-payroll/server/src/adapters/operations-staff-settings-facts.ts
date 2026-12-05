import { PP_RD22_ENGAGEMENT_VERSION_GUARD } from './pp-read-tail-r22-sources';
import { ppRd25ByIdCompany } from './pp-read-tail-r25-sources';
import {peoplePayrollFinalOwnerProjections as organizationFinalOwnerProjections} from "@erpx/organization-server/public/people-payroll-final-owner-projections";
import { nativePeopleBatchC } from '@erpx/collaboration-server/public/native/native-people-batch-c';
const organizationFinalSources=organizationFinalOwnerProjections();
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
export function StaffSettingsPeoplePayrollFacts(database: SqlDatabase) {
    return { readStaffSettingsLevelspeopledepartmentscanManage(companyId: string) {
            return database.prepare(`SELECT n.id,n.display_name,n.branch_id,h.person_id,h.version,COALESCE(p.legal_name,'Not configured') head_name ${organizationFinalSources.operations_staff_settings_facts_organization_nodes_n_from} LEFT ${organizationFinalSources.operations_staff_settings_facts_department_heads_h_join} ON h.department_id=n.id AND h.company_id=n.company_id LEFT JOIN hr_people p ON p.id=h.person_id WHERE n.company_id=? AND n.kind='department' AND n.status='active' ORDER BY n.display_name`)
                .bind(companyId)
                .all<{
                id: string;
                display_name: string;
                branch_id: string | null;
                person_id: string | null;
                version: number | null;
                head_name: string;
            }>();
        },
        readSaveLevelEffect(id: string, id2: string) { return database.prepare(`SELECT 1 FROM hr_engagements WHERE level_id=? AND status='active' UNION ALL SELECT 1 ${organizationFinalSources.operations_staff_settings_facts_organization_positions_from} WHERE level_id=? AND active=1 LIMIT 1`).bind(id, id2).first(); },
        readAssignLevelEngagement(id: string, companyId: string) {
            return database.prepare(ppRd25ByIdCompany('hr_engagements'))
                .bind(id, companyId)
                .first<{
                person_id: string;
                position_id: string | null;
                manager_person_id: string | null;
                status: string;
                level_id: string | null;
                start_date: string;
                currency: string;
                branch_id: string | null;
                department_id: string | null;
            }>();
        },
        guard11(key: string, value: "engagement-version", id: string, companyId: string, expectedVersion: number) {
            return assertion(database, key, value, PP_RD22_ENGAGEMENT_VERSION_GUARD, [id, companyId, expectedVersion]);
        },
        stageAssignLevelEffect(levelId: string, now: number, id: string, companyId: string) {
            return nativePeopleBatchC(database).assignLevel({ companyId, levelId, now, id });
        } };
}
