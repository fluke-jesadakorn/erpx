import { nativeBackfillAttachment } from "@erpx/collaboration-server/public/native/native-backfill-attachment";
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeLegalReadAll,LEGAL_RD_BACKFILL_ATTACHMENT_DOCUMENTS,LEGAL_RD_BACKFILL_ATTACHMENT_EXTERNAL} from './native-legal-read';
export function attachmentMigrationlegal(database:SqlDatabase){return {readBackfillSpecializedAttachmentsDocuments(){return nativeLegalReadAll<Record<string,unknown>>(LEGAL_RD_BACKFILL_ATTACHMENT_DOCUMENTS,[],database);},
readBackfillSpecializedAttachmentsExternal(){return nativeLegalReadAll<Record<string,unknown>>(LEGAL_RD_BACKFILL_ATTACHMENT_EXTERNAL,[],database);},
stageBackfillSpecializedAttachmentsEffect11(linkId:string,attachmentId:string,id:string,companyId:string){return nativeBackfillAttachment(database,companyId).legalDocument(linkId,attachmentId,id);},
stageBackfillSpecializedAttachmentsEffect12(linkId:string,attachmentId:string,id:string,companyId:string){return nativeBackfillAttachment(database,companyId).legalExternal(linkId,attachmentId,id);}};}
