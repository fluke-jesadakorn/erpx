import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { POST as command } from "@erpx/platform-workplace/routes/api/v1/holdings/[holdingSlug]/calendar/route";
export const dynamic = "force-dynamic";
type Context = { params: Promise<{ holdingSlug: string; path: string[] }> };
export async function GET(_request: Request, _context: Context) {
  return errorResponse(new ApiError(404, "NOT_FOUND", "Calendar resource not found."));
}
export async function POST(request: Request, context: Context) {
  const { path } = await context.params;
  if (path.length !== 1 || path[0] !== "tasks")
    return errorResponse(
      new ApiError(404, "NOT_FOUND", "Calendar resource not found."),
    );
  return command(request, context);
}
