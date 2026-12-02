import {nativeFieldFamily,nativeFinancePaymentFiles,nativeFinanceJournalFiles} from '../../../../../../../../lib/native-field-family';
import {
  createNativeAttachmentReadClient,
  nativeAttachmentReadConfiguration,
  nativeAttachmentReadFailure,
  NativeAttachmentReadError,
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
    const { client, owner } = await (async () => {
      try {
        const client = createNativeAttachmentReadClient(nativeAttachmentReadConfiguration(raw));
        const owner = await client.contentOwner(request.headers, rendered, holdingSlug, linkId);
        return { client, owner };
      } catch (error) {
        if (!(error instanceof NativeAttachmentReadError)) throw error;
        const failure = nativeAttachmentReadFailure(error);
        if (failure && failure.status !== 503) throw new ApiError(failure.status, failure.code, failure.message);
        throw ownerUnavailable();
      }
    })();
    const input = { route: { kind: 'content', linkId, variant } } as const;
    if (owner === 'financeJournal') return await nativeFinanceJournalFiles(request, actor, input);
    if (owner === 'financePayment') return await nativeFinancePaymentFiles(request, actor, input);
    if (owner === 'field') return await nativeFieldFamily(request, actor, input);

    try {
      const project = await client.sharedProjectContent(request.headers, rendered, holdingSlug, linkId, variant);
      if (project) return project;
    } catch (error) {
      if (!(error instanceof NativeAttachmentReadError)) throw error;
      const failure = nativeProjectsFailure(new NativeProjectsError(error.code, error.status, error.message));
      if (failure) throw new ApiError(failure.status, failure.code, failure.message);
      throw error;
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
