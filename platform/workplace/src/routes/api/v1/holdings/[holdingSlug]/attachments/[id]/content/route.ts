import type { RouteContext } from "@erpx/platform-contracts/next-routes";
import {appAttachmentSources} from "@erpx/files-server/public/app-attachment-sources";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources } from "../../../../../../../../../../runtime/server/src/public/runtime";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { attachmentContent } from "@erpx/files-server/public/attachments/service";
import {
  createNativeAttachmentReadClient,
  nativeAttachmentReadConfiguration,
  NativeMessagingLinkContentError,
  NativeSupplierBillLinkContentError,
} from "@erpx/files-server/public/native-attachments";

function ownerUnavailable() {
  return new ApiError(503, "ATTACHMENT_OWNER_UNAVAILABLE", "File evidence ownership is unavailable.");
}

export async function GET(
  request: Request,
  context: RouteContext<"/api/v1/holdings/[holdingSlug]/attachments/[id]/content">,
) {
  try {
    const { holdingSlug, id } = await context.params;
    const actor = await requireWorkContext(holdingSlug);
    const { write, files } = await holdingResources(actor.holdingId);
    const canonicalLinks=await appAttachmentSources(write).canonicalLinks(id,actor.companyId);
    if(canonicalLinks.length){
      const search = new URL(request.url).searchParams;
      const preview = search.has("page") || search.get("variant") === "preview";
      const variant = preview ? "preview" : "original";
      let denial:unknown;
      for(const link of canonicalLinks)try{
        const messaging = link.target_type === "messaging_room";
        if (messaging || link.target_type === "supplier_bill") {
          const raw = process.env.ERPX_NATIVE_ATTACHMENT_COMMAND_CONFIG ?? process.env.ERPX_NATIVE_FILES_CONFIG;
          if (!raw) throw ownerUnavailable();
          if (!actor.authority || !actor.iam)
            throw new ApiError(409, "WORK_CONTEXT_CHANGED", "Your work role changed. Reload and review before retrying.");
          const rendered = { ...actor, holdingId: String(actor.holdingId), authority: actor.authority, iam: actor.iam };
          let native: Response | null;
          try {
            const client = createNativeAttachmentReadClient(nativeAttachmentReadConfiguration(raw));
            const readNative = messaging ? client.messagingLinkContent : client.supplierBillLinkContent;
            native = await readNative(request.headers, rendered, holdingSlug, link.id, variant, id);
          } catch (error) {
            if ((error instanceof NativeSupplierBillLinkContentError ||
                 error instanceof NativeMessagingLinkContentError) && error.status !== undefined)
              throw new ApiError(error.status, error.code, error.message);
            throw ownerUnavailable();
          }
          if (!native)
            throw messaging
              ? new ApiError(409, "MESSAGING_FILE_READ_CHANGED", "The original private conversation file route changed.")
              : new ApiError(409, "SUPPLIER_BILL_FILE_READ_CHANGED", "The private file routing changed while it was being read.");
          const headers = new Headers(native.headers);
          if (preview) {
            const disposition = headers.get("Content-Disposition");
            const prefix = "inline; filename*=UTF-8''";
            if (!disposition?.startsWith(`${prefix}preview-`)) throw ownerUnavailable();
            headers.set("Content-Disposition", prefix + disposition.slice(prefix.length + "preview-".length));
          }
          headers.set("Content-Security-Policy", "default-src 'none'; sandbox");
          return new Response(native.body, { headers });
        }
        const result = await attachmentContent(write, files, actor, link.id, variant, { compatibilityAdapter: true });
        return new Response(result.object.body,{headers:{"Content-Type":result.mediaType,"Content-Disposition":`${preview?"inline":"attachment"}; filename*=UTF-8''${encodeURIComponent(result.filename)}`,"Cache-Control":"private, no-store","X-Content-Type-Options":"nosniff","Content-Security-Policy":"default-src 'none'; sandbox","Accept-Ranges":"none"}});
      } catch (error) {
        denial = error;
        if (!(error instanceof ApiError) || ![403, 404].includes(error.status)) throw error;
      }
      throw denial??new ApiError(404,"NOT_FOUND","Attachment not found.");
    }
    throw new ApiError(
      404,
      "NOT_FOUND",
      "Attachment not found through an authorized file link.",
    );
  } catch (error) {
    return errorResponse(error);
  }
}
