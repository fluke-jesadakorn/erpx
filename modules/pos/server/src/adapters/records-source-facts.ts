import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { assignmentReadSql } from '@erpx/identity-access-server/public/record-source-authority';
import { posPackageEnforcementMode } from '@erpx/commercial-server/public/purchase-command-boundary';
import { purchasedCapabilityPredicate, packageClockSql } from '@erpx/commercial-server/public/purchased-capability-sql';

/** Minimal source identifiers, with the same current authority as the record reader. */
export async function readableRecordSourceIds(a: WorkContext) {
    if (!hasPermission(a, "pos.read") || a.departmentId) return { sql: "SELECT NULL::text id WHERE FALSE", bindings: [] as unknown[] };
    const enforced=await posPackageEnforcementMode()==='enforced';
    const clock=enforced?`WITH purchase_clock AS MATERIALIZED (SELECT ${packageClockSql} observed_at) `:'',join=enforced?' CROSS JOIN purchase_clock':'';
    const purchase=enforced?purchasedCapabilityPredicate('s.company_id','pos.sales','history','purchase_clock.observed_at'):'TRUE';
    return { sql: `${clock}SELECT s.id FROM pos_sales s${join} WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND (?::text IS NULL OR NULL::text=?) AND ${purchase} AND ${assignmentReadSql("s", "pos.read").replaceAll("s.department_id", "NULL::text")}`,
        bindings: [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.assignmentId, a.userId, a.role] };
}
