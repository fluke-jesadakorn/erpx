import { platformOwnerProjectionSources as people_payrollPlatformSources } from "@erpx/people-payroll-server/public/platform-owner-projection-sources";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {activeLevelAbsent} from './organization-column-alias-families-r30';
import {organizationActiveLevelEngagementGuard, organizationPayrollPeopleRows} from '@erpx/people-payroll-server/public/organization-authority-people';
export function payrollOrganizationFacts(database: SqlDatabase) {
    return { readListPeopleRows(companyId: string, branchId: string | null, branchId2: string | null, departmentId: string | null, departmentId2: string | null, value: string | null, value2: string | null, value3: string | null, value4: string | null, value5: string | null) {
            return organizationPayrollPeopleRows(database, companyId, branchId, branchId2, departmentId, departmentId2, value, value2, value3, value4, value5);
        },
        readAssignPayGroupMissing(engagementId: string, companyId: string) { return database.prepare(activeLevelAbsent(people_payrollPlatformSources.hr_engagements, `e.id=? AND e.company_id=? AND e.status='active' AND (l.id IS NULL OR l.active!=1)`)).bind(engagementId, companyId).first(); },
        guard36(key: string, value: "active-level", engagementId: string) { return organizationActiveLevelEngagementGuard(key, engagementId); },
        guard47(key: string, value: "active-level", engagementId: string) { return assertion(database, key, value, `EXISTS(SELECT 1 FROM (${people_payrollPlatformSources.hr_engagements}) e JOIN staff_levels l ON l.id=e.level_id AND l.company_id=e.company_id WHERE e.id=? AND l.active=1)`, [engagementId]); } };
}
