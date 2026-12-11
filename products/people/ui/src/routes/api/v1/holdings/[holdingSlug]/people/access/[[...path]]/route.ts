import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { iamContext } from "@erpx/identity-access-server/public/iam-context";
import { nativeUserManagementRead } from "@erpx/identity-access-server/public/native-user-management";
import {
  accessComparison,
  accessDetail,
  accessEntries,
  accessMetadata,
  peopleAccessData,
} from "@erpx/people-payroll-server/public/people-access";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
export const dynamic = "force-dynamic";
export async function GET(
  request: Request,
  context: { params: Promise<{ holdingSlug: string; path?: string[] }> },
) {
  try {
    const { holdingSlug, path = [] } = await context.params,
      { db, actor } = await iamContext(holdingSlug);
    if (path.join("/") === "management") {
      // Native-owned read: a missing or misconfigured transport fails
      // closed with this route's REQUIRED answer, never a TS reader.
      let management: unknown;
      try {
        management = await nativeUserManagementRead(request.headers, holdingSlug);
      } catch (error) {
        if (
          error instanceof ApiError &&
          (error.code === "NATIVE_USER_MANAGEMENT_UNAVAILABLE" ||
            error.code === "NATIVE_USER_MANAGEMENT_CONFIGURATION_INVALID")
        )
          throw new ApiError(
            503,
            "NATIVE_USER_MANAGEMENT_REQUIRED",
            "The native user-management service is unavailable.",
          );
        throw error;
      }
      return Response.json(
        canonicalDestinationLinks({data:management}),
        {headers:{"Cache-Control":"private, no-store"}},
      );
    }
    const data = await peopleAccessData(db, actor),
      params = new URL(request.url).searchParams;
    let result: unknown;
    if (!path.length || path.join("/") === "tree")
      result = accessMetadata(data);
    else if (path.join("/") === "entries") result = accessEntries(data, params);
    else if (path.length === 2 && path[0] === "objects")
      result = accessDetail(data, path[1]);
    else if (path.join("/") === "compare")
      result = accessComparison(data, params.getAll("assignment"));
    else
      throw new ApiError(404, "NOT_FOUND", "People access resource not found.");
    return Response.json(
      canonicalDestinationLinks({ data: result }),
      { headers: { "Cache-Control": "private, no-store" } },
    );
  } catch (error) {
    return errorResponse(error);
  }
}
