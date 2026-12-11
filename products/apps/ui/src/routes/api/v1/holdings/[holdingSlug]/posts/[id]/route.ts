import { betaHandler } from "@erpx/manage-erpx-server/public/beta-api";
import {
  nativeCreateComment,
  nativePostAction,
  nativeReportPost,
} from "@erpx/collaboration-server/public/native-social-page";
import { errorResponse } from "@erpx/platform-runtime-server/public/http";

const native = betaHandler("post");
type Context = { params: Promise<{ holdingSlug: string; id: string }> };
const headers = { "Cache-Control": "private, no-store" };

async function workSocialPost(request: Request, context: Context) {
  const { holdingSlug, id } = await context.params;
  try {
  if (request.method === "POST") {
    const key = request.headers.get("Idempotency-Key") ?? "";
    const body = (await request.clone().json().catch(() => null)) as Record<
      string,
      unknown
    > | null;
    if (key && body && typeof body.action === "string") {
      if (body.action === "comment")
        return Response.json(
          {
            data: await nativeCreateComment(
              request,
              holdingSlug,
              id,
              {
                body: body.body,
                parentCommentId: body.parentCommentId,
                mentions: body.mentions,
                commentDraftId: body.commentDraftId,
              },
              key,
            ),
          },
          { headers },
        );
      if (["edit", "retract", "hide", "appreciate", "follow"].includes(body.action))
        return Response.json(
          { data: await nativePostAction(request, holdingSlug, id, body, key) },
          { headers },
        );
      if (body.action === "report")
        return Response.json(
          {
            data: await nativeReportPost(
              request,
              holdingSlug,
              id,
              String(body.body ?? ""),
              key,
            ),
          },
          { headers },
        );
    }
  }
  } catch (error) {
    return errorResponse(error);
  }
  return native(request, context);
}
export const GET = workSocialPost;
export const POST = workSocialPost;
