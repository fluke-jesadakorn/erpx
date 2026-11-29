import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {
  requestAiStatus,
  queueRequestAi,
  runRequestAi,
  requestAiInput,
} from "@erpx/records-server/public/request-ai";
import { isThaiHotelAiMockEnabled } from "@erpx/platform-runtime-server/public/simulation-only-adapters";
import { runtimeEnv } from "../../../../../../../../../runtime/server/src/public/runtime";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources } from "../../../../../../../../../runtime/server/src/public/runtime";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { serviceCommandBody } from "@erpx/support-server/public/service-http";
import {employeeRequestDetail,getEmployeeRequest} from '@erpx/records-server/public/employee-requests-read';
import {listEmployeeRequests,actOnEmployeeRequest,employeeRequestSchema,requestActionSchema} from '@erpx/records-server/public/employee-requests';
import {NATIVE_EMPLOYEE_REQUEST_ACTIONS,nativeEmployeeRequestAct,nativeEmployeeRequestSave} from '@erpx/records-ui/adapters/server/native-employee-request-save';
type Context = { params: Promise<{ holdingSlug: string; path?: string[] }> };
export async function GET(_request: Request, context: Context) {
  try {
    const { holdingSlug, path = [] } = await context.params,
      actor = await requireWorkContext(holdingSlug),
      { write } = await holdingResources(actor.holdingId);
    if (path.length === 2 && path[1] === "ai")
      return Response.json(
        canonicalDestinationLinks({
          data: await requestAiStatus(
            write,
            actor,
            await runtimeEnv(),
            path[0],
          ),
        }),
        { headers: { "Cache-Control": "private, no-store" } },
      );
    if (path.length > 1)
      throw new ApiError(404, "NOT_FOUND", "Request route not found.");
    return Response.json(
      canonicalDestinationLinks({
        data: path.length
          ? await employeeRequestDetail(write, actor, path[0])
          : await listEmployeeRequests(write, actor),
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
      { write } = await holdingResources(actor.holdingId),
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
    else if (path.length === 2 && path[1] === "ai") {
      const env = await runtimeEnv();
      data = await queueRequestAi(
        write,
        actor,
        env,
        path[0],
        requestAiInput.parse(input),
        key,
      );
      // The simulation runs the same committed worker handler inline so browser
      // acceptance does not depend on a separately running jobs process.
      if (isThaiHotelAiMockEnabled(holdingSlug))
        await runRequestAi(write, env, data.proposalId);
    } else if (path.length === 2 && path[1] === "actions") {
      const action = requestActionSchema.parse(input);
      const decision =
        !action.override &&
        ["approve", "return", "reject"].includes(action.action);
      const native =
        (NATIVE_EMPLOYEE_REQUEST_ACTIONS as readonly string[]).includes(action.action) ||
        decision ||
        (action.action === "submit" &&
          (await getEmployeeRequest(write, actor, path[0])).kind !== "purchase") ||
        (action.action === "repair" &&
          (await getEmployeeRequest(write, actor, path[0])).kind !== "purchase");
      data = native
        ? await nativeEmployeeRequestAct(
            actor,
            path[0],
            action,
            key,
            request.headers.get("cookie"),
          )
        : await actOnEmployeeRequest(write, actor, path[0], action, key);
    }
    else throw new ApiError(404, "NOT_FOUND", "Request action not found.");
    return Response.json(canonicalDestinationLinks({ data }));
  } catch (e) {
    return errorResponse(e);
  }
}
