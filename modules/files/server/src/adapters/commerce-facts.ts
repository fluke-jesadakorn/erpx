import { COMMERCE_DELIVERY_GUARD_SQL } from "./commerce-delivery-dedupe-sql";
import { ATTACHMENT_ID_AND_HEAD_SQL } from "./read-tail-r43-source-sql";
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {nativeFilesReadAll,nativeFilesRead} from "./native-files-command";
import type { Row } from "@erpx/commerce-server/public/commerce-contracts";
export function CommerceFilesFacts(db: SqlDatabase) {
    return {
        readAttachments1: (facts: {
            id: string;
        }) => nativeFilesReadAll<Row>('RD_FILES_COMMERCE_DELIVERY_ROWS', [facts.id], db),
        readAttachments2: (facts: {
            attachmentId: string;
            id: string;
        }) => nativeFilesRead<Record<string,unknown>>('RD_FILES_COMMERCE_DELIVERY_EXISTS', [facts.attachmentId, facts.id], db),
        readAttachmentSets1: (facts: {
            companyId: string;
            invoiceId: string;
            expectedVersion: number;
            paymentSlipId: string;
        }) => nativeFilesRead<{ id: string }>('RD_FILES_COMMERCE_DRAFT_SET', [facts.companyId, facts.invoiceId, facts.expectedVersion, facts.paymentSlipId], db, facts.companyId),
        guardRule23: (facts: {
            key: string;
            guardId: string;
            values: string[];
        }) => assertion(db, facts.key, facts.guardId, `EXISTS(SELECT 1 ${ATTACHMENT_ID_AND_HEAD_SQL}${COMMERCE_DELIVERY_GUARD_SQL})`, facts.values),
        guardRule32: (facts: {
            key: string;
            guardId: string;
            values: (string | null)[];
        }) => assertion(db, facts.key, facts.guardId, "EXISTS(SELECT 1 FROM attachments WHERE id=? AND owner_type='invoice_payment' AND owner_id=? AND revoked_at IS NULL AND media_type IN ('image/jpeg','image/png','image/webp','application/pdf'))", facts.values)
    };
}
