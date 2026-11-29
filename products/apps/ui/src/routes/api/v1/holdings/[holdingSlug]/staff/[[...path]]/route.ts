import { staffHandler } from "@erpx/work-projection-server/public/staff-api";
import type { StaffRequestContext } from "@erpx/work-projection-server/domain/staff-api";
import {
  nativeStaffSettingsCommand,
} from "@erpx/operations-ui/adapters/server/native-staff-settings";
import { levelSchema } from "@erpx/operations-server/public/staff-settings";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";

const handler = staffHandler("staff");
export const GET = handler;

/**
 * Level writes are served by the native Operations command router. Every
 * other staff POST stays on the retained handler until its native branch is
 * mounted; this branch has no TypeScript writer fallback.
 */
export async function POST(request: Request, context: StaffRequestContext) {
  const { holdingSlug, path: p = [] } = await context.params;
  if (p[0] === "staff" && p[1] === "levels" && p.length >= 2 && p.length <= 3) {
    try {
      const key = request.headers.get("Idempotency-Key");
      if (!key)
        throw new ApiError(422, "COMMAND_KEY_REQUIRED", "Idempotency-Key is required.");
      const input = levelSchema.parse(await request.json());
      const receipt = await nativeStaffSettingsCommand(request, holdingSlug, {
        operation: p[2] ? "staff.level.update" : "staff.level.create",
        id: p[2],
        key,
        body: input,
      });
      return Response.json(
        { data: receipt },
        { headers: { "Cache-Control": "private, no-store" } },
      );
    } catch (error) {
      return errorResponse(error);
    }
  }
  return handler(request, context);
}
