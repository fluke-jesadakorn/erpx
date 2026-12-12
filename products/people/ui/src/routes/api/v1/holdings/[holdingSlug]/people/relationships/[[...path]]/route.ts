import { iamContext } from "@erpx/identity-access-server/public/iam-context";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import {
  createNativePeopleRelationshipsClient,
  nativePeopleRelationshipsAvailable,
  nativePeopleRelationshipsConfiguration,
  nativePeopleRelationshipsFailure,
  type NativePeopleRelationshipsContext,
} from "@erpx/identity-access-server/public/native-people-relationships";
import { canonicalDestinationLinks } from "@erpx/work-projection-ui/lib/destination-links";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { z } from "zod";

export const dynamic = "force-dynamic";

type Actor = Awaited<ReturnType<typeof iamContext>>["actor"];

function sameOrigin(request: Request) {
  const origin = request.headers.get("origin");
  if (origin && origin !== requestPublicOrigin(request))
    throw new ApiError(
      403,
      "ORIGIN_FORBIDDEN",
      "Use the ERPX application to submit this request.",
    );
}

function relationshipsContext(
  actor: Actor,
  holdingSlug: string,
): NativePeopleRelationshipsContext {
  if (!actor.holdingId || !actor.authority || !actor.iam)
    throw new ApiError(
      409,
      "WORK_CONTEXT_CHANGED",
      "Your work role changed. Reload and review before retrying.",
    );
  return {
    userId: actor.userId,
    holdingId: actor.holdingId,
    holdingSlug,
    companyId: actor.companyId,
    branchId: actor.branchId,
    departmentId: actor.departmentId,
    assignmentId: actor.assignmentId,
    role: actor.role,
    scopeKind: actor.scopeKind,
    authority: actor.authority,
    iam: { permissions: actor.iam.permissions },
  };
}

async function relationshipsCommand(
  actor: Actor,
  holdingSlug: string,
  request: Request,
  command:
    | { kind: "preview"; change: unknown }
    | { kind: "apply"; token: string; key: string },
) {
  const raw = process.env.ERPX_NATIVE_IDENTITY_ACCESS_CONFIG;
  if (!nativePeopleRelationshipsAvailable() || !raw)
    throw new ApiError(
      503,
      "NATIVE_PEOPLE_RELATIONSHIPS_REQUIRED",
      "This People relationship command requires the native owner service.",
    );
  if (actor.platform || !actor.authority || !actor.iam || !actor.holdingId)
    throw new ApiError(
      403,
      "COMPANY_SCOPE_REQUIRED",
      "Select a Company workspace for People access.",
    );
  try {
    const client = createNativePeopleRelationshipsClient(
      nativePeopleRelationshipsConfiguration(raw),
    );
    const context = relationshipsContext(actor, holdingSlug);
    return command.kind === "preview"
      ? await client.preview(request.headers, context, command.change)
      : await client.apply(
          request.headers,
          context,
          command.token,
          command.key,
        );
  } catch (error) {
    const failure = nativePeopleRelationshipsFailure(error);
    if (failure) throw new ApiError(failure.status, failure.code, failure.message);
    throw error;
  }
}

/** Only the native preview/apply commands are ported. The GET snapshot read
 * has no Rust HTTP client (the Rust snapshot route is not wrapped by a
 * TypeScript client), so every GET and unknown path fails closed with 404. */
async function handle(
  request: Request,
  { params }: { params: Promise<{ holdingSlug: string; path?: string[] }> },
) {
  const { holdingSlug, path = [] } = await params;
  const route = path.join("/");
  if (request.method !== "POST" || (route !== "preview" && route !== "apply"))
    return errorResponse(new ApiError(404, "NOT_FOUND", "Not found."));
  try {
    const { actor } = await iamContext(holdingSlug);
    sameOrigin(request);
    const input = (await request.json()) as Record<string, unknown>;
    const key = request.headers.get("Idempotency-Key") ?? "";
    const result =
      route === "preview"
        ? await relationshipsCommand(actor, holdingSlug, request, {
            kind: "preview",
            change: input.change,
          })
        : await relationshipsCommand(actor, holdingSlug, request, {
            kind: "apply",
            token: z.string().uuid().parse(input.previewToken),
            key,
          });
    return Response.json(canonicalDestinationLinks({ data: result }));
  } catch (error) {
    return errorResponse(error);
  }
}

export { handle as GET, handle as POST };
