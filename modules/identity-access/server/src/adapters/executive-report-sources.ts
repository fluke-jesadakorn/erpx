import {identitySnapshotSources as organizationSnapshotSources} from '@erpx/organization-server/public/identity-snapshot-sources';
import {identitySnapshotSources as peoplepayrollSnapshotSources} from '@erpx/people-payroll-server/public/identity-snapshot-sources';
const organizationSources=organizationSnapshotSources();
const peoplepayrollSources=peoplepayrollSnapshotSources();
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import { type PreviewAssignmentRow } from '@erpx/platform-runtime-server/public/executive/report-contract';
import { executeNativeAll, executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_EXEC_ACTIVE_CONTEXT_ASSIGNMENTS_JSON, PC_EXEC_RECIPIENT_ACTIVE_CONTEXTS, PC_EXEC_RECIPIENT_CONTEXT, PC_EXEC_RECIPIENT_PREVIEW_ASSIGNMENTS, planIdentityControlRead } from './native-control-read-plan';
import {iamMemberVersionProbeSql} from './read-tail-family-r34';
import {scopeBranchExistsSql} from './read-tail-family-r35';
const targetGuard = `EXISTS(SELECT 1 FROM assignments g ${organizationSources.executive_report_sources_organization_nodes_c_join} ON c.id=g.company_id AND c.kind='company' AND c.status='active'
    ${peoplepayrollSources.executive_report_sources_hr_people_p_join} ON p.company_id=g.company_id AND p.user_id=g.user_id
    ${peoplepayrollSources.executive_report_sources_hr_engagements_e_join} ON e.company_id=p.company_id AND e.person_id=p.id ${organizationSources.executive_report_sources_staff_levels_l_join} ON l.company_id=e.company_id AND l.id=e.level_id
    WHERE g.id=? AND g.company_id=? AND g.user_id=? AND g.role=? AND g.version=? AND g.scope_kind=? AND g.scope_node_id IS NOT DISTINCT FROM ?
      AND g.revoked_at IS NULL AND g.valid_from<=? AND g.valid_until>? AND iam_assignment_active(g.id,?) AND iam_principal_active(g.user_id,g.company_id,?)
      AND (g.scope_kind='holding' OR EXISTS(SELECT 1 ${organizationSources.executive_report_sources_organization_nodes_n_from} WHERE n.id=g.scope_node_id AND n.company_id=g.company_id AND n.status='active'
        AND (n.branch_id IS NULL OR EXISTS(${scopeBranchExistsSql(organizationSources.executive_report_sources_organization_nodes_b_from,'g')}))))
      AND l.active=1 AND l.level_number IN (1,2) AND e.status='active' AND e.start_date<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')
      AND (e.end_date IS NULL OR e.end_date>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))
      AND COALESCE((${iamMemberVersionProbeSql('report')}),0)=?
      AND EXISTS(SELECT 1 FROM iam_roles r JOIN iam_role_revisions rv ON rv.company_id=r.company_id AND rv.role_id=r.id AND rv.revision=r.published_revision
        WHERE r.id=g.role AND r.company_id IN ('*',g.company_id) AND r.status='active' AND r.published_revision=? AND rv.scopes_json @> jsonb_build_array(?::text)
          AND rv.permissions_json @> '["executive.access","executive.report.create","executive.report.edit","executive.report.share"]'::jsonb))`;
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
        }, guard33(key: string, value: "transfer-target", id: string, companyId: string, userId: string, role: string, value2: number, assignmentScope: import("@erpx/identity-access-server/public/authorization").AssignmentScopeKind, scopeNodeId: string | null, now: number, now2: number, now3: number, now4: number, value3: number, value4: number, assignmentScope2: import("@erpx/identity-access-server/public/authorization").AssignmentScopeKind) { return assertion(database, key, value, targetGuard, [id, companyId, userId, role, value2, assignmentScope, scopeNodeId, now, now2, now3, now4, value3, value4, assignmentScope2]); } };
}
