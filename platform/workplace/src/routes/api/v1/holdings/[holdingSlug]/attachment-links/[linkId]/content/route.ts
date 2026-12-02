import {
  createNativeAttachmentReadClient,
  nativeAttachmentReadConfiguration,
  nativeAttachmentReadFailure,
  NativeAttachmentReadError,
  NativeBrandLinkContentError,
  NativeIncidentLinkContentError,
  NativeMessagingLinkContentError,
  NativeProjectLinkContentError,
  NativeSupplierBillLinkContentError,
  NativeSupportTicketLinkContentError,
} from '@erpx/files-server/public/native-attachments';
import type { RouteContext } from "@erpx/platform-contracts/next-routes";
import { attachmentContent } from "@erpx/files-server/public/attachments/service";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError,errorResponse } from "@erpx/platform-runtime-server/public/http";
import { holdingResources } from "../../../../../../../../../../runtime/server/src/public/runtime";
import {nativeProjectsFailure} from "../../../../../../../../../../../modules/projects/ui/src/public/native-project-wbs-page";
import {NativeProjectsError} from "../../../../../../../../../../../modules/projects/ui/src/public/native-project-wbs";

const ownerUnavailable = () => new ApiError(503, 'ATTACHMENT_OWNER_UNAVAILABLE', 'File evidence ownership is unavailable.');

export async function GET(
  request: Request,
  context: RouteContext<'/api/v1/holdings/[holdingSlug]/attachment-links/[linkId]/content'>,
) {
  try {
    const { holdingSlug, linkId } = await context.params;
    const actor = await requireWorkContext(holdingSlug);
    const variant = new URL(request.url).searchParams.get('variant') ?? 'original';
    if (variant !== 'original' && variant !== 'preview') {
      throw new ApiError(422, 'ATTACHMENT_VARIANT', 'Choose original or preview.');
    }
    const raw = process.env.ERPX_NATIVE_ATTACHMENT_COMMAND_CONFIG ?? process.env.ERPX_NATIVE_FILES_CONFIG;
    if (!raw) throw ownerUnavailable();
    if (!actor.authority || !actor.iam) throw new ApiError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before retrying.');
    const rendered = { ...actor, holdingId: String(actor.holdingId), authority: actor.authority, iam: actor.iam };
    try {
      const client = createNativeAttachmentReadClient(nativeAttachmentReadConfiguration(raw));
      const content = await client.sharedLinkContent(request.headers, rendered, holdingSlug, linkId, variant);
      if (content) return content;
    } catch (error) {
      if ((error instanceof NativeSupplierBillLinkContentError ||
           error instanceof NativeBrandLinkContentError ||
           error instanceof NativeIncidentLinkContentError ||
           error instanceof NativeSupportTicketLinkContentError ||
           error instanceof NativeMessagingLinkContentError) && error.status !== undefined) {
        throw new ApiError(error.status, error.code, error.message);
      }
      if (error instanceof NativeProjectLinkContentError) {
        const failure = nativeProjectsFailure(new NativeProjectsError(error.code, error.status, error.message));
        if (failure) throw new ApiError(failure.status, failure.code, failure.message);
        throw error;
      }
      if (!(error instanceof NativeAttachmentReadError)) throw error;
      const failure = nativeAttachmentReadFailure(error);
      if (failure && failure.status !== 503) throw new ApiError(failure.status, failure.code, failure.message);
      throw ownerUnavailable();
    }
    const { write, files } = await holdingResources(actor.holdingId);
    const result = await attachmentContent(write, files, actor, linkId, variant);
    const filename = result.inline ? `preview-${result.filename}` : result.filename;
    const headers = new Headers({
      'Content-Type': result.mediaType,
      'Content-Disposition': `${result.inline ? 'inline' : 'attachment'}; filename*=UTF-8''${encodeURIComponent(filename)}`,
      'Cache-Control': 'private, no-store',
      'X-Content-Type-Options': 'nosniff',
      'Accept-Ranges': 'none',
    });
    if (result.inline) headers.set('Content-Security-Policy', "sandbox; default-src 'none'");
    return new Response(result.object.body, { headers });
  } catch (error) {
    return errorResponse(error);
  }
}
