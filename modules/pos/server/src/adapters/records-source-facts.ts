import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { assignmentReadSql } from '@erpx/identity-access-server/public/record-source-authority';
import type { SourceRow, AuthorizedSourceRecord } from '@erpx/records-server/public/source-record-contract';
import { posPackageEnforcementMode, readPurchasedAccess } from '@erpx/commercial-server/public/purchase-command-boundary';
import { purchasedCapabilityPredicate, packageClockSql } from '@erpx/commercial-server/public/purchased-capability-sql';
import {nativePosRecordSourceSaleGuard, nativePosRecordSourceSaleLock, nativePosRecordSourceSaleReadStatement} from './native-pos-core-statement';
type Kind = 'pos_sale';
export function ownedRecordSource(database: SqlDatabase) {
    return { async read(a: WorkContext, kind: Kind, id: string) { if(!(await readPurchasedAccess(database,await posPackageEnforcementMode(),{companyId:a.companyId,capability:'pos.sales'})).history)return null; void kind; return nativePosRecordSourceSaleReadStatement<SourceRow>(database, a.companyId, { id, company: a.companyId, branch: a.branchId, branch2: a.branchId, department: a.departmentId, department2: a.departmentId, assignmentId: a.assignmentId, userId: a.userId, role: a.role }); }, async guards(a: WorkContext, key: string, source: AuthorizedSourceRecord & {
            kind: Kind;
        }, step: string) { return [await nativePosRecordSourceSaleLock(database, a.companyId, source.id), nativePosRecordSourceSaleGuard(database, a.companyId, key, step, { id: source.id, company: a.companyId, version: source.version, branch: a.branchId, branch2: a.branchId, department: a.departmentId, department2: a.departmentId, assignmentId: a.assignmentId, userId: a.userId, role: a.role })]; } };
}

/** Minimal source identifiers, with the same current authority as the record reader. */
export async function readableRecordSourceIds(a: WorkContext) {
    if (!hasPermission(a, "pos.read") || a.departmentId) return { sql: "SELECT NULL::text id WHERE FALSE", bindings: [] as unknown[] };
    const enforced=await posPackageEnforcementMode()==='enforced';
    const clock=enforced?`WITH purchase_clock AS MATERIALIZED (SELECT ${packageClockSql} observed_at) `:'',join=enforced?' CROSS JOIN purchase_clock':'';
    const purchase=enforced?purchasedCapabilityPredicate('s.company_id','pos.sales','history','purchase_clock.observed_at'):'TRUE';
    return { sql: `${clock}SELECT s.id FROM pos_sales s${join} WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND (?::text IS NULL OR NULL::text=?) AND ${purchase} AND ${assignmentReadSql("s", "pos.read").replaceAll("s.department_id", "NULL::text")}`,
        bindings: [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.assignmentId, a.userId, a.role] };
}
