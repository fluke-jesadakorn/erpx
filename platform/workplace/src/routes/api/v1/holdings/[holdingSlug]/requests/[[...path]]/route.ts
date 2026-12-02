import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { serviceCommandBody } from "@erpx/support-server/public/service-http";
import {employeeRequestSchema,requestActionSchema} from '@erpx/records-server/public/employee-requests-contract';
import {nativeEmployeeRequestAct,nativeEmployeeRequestSave} from '@erpx/records-server/public/native-employee-request-http';
import {nativeEmployeeRequestDetail,nativeEmployeeRequestList} from '@erpx/records-ui/public/native/native-employee-request-read';
import {nativeQueueRequestAi,nativeRequestAiStatus} from '@erpx/records-ui/public/native/native-employee-request-ai';
type Context = { params: Promise<{ holdingSlug: string; path?: string[] }> };
export async function GET(_request: Request, context: Context) {
  try {
    const { holdingSlug, path = [] } = await context.params,
      actor = await requireWorkContext(holdingSlug);
    if (path.length === 2 && path[1] === "ai")
      return Response.json(
        canonicalDestinationLinks({
          data: await nativeRequestAiStatus(actor, path[0], _request.headers.get("cookie")),
        }),
        { headers: { "Cache-Control": "private, no-store" } },
      );
    if (path.length > 1)
      throw new ApiError(404, "NOT_FOUND", "Request route not found.");
    return Response.json(
      canonicalDestinationLinks({
        data: path.length
          ? await nativeEmployeeRequestDetail(actor, path[0], _request.headers.get("cookie"))
          : await nativeEmployeeRequestList(actor, _request.headers.get("cookie")),
      }),
      { headers: { "Cache-Control": "private, no-store" } },
    );
  } catch (e) {
    return errorResponse(e);
  }
}
export async function POST(request: Request, context: Context) {
  try {
    const { holdingSlug, path = [] } = await context.params,
      actor = await requireWorkContext(holdingSlug),
      { key, input } = await serviceCommandBody(request);
    let data;
    if (path.length <= 1)
      data = await nativeEmployeeRequestSave(
        actor,
        path.length === 0 ? null : path[0],
        employeeRequestSchema.parse(input),
        key,
        request.headers.get("cookie"),
      );
    else if (path.length === 2 && path[1] === "ai")
      data = await nativeQueueRequestAi(
        actor,
        path[0],
        input,
        key,
        request.headers.get("cookie"),
      );
    else if (path.length === 2 && path[1] === "actions") {
      const action = requestActionSchema.parse(input);
      data = await nativeEmployeeRequestAct(
        actor,
        path[0],
        action,
        key,
        request.headers.get("cookie"),
      );
    }
    else throw new ApiError(404, "NOT_FOUND", "Request action not found.");
    return Response.json(canonicalDestinationLinks({ data }));
  } catch (e) {
    return errorResponse(e);
  }
}
