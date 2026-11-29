import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { handoverAcknowledgement } from "@erpx/operations-server/public/handover";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { NativeHandoverAckError, nativeAcknowledgeHandover } from "@erpx/operations-ui/adapters/server/native-handover-ack";
import { holdingResources } from "../../../../../../../../../../../../platform/runtime/server/src/public/runtime";

export const dynamic = "force-dynamic";
type Context = { params: Promise<{ holdingSlug: string; postId: string }> };
const headers = { "Cache-Control": "private, no-store" };

export async function GET(_request: Request, context: Context) {
  try {
    const params = await context.params;
    const actor = await requireWorkContext(params.holdingSlug);
    const { write } = await holdingResources(actor.holdingId);
    return Response.json(canonicalDestinationLinks({ data: await handoverAcknowledgement(write, actor, params.postId) }), { headers });
  } catch (error) { return errorResponse(error); }
}

export async function POST(request: Request, context: Context) {
  try {
    const params = await context.params;
    const actor = await requireWorkContext(params.holdingSlug);
    const data = await nativeAcknowledgeHandover(request.headers, {
      holdingSlug: params.holdingSlug,
      postId: params.postId,
      companyId: actor.companyId,
      userId: actor.userId,
      key: request.headers.get("Idempotency-Key") ?? "",
      version: request.headers.get("x-erpx-handover-version") ?? undefined,
    });
    return Response.json(canonicalDestinationLinks({ data }), { headers });
  } catch(error) {
    if (error instanceof NativeHandoverAckError)
      throw new ApiError(error.status ?? 500, error.code, error.message);
    return errorResponse(error);
  }
}
