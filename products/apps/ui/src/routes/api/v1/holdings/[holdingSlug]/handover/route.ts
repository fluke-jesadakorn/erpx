import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { handoverView } from "@erpx/operations-server/public/handover";
import { nativePublishHandover } from "@erpx/collaboration-server/public/native-social-page";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import { holdingResources } from "../../../../../../../../../../platform/runtime/server/src/public/runtime";
import { workSnapshot } from "@erpx/work-projection-server/public/work-items";

export const dynamic = "force-dynamic";
type Context = { params: Promise<{ holdingSlug: string }> };
const headers = { "Cache-Control": "private, no-store" };

export async function GET(_request: Request, context: Context) {
  try {
    const actor = await requireWorkContext((await context.params).holdingSlug);
    const [{ write }, snapshot] = await Promise.all([
      holdingResources(actor.holdingId), workSnapshot(actor),
    ]);
    return Response.json(canonicalDestinationLinks({ data: await handoverView(write, actor, snapshot) }), { headers });
  } catch (error) { return errorResponse(error); }
}

export async function POST(request: Request, context: Context) {
  try {
    if (request.headers.get("origin") !== requestPublicOrigin(request))
      throw new ApiError(403, "ORIGIN_FORBIDDEN", "Publish from this workspace only.");
    const key = request.headers.get("Idempotency-Key");
    if (!key || !/^[a-f0-9-]{36}$/i.test(key))
      throw new ApiError(422, "COMMAND_KEY_REQUIRED", "Provide a valid publish key.");
    await requireWorkContext((await context.params).holdingSlug);
    const input = await request.json();
    // Publish is native-owned (POST /feed/handovers): a missing native
    // transport fails closed with 503 instead of the TS publish commands.
    return Response.json(canonicalDestinationLinks({ data: await nativePublishHandover(request, (await context.params).holdingSlug, input, key) }), { headers });
  } catch (error) { return errorResponse(error); }
}
