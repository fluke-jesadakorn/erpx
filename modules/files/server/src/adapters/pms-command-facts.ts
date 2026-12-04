import "server-only";
import {nativeFilesRead} from './native-files-command';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { attachmentSetPurposeSql } from "./read-tail-dedupe-sql";
import { PUBLICATION_ID_PREFIX_SQL } from "./read-tail-r29-source-sql";
export function pmsFilesFacts(db: SqlDatabase) {
    return {
        readAttachmentSets: (facts: {
            companyId: string;
            attachmentSetIds: readonly string[];
        }) => db.prepare(attachmentSetPurposeSql(facts.attachmentSetIds.map(() => "?").join(","))).bind(facts.companyId, ...facts.attachmentSetIds).all<{
            id: string;
            purpose_key: string;
            component_kind: string;
            component_ref: string | null;
        }>(),
        readAttachmentPublications: (facts: {
            publicationId: string;
            companyId: string;
            targetType: string;
            targetId: string;
        }) => nativeFilesRead<Record<string,unknown>>('RD_FILES_PMS_APPROVED_PUBLICATION',[facts.publicationId, facts.companyId, facts.targetType, facts.targetId],db,facts.companyId)
    };
}
