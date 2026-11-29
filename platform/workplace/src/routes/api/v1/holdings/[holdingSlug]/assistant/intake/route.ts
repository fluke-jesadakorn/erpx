import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {guidedIntakeInputSchema} from "@erpx/platform-shared-ui/lib/ai/guided-intake";
import {ApiError, errorResponse} from "@erpx/platform-runtime-server/public/http";
import {requestPublicOrigin} from "@erpx/manage-erpx-server/public/public-origin";
import {
  nativeGuidedIntakeOptions,
  nativeGuidedIntakePrepare,
} from "@erpx/operations-ui/adapters/server/native-operations";

type Context = { params: Promise<{ holdingSlug: string }> };
const headers = { "Cache-Control": "private, no-store" };

export async function GET(request: Request, context: Context) {
  try {
    const data = await nativeGuidedIntakeOptions(request, (await context.params).holdingSlug);
    return Response.json(canonicalDestinationLinks({ data }), { headers });
  } catch (error) { return errorResponse(error); }
}

export async function POST(request: Request, context: Context) {
  try {
    if (request.headers.get("origin") !== requestPublicOrigin(request))
      throw new ApiError(403, "ORIGIN_FORBIDDEN", "Use the application origin.");
    const id = request.headers.get("Idempotency-Key");
    if (!id || !/^[a-zA-Z0-9_-]{8,100}$/.test(id))
      throw new ApiError(422, "COMMAND_KEY_REQUIRED", "Use a valid Idempotency-Key.");
    const raw: unknown = await request.json();
    const input = guidedIntakeInputSchema.parse(raw);
    const data = await nativeGuidedIntakePrepare(request, (await context.params).holdingSlug,
      { message: input.message, contextPath: input.contextPath }, id);
    return Response.json(canonicalDestinationLinks({ data }), { headers });
  } catch (error) { return errorResponse(error); }
}
