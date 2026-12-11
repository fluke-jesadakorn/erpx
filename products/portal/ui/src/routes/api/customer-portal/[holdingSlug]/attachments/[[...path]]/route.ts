import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { z } from "zod";
// Local copy of the files-domain component kinds (the public types module
// no longer re-exports the const); the refine below still admits only "action".
const attachmentComponentKinds = ["record", "action", "line", "event", "message", "publication"] as const;
import { boundedBody } from "@erpx/legal-server/public/legal/body";
import {
  nativeCustomerPortalAttachmentCreate,
  nativeCustomerPortalAttachmentPreview,
  nativeCustomerPortalAttachmentReserve,
  nativeCustomerPortalAttachmentStatus,
  nativeCustomerPortalAttachmentUpload,
  nativeCustomerPortalAttachmentsSets,
  nativeCustomerPortalAttachmentWithdraw,
} from "../native-portal";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";

export const dynamic = "force-dynamic";
type Context = { params: Promise<{ holdingSlug: string; path?: string[] }> };
const noStore = { "Cache-Control": "private, no-store" };
const keyPattern = /^[a-zA-Z0-9:_.-]{8,180}$/;
const createSchema = z.object({
  targetType: z.literal("customer_access_binding"),
  targetId: z.string().min(1).max(180),
  componentKind: z.enum(attachmentComponentKinds).refine((value) => value === "action"),
  componentRef: z.string().max(180).optional(),
  purposeKey: z.literal("customer_support_evidence"),
  expectedTargetVersion: z.number().int().positive(),
}).strict();
const reserveSchema = z.object({
  filename: z.string().min(1).max(255),
  mediaType: z.string().min(1).max(100),
  bytes: z.number().int().positive().max(10 * 1024 * 1024),
  caption: z.string().max(1000).optional(),
}).strict();

function sameOrigin(request: Request) {
  const origin = request.headers.get("origin");
  if (origin && origin !== requestPublicOrigin(request))
    throw new ApiError(403, "ORIGIN_FORBIDDEN", "Use the application origin.");
}

function commandKey(request: Request) {
  const key = request.headers.get("Idempotency-Key") ?? "";
  if (!keyPattern.test(key))
    throw new ApiError(422, "COMMAND_KEY_REQUIRED", "A valid Idempotency-Key is required.");
  return key;
}

async function json(request: Request) {
  try {
    const bytes = await boundedBody(request, 32 * 1024);
    return JSON.parse(new TextDecoder().decode(bytes)) as unknown;
  } catch (error) {
    if (error instanceof SyntaxError)
      throw new ApiError(422, "INVALID_JSON", "Invalid JSON.");
    throw error;
  }
}

export async function GET(request: Request, context: Context) {
  try {
    const { holdingSlug, path = [] } = await context.params;
    if (path[0] === "shared" && path[1] && path[2] === "content") {
      return nativeCustomerPortalAttachmentPreview(request,holdingSlug,`/shared/${encodeURIComponent(path[1])}/content`);
    }
    if (path[0] === "attachment-sets" && path.length === 1) {
      const query = new URL(request.url).searchParams;
      const targetType = query.get("targetType");
      const purposeKey = query.get("purposeKey");
      const componentKind = query.get("componentKind");
      if (targetType !== "customer_access_binding" || purposeKey !== "customer_support_evidence" || componentKind !== "action")
        throw new ApiError(422, "CUSTOMER_PORTAL_ATTACHMENT_PURPOSE", "Choose the customer support evidence area.");
      return Response.json(canonicalDestinationLinks({ data: await nativeCustomerPortalAttachmentsSets(request,holdingSlug,new URL(request.url).search) }), { headers: noStore });
    }
    if (path[0] === "attachment-links" && path[1] && path[2] === "status") {
      return Response.json(canonicalDestinationLinks({ data: await nativeCustomerPortalAttachmentStatus(request,holdingSlug,path[1]) }), { headers: noStore });
    }
    if (path[0] === "attachment-links" && path[1] && path[2] === "content") {
      const variant = new URL(request.url).searchParams.get("variant") ?? "preview";
      if (variant !== "preview")
        throw new ApiError(403, "CUSTOMER_PORTAL_PREVIEW_ONLY", "Customer access is limited to sanitized previews.");
      return nativeCustomerPortalAttachmentPreview(request,holdingSlug,`/attachment-links/${encodeURIComponent(path[1])}/content${new URL(request.url).search}`);
    }
    throw new ApiError(404, "NOT_FOUND", "Customer attachment route not found.");
  } catch (error) {
    return errorResponse(error);
  }
}

export async function POST(request: Request, context: Context) {
  try {
    sameOrigin(request);
    const key = commandKey(request);
    const { holdingSlug, path = [] } = await context.params;
    if (path[0] === "attachment-sets" && path.length === 1) {
      const parsed = createSchema.safeParse(await json(request));
      if (!parsed.success)
        throw new ApiError(422, "VALIDATION_FAILED", parsed.error.issues[0]?.message ?? "Invalid customer file set.");
      return Response.json(canonicalDestinationLinks({ data: await nativeCustomerPortalAttachmentCreate(request,holdingSlug,JSON.stringify({...parsed.data,componentKind:'action'}),key) }), { status: 201, headers: noStore });
    }
    if (path[0] === "attachment-sets" && path[1] && path[2] === "files") {
      const parsed = reserveSchema.safeParse(await json(request));
      if (!parsed.success)
        throw new ApiError(422, "VALIDATION_FAILED", parsed.error.issues[0]?.message ?? "Invalid customer file reservation.");
      return Response.json(canonicalDestinationLinks({ data: await nativeCustomerPortalAttachmentReserve(request,holdingSlug,path[1],JSON.stringify(parsed.data),key) }), { status: 201, headers: noStore });
    }
    if (path[0] === "attachment-links" && path[1] && path[2] === "withdraw") {
      const parsed = z.object({ reason: z.string().trim().min(3).max(1000) }).strict().safeParse(await json(request));
      if (!parsed.success)
        throw new ApiError(422, "VALIDATION_FAILED", parsed.error.issues[0]?.message ?? "A withdrawal reason is required.");
      return Response.json(canonicalDestinationLinks({ data: await nativeCustomerPortalAttachmentWithdraw(request,holdingSlug,path[1],JSON.stringify({reason:parsed.data.reason}),key) }), { headers: noStore });
    }
    throw new ApiError(404, "NOT_FOUND", "Customer attachment route not found.");
  } catch (error) {
    return errorResponse(error);
  }
}

export async function PUT(request: Request, context: Context) {
  try {
    sameOrigin(request);
    const { holdingSlug, path = [] } = await context.params;
    if (!(path[0] === "uploads" && path[1] && path[2] === "content"))
      throw new ApiError(404, "NOT_FOUND", "Customer upload route not found.");
    let buffer: Uint8Array;
    try {
      buffer = await boundedBody(request, 10 * 1024 * 1024);
    } catch (error) {
      if (error instanceof ApiError && error.code === "BODY_TOO_LARGE")
        throw new ApiError(422, "UPLOAD_SIZE", "The uploaded bytes exceed the file reservation.");
      throw error;
    }
    return Response.json(canonicalDestinationLinks({ data: await nativeCustomerPortalAttachmentUpload(request,holdingSlug,path[1],buffer,request.headers.get("content-type")) }), { status: 202, headers: noStore });
  } catch (error) {
    return errorResponse(error);
  }
}
