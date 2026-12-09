import "server-only";
import { type Filters } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { SupplierBillEvidenceRow } from '@erpx/platform-runtime-server/public/executive/evidence-contract';
import { returnedWithoutReplacement } from './read-tail-r23';
import {nativeProcurementReadAll,PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_BASE,PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_CURSOR,PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY,PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY_CURSOR,PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_RECORD} from './native-procurement-read';
async function supplierBillEvidenceRows(db: SqlDatabase, actor: WorkContext, filters: Filters, query: string, cursor?: {
    invoiceDate: string;
    id: string;
}, limit = 25, recordId?: string) {
    const scoped = supplierBillConditions(actor, filters, query, cursor, recordId);
    const kind = recordId ? PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_RECORD : query ? (cursor ? PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY_CURSOR : PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY) : cursor ? PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_CURSOR : PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_BASE;
    return (await nativeProcurementReadAll<SupplierBillEvidenceRow>(kind, [...scoped.values, recordId ? 1 : limit + 1], db)).results;
}
function supplierBillConditions(actor: WorkContext, filters: Filters, query: string, cursor?: {
    invoiceDate: string;
    id: string;
}, recordId?: string) {
    const conditions = [
        "latest.company_id=?",
        "(?::text IS NULL OR latest.branch_id=?)",
        "(?::text IS NULL OR latest.department_id=?)",
        "latest.invoice_date BETWEEN ? AND ?",
        "latest.currency=?",
        `((latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))
      OR ${returnedWithoutReplacement("latest")})`,
    ];
    const values: unknown[] = [actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId, filters.from, filters.to, filters.currency];
    if (query) {
        conditions.push("position(lower(?) in lower(latest.reference))>0");
        values.push(query);
    }
    if (cursor) {
        conditions.push("(latest.invoice_date,latest.id)<(?,?)");
        values.push(cursor.invoiceDate, cursor.id);
    }
    if (recordId) {
        conditions.push("latest.id=?");
        values.push(recordId);
    }
    return { conditions, values };
}
export function executiveMainEvidenceSources(db: SqlDatabase) { return { async factsSearchSupplierBillEvidence(actor: WorkContext, input: {
        filters: {
            from: string;
            to: string;
            currency: string;
        };
        query: string;
        limit: number;
        metric: "invoice-match-exceptions";
        cursor?: string | undefined;
    }, cursor: {
        invoiceDate: string;
        id: string;
    } | null): Promise<{
        rows: SupplierBillEvidenceRow[];
    }> { const rows = await supplierBillEvidenceRows(db, actor, input.filters, input.query, cursor ?? undefined, input.limit); return { rows }; }, async factsReadSupplierBillEvidence(actor: WorkContext, filters: {
        from: string;
        to: string;
        currency: string;
    }, recordId: string): Promise<{
        latest: SupplierBillEvidenceRow;
    }> { const [latest] = await supplierBillEvidenceRows(db, actor, filters, "", undefined, 1, recordId); return { latest }; } }; }
