import { staffHandler } from "@erpx/work-projection-server/public/staff-api";
import type { StaffRequestContext } from "@erpx/work-projection-server/public/native/staff-api";
import {
  nativeStaffSettingsCommand,
} from "@erpx/operations-ui/public/native/native-staff-settings";
import {
  headSchema,
  levelAssignmentSchema,
  levelSchema,
} from "@erpx/operations-server/public/staff-settings";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";

const handler = staffHandler("staff");
export const GET = handler;

/**
 * All staff-settings writes are served by the native Operations command
 * router. Any other staff POST stays on the retained handler; these branches
 * have no TypeScript writer fallback.
 */
export async function POST(request: Request, context: StaffRequestContext) {
  const { holdingSlug, path: p = [] } = await context.params;
  if (p[0] === "staff") {
    let native:
      | { operation: "staff.level.create" | "staff.level.update" | "staff.level.assign" | "staff.department.head"; id?: string; body: unknown }
      | undefined;
    if (p[1] === "levels" && p.length >= 2 && p.length <= 3) {
      native = {
        operation: p[2] ? "staff.level.update" : "staff.level.create",
        id: p[2],
        body: levelSchema.parse(await request.json()),
      };
    } else if (p[1] === "engagements" && p[2] && p[3] === "level" && p.length === 4) {
      native = {
        operation: "staff.level.assign",
        id: p[2],
        body: levelAssignmentSchema.parse(await request.json()),
      };
    } else if (p[1] === "departments" && p[2] && p[3] === "head" && p.length === 4) {
      native = {
        operation: "staff.department.head",
        id: p[2],
        body: headSchema.parse(await request.json()),
      };
    }
    if (native) {
      try {
        const key = request.headers.get("Idempotency-Key");
        if (!key)
          throw new ApiError(422, "COMMAND_KEY_REQUIRED", "Idempotency-Key is required.");
        const receipt = await nativeStaffSettingsCommand(request, holdingSlug, {
          ...native,
          key,
        });
        return Response.json(
          { data: receipt },
          { headers: { "Cache-Control": "private, no-store" } },
        );
      } catch (error) {
        return errorResponse(error);
      }
    }
  }
  return handler(request, context);
}
