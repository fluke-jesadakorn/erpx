import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { z } from "zod";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources } from "../../../../../../../../../../../platform/runtime/server/src/public/runtime";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import {manageMessaging,manageSchema,messageSchema,sendMessagingMessage,teamSchema} from '@erpx/collaboration-server/public/messaging';
import { uploadMessagingFile } from "@erpx/collaboration-server/public/messaging-files";
import { nativeCreateTeam, nativeMessagingFileContent, nativeMessagingHistory, nativeMessagingMembers, nativeMessagingOverview } from "@erpx/collaboration-server/public/native-messaging-page";

export const dynamic = "force-dynamic";
type Context = { params: Promise<{ holdingSlug: string; path?: string[] }> };
const cursor = z.coerce
  .number()
  .int()
  .nonnegative()
  .max(Number.MAX_SAFE_INTEGER);
function messagingResponse(data: unknown): Response {
  return Response.json(canonicalDestinationLinks({ data }), {
    headers: { "Cache-Control": "private, no-store" },
  });
}

async function handle(request: Request, context: Context) {
  try {
    if (request.method !== "GET") {
      const origin = request.headers.get("origin");
      if (origin && origin !== requestPublicOrigin(request))
        throw new ApiError(
          403,
          "ORIGIN_FORBIDDEN",
          "Use the application origin.",
        );
    }
    const { holdingSlug, path: p = [] } = await context.params,
      actor = await requireWorkContext(holdingSlug);
    const url = new URL(request.url);
    if (request.method === "GET" && p[0] === "files" && p.length === 2) {
      const variant =
        url.searchParams.get("variant") === "preview" ? "preview" : "original";
      return await nativeMessagingFileContent(request, actor, p[1], variant);
    }
    if (request.method === "GET" && p[0] === "rooms" && p[2] === "messages" && p.length === 3) {
      const before = url.searchParams.get("before");
      const after = url.searchParams.get("after");
      if (before !== null && after !== null)
        throw new ApiError(422, "CURSOR_INVALID", "Choose one message cursor.");
      return messagingResponse(await nativeMessagingHistory(
        request,
        actor,
        p[1],
        before === null ? undefined : cursor.parse(before),
        after === null ? undefined : cursor.parse(after),
      ));
    }
    if (request.method === "GET" && (p[0] === "rooms" || p[0] === "teams") && p[2] === "members" && p.length === 3) {
      return messagingResponse(await nativeMessagingMembers(request, actor, p[1], p[0] === "teams"));
    }
    if (request.method === "POST" && p[0] === "teams" && p.length === 1) {
      return messagingResponse(await nativeCreateTeam(
        request, actor, teamSchema.parse(await request.json()), request.headers.get("idempotency-key") ?? "",
      ));
    }
    const { write: db, files } = await holdingResources(actor.holdingId);
    let data: unknown;
    if (request.method === "GET") {
      if (!p.length) {
        data = await nativeMessagingOverview(request, holdingSlug);
      } else
        throw new ApiError(404, "NOT_FOUND", "Messaging endpoint not found.");
    } else if (
      request.method === "PUT" &&
      p[0] === "rooms" &&
      p[2] === "files" &&
      p.length === 4
    ) {
      data = await uploadMessagingFile(
        db,
        files,
        actor,
        p[1],
        {
          id: p[3],
          name: decodeURIComponent(request.headers.get("x-file-name") ?? ""),
          type: request.headers.get("content-type") as "image/jpeg",
        },
        request,
      );
    } else if (request.method === "POST") {
      const input = await request.json(),
        key = request.headers.get("idempotency-key") ?? "";
      if (["rooms", "teams"].includes(p[0]) && p.length === 2)
        data = await manageMessaging(
          db,
          actor,
          p[1],
          p[0] === "teams",
          manageSchema.parse(input),
          key,
        );
      else if (p[0] === "rooms" && p[2] === "messages" && p.length === 3) {
        const message = messageSchema.parse(input);
        if (message.files.length === 0)
          throw new ApiError(404, "NOT_FOUND", "Messaging endpoint not found.");
        data = await sendMessagingMessage(db, actor, p[1], message, key);
      }
      else
        throw new ApiError(404, "NOT_FOUND", "Messaging endpoint not found.");
    } else throw new ApiError(405, "METHOD_NOT_ALLOWED", "Method not allowed.");
    return messagingResponse(data);
  } catch (error) {
    return errorResponse(error);
  }
}
export { handle as GET, handle as POST, handle as PUT };
