import { iamContext, type IamActor } from "@erpx/identity-access-server/public/iam-context";
import { nativeIamAvailable, nativeIamCommand } from "@erpx/identity-access-server/public/native-iam";
import { nativeDirectoryConnectionAvailable, nativeDirectoryConnectionCommand } from "@erpx/identity-access-server/public/native-directory-connection";
import {
  createNativeIamAssignmentsClient,
  nativeIamAssignmentsConfiguration,
  nativeIamAssignmentsFailure,
  NativeIamAssignmentsError,
  type NativeIamPageContext,
} from "@erpx/identity-access-server/public/native-iam-assignments";
import {
  nativeUserManagementAvailable,
  nativeUserManagementDecideReview,
  nativeUserManagementPreview,
  nativeUserManagementSave,
} from "@erpx/identity-access-server/public/native-user-management";
import {
  createNativePeopleRelationshipsClient,
  nativePeopleRelationshipsAvailable,
  nativePeopleRelationshipsConfiguration,
  nativePeopleRelationshipsFailure,
  type NativePeopleRelationshipsContext,
} from "@erpx/identity-access-server/public/native-people-relationships";
import {
  createNativePeopleAccessClient,
  nativePeopleAccessAvailable,
  nativePeopleAccessFailure,
} from "@erpx/identity-access-server/public/native-people-grants";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import { canonicalDestinationLinks } from "@erpx/work-projection-ui/lib/destination-links";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { z } from "zod";

export const dynamic = "force-dynamic";

const versionInput = z.object({
  expectedVersion: z.number().int().positive(),
  reason: z.string().trim().min(3).max(1000).default("Administrator action"),
});

function nativePath(path: string[]): string | null {
  if (path[0] === "roles" && path.length === 1) return "roles";
  if (path[0] === "reviews" && path[2] === "decide" && typeof path[1] === "string")
    return `reviews/${encodeURIComponent(path[1])}/decide`;
  if (path[0] === "access-reviews") {
    if (path.length === 1) return "access-reviews";
    if (path[2] === "cancel" && typeof path[1] === "string")
      return `access-reviews/${encodeURIComponent(path[1])}/cancel`;
  }
  if (path[0] === "access-review-items" && path[2] === "decide" && typeof path[1] === "string")
    return `access-review-items/${encodeURIComponent(path[1])}/decide`;
  return null;
}

function nativeConnection(path: string[]): { operation: string; id: string | null } | null {
  if (path[0] !== "connections") return null;
  if (path.length === 1) return { operation: "save", id: null };
  if (path.length === 3 && ["test", "activate", "disable"].includes(path[2]!))
    return { operation: path[2]!, id: path[1]! };
  return null;
}

function sameOrigin(request: Request) {
  const origin = request.headers.get("origin");
  if (origin && origin !== requestPublicOrigin(request))
    throw new ApiError(
      403,
      "ORIGIN_FORBIDDEN",
      "Use the ERPX application to submit this request.",
    );
}

async function nativeAssignmentRevoke(
  actor: IamActor,
  holdingSlug: string,
  request: Request,
  id: string,
  version: number,
  reason: string,
  key: string,
) {
  const raw = process.env.ERPX_NATIVE_IDENTITY_ACCESS_CONFIG;
  if (!raw || actor.platform)
    throw new ApiError(
      503,
      "NATIVE_IAM_REQUIRED",
      "This IAM command requires the native owner service.",
    );
  if (!/^[A-Za-z0-9:_.-]{8,180}$/.test(key))
    throw new ApiError(
      422,
      "COMMAND_KEY_REQUIRED",
      "A valid Idempotency-Key is required.",
    );
  if (!actor.holdingId || !actor.authority || !actor.iam)
    throw new NativeIamAssignmentsError("NATIVE_IAM_ASSIGNMENTS_CONTEXT_CHANGED");
  const page: NativeIamPageContext = {
    userId: actor.userId,
    holdingId: actor.holdingId,
    holdingSlug,
    companyId: actor.companyId,
    branchId: actor.branchId,
    departmentId: actor.departmentId,
    assignmentId: actor.assignmentId,
    role: actor.role,
    assignmentScope: actor.scopeKind,
    authority: actor.authority,
    iam: { permissions: actor.iam.permissions },
  };
  try {
    const client = createNativeIamAssignmentsClient(
      nativeIamAssignmentsConfiguration(raw),
    );
    return await client.revoke(
      request.headers,
      page,
      id,
      JSON.stringify({ expectedVersion: version, reason }),
      key,
      {
        holdingSlug,
        expected: {
          companyId: page.companyId,
          assignmentId: page.assignmentId,
          revision: page.authority.revision,
          assignmentVersion: page.authority.assignmentVersion,
        },
      },
    );
  } catch (error) {
    const failure = nativeIamAssignmentsFailure(error);
    if (failure) throw new ApiError(failure.status, failure.code, failure.message);
    throw error;
  }
}

function peopleContext(
  actor: IamActor,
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

async function nativePeopleRelationships(
  actor: IamActor,
  holdingSlug: string,
  request: Request,
  kind: "preview" | "apply",
  input: { change?: unknown; previewToken?: string },
  key: string,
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
    const context = peopleContext(actor, holdingSlug);
    return kind === "preview"
      ? await client.preview(request.headers, context, input.change)
      : await client.apply(
          request.headers,
          context,
          z.string().uuid().parse(input.previewToken),
          key,
        );
  } catch (error) {
    const failure = nativePeopleRelationshipsFailure(error);
    if (failure) throw new ApiError(failure.status, failure.code, failure.message);
    throw error;
  }
}

async function nativePeopleAccess(
  actor: IamActor,
  holdingSlug: string,
  request: Request,
  kind: "preview" | "apply",
  input: { change?: unknown; previewToken?: string },
  key: string,
) {
  const raw = process.env.ERPX_NATIVE_IDENTITY_ACCESS_CONFIG;
  if (!nativePeopleAccessAvailable() || !raw)
    throw new ApiError(
      503,
      "NATIVE_PEOPLE_ACCESS_REQUIRED",
      "This People access command requires the native owner service.",
    );
  if (actor.platform || !actor.authority || !actor.iam || !actor.holdingId)
    throw new ApiError(
      403,
      "COMPANY_SCOPE_REQUIRED",
      "Select a Company workspace for People access.",
    );
  if (kind === "apply" && !/^[A-Za-z0-9:_.-]{8,180}$/.test(key))
    throw new ApiError(
      422,
      "COMMAND_KEY_REQUIRED",
      "A valid Idempotency-Key is required.",
    );
  try {
    const client = createNativePeopleAccessClient(
      nativePeopleRelationshipsConfiguration(raw),
    );
    const context = peopleContext(actor, holdingSlug);
    return kind === "preview"
      ? await client.preview(request.headers, context, input.change)
      : await client.apply(
          request.headers,
          context,
          z.string().uuid().parse(input.previewToken),
          key,
        );
  } catch (error) {
    const failure = nativePeopleAccessFailure(error);
    if (failure) throw new ApiError(failure.status, failure.code, failure.message);
    throw error;
  }
}

async function handle(
  request: Request,
  { params }: { params: Promise<{ holdingSlug: string; path?: string[] }> },
) {
  const p = await params;
  const connection = p.path ? nativeConnection(p.path) : null;
  if (request.method === "POST" && connection) {
    if (!nativeDirectoryConnectionAvailable())
      return errorResponse(
        new ApiError(
          503,
          "NATIVE_DIRECTORY_CONNECTION_REQUIRED",
          "This Directory connection command requires the native owner service.",
        ),
      );
    const key = request.headers.get("Idempotency-Key");
    if (!key)
      return errorResponse(
        new ApiError(422, "IDEMPOTENCY_KEY_REQUIRED", "Idempotency-Key is required."),
      );
    const body = await request.json().catch(() => null);
    const data = await nativeDirectoryConnectionCommand(
      request,
      p.holdingSlug,
      connection.operation,
      connection.id,
      body,
      key,
    );
    return Response.json({ data }, { headers: { "Cache-Control": "no-store" } });
  }
  const native = p.path ? nativePath(p.path) : null;
  if (request.method === "POST" && native) {
    if (!nativeIamAvailable())
      return errorResponse(
        new ApiError(
          503,
          "NATIVE_IAM_REQUIRED",
          "This IAM command requires the native owner service.",
        ),
      );
    const body = await request.json().catch(() => null);
    const data = await nativeIamCommand(request, p.holdingSlug, native, body);
    return Response.json({ data }, { headers: { "Cache-Control": "no-store" } });
  }
  const path = p.path ?? [];
  const rewired =
    request.method === "POST" &&
    ((path[0] === "user-management" && path.length === 2 &&
      (path[1] === "preview" || path[1] === "save")) ||
      (path[0] === "reviews" && path.length === 2 && typeof path[1] === "string") ||
      (path[0] === "assignments" && path.length === 3 && path[2] === "revoke") ||
      ((path[0] === "people-relationships" || path[0] === "people-access") &&
        path.length === 2 &&
        (path[1] === "preview" || path[1] === "apply")));
  if (rewired) {
    try {
      const { actor } = await iamContext(p.holdingSlug);
      sameOrigin(request);
      const input = await request.json();
      const key = request.headers.get("Idempotency-Key") ?? "";
      let data: unknown;
      if (path[0] === "user-management") {
        if (!nativeUserManagementAvailable())
          throw new ApiError(
            503,
            "NATIVE_USER_MANAGEMENT_REQUIRED",
            "The native user-management service is unavailable.",
          );
        data =
          path[1] === "preview"
            ? await nativeUserManagementPreview(request.headers, p.holdingSlug, input?.change)
            : await nativeUserManagementSave(
                request.headers,
                p.holdingSlug,
                input?.change,
                z.string().parse(input?.previewToken),
                key,
              );
      } else if (path[0] === "people-relationships") {
        data = await nativePeopleRelationships(
          actor,
          p.holdingSlug,
          request,
          path[1] === "preview" ? "preview" : "apply",
          input ?? {},
          key,
        );
      } else if (path[0] === "people-access") {
        data = await nativePeopleAccess(
          actor,
          p.holdingSlug,
          request,
          path[1] === "preview" ? "preview" : "apply",
          input ?? {},
          key,
        );
      } else if (path[0] === "reviews") {
        if (!nativeUserManagementAvailable())
          throw new ApiError(
            503,
            "NATIVE_USER_MANAGEMENT_REQUIRED",
            "The native user-management service is unavailable.",
          );
        data = await nativeUserManagementDecideReview(
          request.headers,
          p.holdingSlug,
          path[1]!,
          input,
          key,
        );
      } else {
        const v = versionInput.parse(input);
        data = await nativeAssignmentRevoke(
          actor,
          p.holdingSlug,
          request,
          path[1]!,
          v.expectedVersion,
          v.reason,
          key,
        );
      }
      return Response.json(canonicalDestinationLinks({ data }));
    } catch (error) {
      return errorResponse(error);
    }
  }
  return errorResponse(
    new ApiError(
      503,
      "NATIVE_IAM_REQUIRED",
      "This IAM request requires the native owner service.",
    ),
  );
}
export { handle as GET, handle as POST };
