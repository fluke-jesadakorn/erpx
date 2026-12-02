import {boundedJsonBody} from '../../../../../../../../lib/bounded-json-body';
import {nativeFieldFamilyCommand,nativeFinanceJournalFiles} from '../../../../../../../../lib/native-field-family';
import {fieldFileWriterOwner,servicePaymentFileOwner,fieldJournalFileOwner} from '@erpx/files-server/public/field-file-writer-owner';
import type { RouteContext } from "@erpx/platform-contracts/next-routes";
import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {createNativeAttachmentCommandClient,nativeAttachmentCommandConfiguration,nativeAttachmentCommandFailure} from "@erpx/files-server/public/native-attachments";
import { z } from "zod";
import { bindRecordAttachmentSet } from "@erpx/files-server/public/attachments/service";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import { holdingResources } from "../../../../../../../../../../runtime/server/src/public/runtime";
import {projectAttachmentTarget} from "../../../../../../../../../../../modules/files/server/src/public/project-attachment";
import {nativeProjectAttachmentBind} from "../../../../../../../../../../../modules/projects/ui/src/public/native-project-attachment";
import {nativeProjectsFailure,nativeProjectsPageContext} from "../../../../../../../../../../../modules/projects/ui/src/public/native-project-wbs-page";

const schema = z.object({ expectedTargetVersion: z.number().int().positive() });

export async function POST(
  request: Request,
  context: RouteContext<"/api/v1/holdings/[holdingSlug]/attachment-sets/[setId]/bind">,
) {
  try {
    const origin = request.headers.get("origin");
    if (origin && origin !== requestPublicOrigin(request))
      throw new ApiError(403, "ORIGIN_FORBIDDEN", "Use the application origin.");
    const key = request.headers.get("Idempotency-Key");
    if (!key || !/^[a-zA-Z0-9:_.-]{8,180}$/.test(key))
      throw new ApiError(
        422,
        "COMMAND_KEY_REQUIRED",
        "A valid Idempotency-Key is required.",
      );
    const { holdingSlug, setId } = await context.params;
    const actor = await requireWorkContext(holdingSlug);
    const body = await boundedJsonBody(request,2*1024*1024);
    const parsed = schema.safeParse(body.value);
    if (!parsed.success)
      throw new ApiError(
        422,
        "VALIDATION_FAILED",
        parsed.error.issues[0]?.message ?? "Invalid record document bind.",
      );
    if(await fieldJournalFileOwner(actor,{kind:"set",id:setId}))return await nativeFinanceJournalFiles(request,actor,{route:{kind:"bind",setId},body:body.raw,contentType:"application/json",key});
    if(await servicePaymentFileOwner(actor,{kind:"set",id:setId}))throw new ApiError(503,'NATIVE_SERVICE_PAYMENT_REQUIRED','Bind this evidence through the current payment confirmation.');
    if(await fieldFileWriterOwner(actor,{kind:"set",id:setId})==="field")return await nativeFieldFamilyCommand(request,actor,"bind",setId,{key,body:new TextDecoder().decode(body.raw),expectedVersion:parsed.data.expectedTargetVersion});
    const { write } = await holdingResources(actor.holdingId);
    if(await projectAttachmentTarget(write,actor.companyId,setId)==="project"){
      try {
        return Response.json(canonicalDestinationLinks({data:await nativeProjectAttachmentBind(
          request.headers,
          nativeProjectsPageContext(actor),
          setId,
          {key,expectedVersion:parsed.data.expectedTargetVersion},
        )}));
      } catch (error) {
        const failure=nativeProjectsFailure(error);
        if(failure)throw new ApiError(failure.status,failure.code,failure.message);
        throw error;
      }
    }
    const config = process.env.ERPX_NATIVE_ATTACHMENT_COMMAND_CONFIG;
    if (!config)
      throw new ApiError(503, "NATIVE_ATTACHMENT_WRITER_UNAVAILABLE", "The native file writer is unavailable.");
    if (!actor.authority || !actor.iam)
      throw new ApiError(409, "WORK_CONTEXT_CHANGED", "Your work role changed. Reload and review before retrying.");

    let decision;
    try {
      decision = await createNativeAttachmentCommandClient(nativeAttachmentCommandConfiguration(config)).bindShared(
        request.headers,
        { ...actor, holdingId: String(actor.holdingId), authority: actor.authority, iam: actor.iam },
        holdingSlug,
        setId,
        { key, expectedTargetVersion: parsed.data.expectedTargetVersion },
      );
    } catch (error) {
      const failure = nativeAttachmentCommandFailure(error);
      if (failure) throw new ApiError(failure.status, failure.code, failure.message);
      throw error;
    }
    if (decision.kind === "applied")
      return Response.json(canonicalDestinationLinks({ data: decision.result }));
    if (decision.route !== "generic")
      throw new ApiError(409, "ATTACHMENT_SET_CHANGED", "The attachment set routing source changed.");
    return Response.json(canonicalDestinationLinks({
      data: await bindRecordAttachmentSet(
        write,
        actor,
        setId,
        parsed.data.expectedTargetVersion,
        key,
        { compatibilityAdapter: decision.compatibilityAdapter },
      ),
    }));
  } catch (error) {
    return errorResponse(error);
  }
}
