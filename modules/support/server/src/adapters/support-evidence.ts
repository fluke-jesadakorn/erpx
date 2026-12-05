import "server-only";
import { readSourceRecord, visibleSourceRecord, sourceRecordGuards } from "@erpx/records-server/public/source-record-policy";
import { nativeSupportReadAll, nativeSupportReadFirst, nativeSupportGuard, SUPPORT_GD_EVIDENCE_MANAGER, SUPPORT_GD_EVIDENCE_OWNER, SUPPORT_RD_EVIDENCE_ELIGIBILITY, SUPPORT_RD_EVIDENCE_ITEMS } from "@erpx/support-server/adapters/native-support-read";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { Row } from "@erpx/commerce-server/public/commerce";
import { getSupportTicket } from "@erpx/support-server/adapters/support";
import { attachmentsV2ReadOnly } from "@erpx/files-server/public/attachments/feature";
import { nativeSupportRuntime } from "@erpx/support-server/adapters/command-runtime";
import { nativeSupportReadRuntime } from "@erpx/support-server/adapters/read-runtime";
import { createNativeSupportTicketRead } from "@erpx/support-server/public/support-ticket-read";
import { createSupportEvidence, createSupportEvidenceGuard } from "@erpx/support-server/application/support-evidence";
const nativeTicketRead = createNativeSupportTicketRead({ read: readSourceRecord, visible: visibleSourceRecord, guards: sourceRecordGuards });
const eligible = async (runtime: { database: () => Promise<SqlDatabase> }, a: WorkContext, id: string) => Boolean(await nativeSupportReadFirst(SUPPORT_RD_EVIDENCE_ELIGIBILITY, [id, a.userId], await runtime.database()));

/**
 * Read-only Support case policy for Files-side staging. The native Support
 * evidence command remains the only binder/revoker; this guard lets the Files
 * policy reject a ticket whose status, version, ownership or current
 * employment no longer permits evidence changes before any draft is written.
 */
export async function supportEvidenceGuard(db: SqlDatabase, a: WorkContext, id: string, expectedVersion: number, key: string) {
    const runtime = nativeSupportReadRuntime(a, db);
    const guard = createSupportEvidenceGuard({
        ...runtime,
        ticket: nativeTicketRead.getSupportTicket,
        eligible: async (a, id) => eligible(runtime, a, id),
        guard: async (a, id, expectedVersion, key, manager) => { const write = await runtime.database(); return { native: [await nativeSupportGuard(manager ? SUPPORT_GD_EVIDENCE_MANAGER : SUPPORT_GD_EVIDENCE_OWNER, key, 'support-evidence', [id, a.companyId, expectedVersion, a.branchId, a.branchId, a.departmentId, a.departmentId, a.userId], write)] }; },
    });
    return guard(a, id, expectedVersion, key);
}

export async function supportEvidence(a: WorkContext, id: string) {
    const runtime = nativeSupportRuntime(a), access = await runtime.requirePurchase("support.evidence");
    const data = await createSupportEvidence({ ticket: getSupportTicket, readOnly: attachmentsV2ReadOnly, items: async (id) => {
            const write = await runtime.database();
            return (await nativeSupportReadAll<Row>(SUPPORT_RD_EVIDENCE_ITEMS, [id], write)).results;
        }, eligible: async (a, id) => eligible(runtime, a, id) })(a, id); return { ...data, canChange: data.canChange && access.settleExisting, canShare: data.canShare && access.settleExisting };
}
