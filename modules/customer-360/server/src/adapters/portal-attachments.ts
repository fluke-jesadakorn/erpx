import "server-only";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { FileStore, SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { readCustomerPortalBindingScope } from "@erpx/customer-authority-server/public/portal-access";
import { customerPortalFileTarget, customerPortalSharedFileRows, customerPortalPreviewRow, recordCustomerPortalFileAccess } from "@erpx/files-server/public/customer-portal-files";
import {withCustomerPortalSharedPreviewRead} from '@erpx/customer-360-server/adapters/shared-preview-read';
import { createCustomerPortalAttachmentApplication } from "@erpx/customer-360-server/application/portal-attachments";
import type { CustomerPortalSessionActor } from "@erpx/customer-360-server/application/portal-session";

function portalAttachmentApplication(db: SqlDatabase, files?: FileStore) {
  return createCustomerPortalAttachmentApplication({ clock: { now: () => Date.now() }, identifiers: { next: () => crypto.randomUUID() }, error: (status, code, message) => new ApiError(status, code, message), files: { get: key => { if (!files) throw new Error("CUSTOMER_PORTAL_FILE_STORE_REQUIRED"); return files.get(key); } }, repository: {
    binding: (actor, id, now) => readCustomerPortalBindingScope(db, actor, id, now),
    target: (kind, id) => customerPortalFileTarget(db, kind, id),
    sharedFiles: (actor, ids, now) => customerPortalSharedFileRows(db, actor, ids, now),
    preview: (actor, id, now) => customerPortalPreviewRow(db, actor, id, now),
    access: event => recordCustomerPortalFileAccess(db, event),
  } });
}
export function customerPortalBindingScope(db: SqlDatabase, actor: Pick<CustomerPortalSessionActor, "userId" | "email">, bindingId: string) { return portalAttachmentApplication(db).customerPortalBindingScope(actor, bindingId); }
export function customerPortalSharedFiles(db: SqlDatabase, actor: Pick<CustomerPortalSessionActor, "userId" | "email">, ids: string[]) { return portalAttachmentApplication(db).customerPortalSharedFiles(actor, ids); }
export function customerPortalSharedPreview(db: SqlDatabase, files: FileStore, actor: Pick<CustomerPortalSessionActor, "userId" | "email">, id: string,assertRequestAuthority?:()=>Promise<void>) { return withCustomerPortalSharedPreviewRead(db,actor,id,tx=>portalAttachmentApplication(tx,files).customerPortalSharedPreview(actor,id),assertRequestAuthority); }
