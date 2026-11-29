import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {ApiError,errorResponse} from "@erpx/platform-runtime-server/public/http";
import {
  nativeStaffWorkAvailable,
  nativeStaffWorkCommand,
  nativeStaffWorkRead,
} from "@erpx/operations-server/public/native-staff-work-page";

export const dynamic = "force-dynamic";
type Context = { params: Promise<{ holdingSlug: string; path?: string[] }> };
const headers = {"Cache-Control": "private, no-store"};

/**
 * The native Operations owner is authoritative for every valid staff-tasks
 * path: workspace/list, detail, revise/transition/delegate/revoke. A shape it
 * does not serve is not a task resource, so the Next route rejects it instead
 * of reaching the retired TypeScript task handler.
 */
function nativePath(p: string[]): string | null {
  if (p.length === 0) return "";
  if (p.length === 1) return `/${encodeURIComponent(p[0])}`;
  if (p.length === 2 && ["revise", "transition", "delegate"].includes(p[1]))
    return `/${encodeURIComponent(p[0])}/${p[1]}`;
  if (p.length === 4 && p[1] === "delegate" && p[2] === "revoke")
    return `/${encodeURIComponent(p[0])}/delegate/revoke/${encodeURIComponent(p[3])}`;
  return null;
}

function unavailable() {
  return errorResponse(
    new ApiError(503, "NATIVE_STAFF_WORK_UNAVAILABLE", "The native Task owner is unavailable."),
  );
}
function notFound() {
  return errorResponse(new ApiError(404, "NOT_FOUND", "Task resource not found."));
}

export async function GET(request: Request, context: Context) {
  try {
    const { holdingSlug, path = [] } = await context.params;
    const target = nativePath(path);
    if (target === null) return notFound();
    if (!nativeStaffWorkAvailable()) return unavailable();
    const projectId = new URL(request.url).searchParams.get("projectId");
    const data = await nativeStaffWorkRead(request, holdingSlug, target, projectId);
    return Response.json(canonicalDestinationLinks({ data }), { headers });
  } catch (error) {
    return errorResponse(error);
  }
}

export async function POST(request: Request, context: Context) {
  try {
    const { holdingSlug, path = [] } = await context.params;
    const target = nativePath(path);
    if (target === null) return notFound();
    if (!nativeStaffWorkAvailable()) return unavailable();
    const key = request.headers.get("Idempotency-Key") ?? "";
    const body = await request.json();
    const data = await nativeStaffWorkCommand(request, holdingSlug, target, body, key);
    return Response.json(canonicalDestinationLinks({ data }), { headers });
  } catch (error) {
    return errorResponse(error);
  }
}
