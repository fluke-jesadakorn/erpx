import {rosterCoverageGapSql} from '@erpx/organization-server/adapters/roster-source-scope';
import {nodeTreeCte} from './organization-column-alias-families';
import {nativeOrgAll} from './native-organization-owner-write';
import { platformOwnerProjectionSources as identity_accessPlatformSources } from "@erpx/identity-access-server/public/platform-owner-projection-sources";
import { platformOwnerProjectionSources as people_payrollPlatformSources } from "@erpx/people-payroll-server/public/platform-owner-projection-sources";
import "server-only";
import { type RosterDepartment } from "@erpx/people-payroll-ui/lib/people-roster";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { RosterGap } from '@erpx/people-payroll-server/public/roster-worker-contract';
import { organizationRosterEscalationDepartments } from '@erpx/people-payroll-server/public/organization-authority-people';
export function rosterOrganizationFacts(database: SqlDatabase) {
    return { async readDepartments(fact0: string | null, fact1: string, fact2: string, fact3: string, fact4: string | null, fact5: string | null, fact6: string | null, fact7: boolean, fact8: string | null) {
            return nativeOrgAll<RosterDepartment>(database, fact1, 'roster_read_departments', [fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8]);
        },
        async readRosterGaps(fact0: string, fact1: string, fact2: string, fact3: string, fact4: string, fact5: string, fact6: string, fact7: string) {
            return (await database.prepare(rosterCoverageGapSql('parameters')).bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7).all<RosterGap>()).results;
        },
        async readEscalateRosterCoverage() {
            return (await organizationRosterEscalationDepartments(database)).results;
        },
        async readNotifyManagers(fact0: string, fact1: string, fact2: string, fact3: string, fact4: number, fact5: number, fact6: string | null, fact7: string) {
            return (await database.prepare(`${nodeTreeCte('ancestors', 'id,parent_id', 'n.id,n.parent_id', 'c', 'n.id=c.parent_id')}
    SELECT DISTINCT a.user_id FROM (${identity_accessPlatformSources.assignments}) a WHERE a.company_id=? AND iam_assignment_active(a.id,?) AND iam_principal_active(a.user_id,a.company_id,?) AND iam_role_allows(a.role,a.company_id,'roster.approve')
    AND (a.scope_kind='holding' OR a.scope_kind='branch' AND a.scope_node_id=? OR a.scope_kind='department' AND a.scope_node_id IN (SELECT id FROM ancestors))
    AND NOT EXISTS(SELECT 1 FROM (${people_payrollPlatformSources.hr_people}) p WHERE p.id=ANY(?::text[]) AND iam_same_person(p.user_id,a.user_id,p.company_id))`).bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7).all<{
                user_id: string;
            }>()).results;
        } };
}
