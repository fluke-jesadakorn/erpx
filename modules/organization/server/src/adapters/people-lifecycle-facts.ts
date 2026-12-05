import { platformOwnerProjectionSources as people_payrollPlatformSources } from "@erpx/people-payroll-server/public/platform-owner-projection-sources";
import "server-only";
import type { PoolClient } from "pg";
import { type PeopleLifecycleData } from "@erpx/people-payroll-ui/lib/people-lifecycle";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { type LifecyclePositionFact } from '@erpx/people-payroll-server/public/people-lifecycle-contract';
import { transactionDatabase } from '@erpx/platform-runtime-server/public/runtime/postgres';
import { nativeOrgAll, nativeOrgExecute, nativeOrgLock, nativeOrgOne } from './native-organization-owner-write';
import { maxVersionSubquery } from './organization-column-alias-families-r29';
import { positionPackageProjectionSql } from './organization-read-tail-sources-r61';
export function peopleLifecycleOrganizationFacts(database: SqlDatabase, client?: PoolClient) {
    return { readPeopleLifecycleDataPositions(companyId: string) {
            return database.prepare(positionPackageProjectionSql(`,p.requirements,p.branch_id,p.department_id,p.level_id,p.active,b.package_id,b.revision package_revision FROM organization_positions p LEFT JOIN (${people_payrollPlatformSources.people_position_packages}) b ON b.company_id=p.company_id AND b.position_id=p.id WHERE p.company_id=? ORDER BY p.title,p.id`))
                .bind(companyId)
                .all<PeopleLifecycleData["positions"][number]>();
        },
        readPeopleLifecycleDataNodes(companyId: string) {
            return nativeOrgAll<{
                id: string;
                name: string;
                kind: string;
            }>(database, companyId, 'people_lifecycle_data_nodes', [companyId]).then(results => ({ results }));
        },
        readPackageImpactPositions(companyId: string, id: string) {
            return database.prepare(positionPackageProjectionSql(` FROM (${people_payrollPlatformSources.people_position_packages}) b JOIN organization_positions p ON p.id=b.position_id AND p.company_id=b.company_id WHERE b.company_id=? AND b.package_id=? ORDER BY p.id`))
                .bind(companyId, id)
                .all<{
                id: string;
                title: string;
                version: number;
            }>();
        },
        readPreviewLifecyclePosition(companyId: string, positionId: string) {
            return database.prepare(`SELECT p.*,b.package_id,b.revision FROM organization_positions p LEFT JOIN (${people_payrollPlatformSources.people_position_packages}) b ON b.position_id=p.id AND b.company_id=p.company_id WHERE p.company_id=? AND p.id=? AND p.active=1`)
                .bind(companyId, positionId)
                .first<{
                id: string;
                branch_id: string | null;
                department_id: string | null;
                level_id: string;
                package_id: string | null;
                revision: number | null;
            }>();
        },
        readPreviewLifecycleRecommendedPay(companyId: string, id: string, branchId: string | null, branchId2: string | null, departmentId: string | null, departmentId2: string | null) { return nativeOrgOne<{
            currency: string;
            monthly_amount_minor: number;
        }>(database, companyId, 'lifecycle_read_recommended_pay', [companyId, id, branchId, branchId2, departmentId, departmentId2]); },
        readPreviewLifecycleRecommendedLeave(companyId: string, level_id: string) {
            return database.prepare(`SELECT l.name level_name,max(CASE WHEN t.code='annual' THEN r.grant_units END) annual_days,max(CASE WHEN t.code='sick' THEN r.grant_units END) sick_days
    FROM level_leave_defaults d JOIN staff_levels l ON l.id=d.level_id JOIN (${people_payrollPlatformSources.leave_policy_rules}) r ON r.policy_version_id=d.policy_version_id JOIN (${people_payrollPlatformSources.leave_types}) t ON t.id=r.leave_type_id
    WHERE d.company_id=? AND d.level_id=? AND d.version=${maxVersionSubquery('level_leave_defaults','level_id')} GROUP BY l.name`)
                .bind(companyId, level_id).first<{
                level_name: string;
                annual_days: number;
                sick_days: number;
            }>();
        },
        readSaveLifecyclePosition(companyId: string, positionId: string) {
            return nativeOrgOne<{
                level_id: string;
                branch_id: string | null;
                department_id: string | null;
            }>(database, companyId, 'lifecycle_read_save_position', [companyId, positionId]);
        },
        readCreateRehireEngagementPosition(companyId: string, positionId: string) {
            return nativeOrgOne<{
                branch_id: string | null;
                department_id: string | null;
                level_id: string;
                title: string;
            }>(database, companyId, 'lifecycle_read_rehire_position', [companyId, positionId]);
        },
        applyValidatePackageEffect2(companyId: unknown, scopeNodeId: unknown, scopeKind: unknown) { return nativeOrgAll<Record<string,unknown>>(transactionDatabase(client!), String(companyId), 'lifecycle_guard_node_active', [companyId, scopeNodeId, scopeKind]).then(rows=>({rows,rowCount:rows.length})); },
        readBindPositionPackageposition(companyId: unknown, positionId: unknown) { return nativeOrgLock(transactionDatabase(client!), String(companyId), 'org_lock_lifecycle_position_row', [companyId, positionId]).then(statement=>statement.all<LifecyclePositionFact>()).then(result=>({rows:result.results,rowCount:result.results.length})); },
        async applyBindPositionPackageEffect2(companyId: unknown, id: unknown) { const key=`lifecycle-position-version:${String(companyId)}:${String(id)}`;const result=await nativeOrgExecute(String(companyId),'lifecycle_position_version_step',[companyId,id],key);return { results: [], success: true, meta: { changes: result.rows, duration: 0 } }; } };
}
