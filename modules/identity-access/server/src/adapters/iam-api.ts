import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import { nativePrepare } from '@erpx/identity-access-server/public/native-identity-write';
import { executeNativeAll, executeNativeFirst, executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_API_USER_ASSIGNMENT_COMPANY, PC_API_USER_ASSIGNMENT_PLATFORM, PC_API_USER_GRANT_LOCKS_COMPANY, PC_API_USER_GRANT_LOCKS_PLATFORM, PC_BETA_TEAM_INVITATION_ACTIVE, PC_DIRECTORY_REVOKE_COMPANY, PC_DIRECTORY_REVOKE_PLATFORM, PC_MEMBER_LOCK, PC_MFA_ENABLED_PROBE, PC_PENDING_INVITATION_PROBE, PC_POLICY_GRANT_REVIEW_PROBE, PC_SAME_PERSON_QUERY, PC_SESSION_EXISTS, PC_SESSION_IDS_BY_USER, PC_SUSPENDED_MEMBER_PROBE, planIdentityControlRead } from './native-control-read-plan';
import type { QueryResult } from 'pg';
import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {identitySnapshotSources as manageerpxSnapshotSources} from '@erpx/manage-erpx-server/public/identity-snapshot-sources';
import {identitySnapshotSources as organizationSnapshotSources} from '@erpx/organization-server/public/identity-snapshot-sources';
import { applyProvisioningReview } from "@erpx/identity-access-server/public/technology";
import { applyLifecycleReview } from "@erpx/people-payroll-server/public/people-lifecycle";
import { inspectIamAccess, inspectorInput } from "@erpx/identity-access-server/public/iam-inspector";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import { nativeUserManagementAvailable, nativeUserManagementDecideReview, nativeUserManagementPreview, nativeUserManagementSave } from "@erpx/identity-access-server/public/native-user-management";
import { nativeEmergencyAccess } from "@erpx/identity-access-server/adapters/native-recovery";
import "server-only";
import { peopleRelationshipsSnapshot, peopleAccessSnapshot } from "@erpx/identity-access-server/public/people-access";
import {
  createNativePeopleRelationshipsClient,
  nativePeopleRelationshipsAvailable,
  nativePeopleRelationshipsConfiguration,
  nativePeopleRelationshipsFailure,
  type NativePeopleRelationshipsContext,
} from "../public/native-people-relationships";
import {
  createNativePeopleAccessClient,
  nativePeopleAccessAvailable,
  nativePeopleAccessFailure,
} from "../public/native-people-grants";
import { z } from "zod";
import { currentSession,requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import {bindIamReviewEvidence,bindIamMigrationEvidence} from "@erpx/platform-administration-server/public/system-evidence";
import { iamContext } from "@erpx/identity-access-server/public/iam-context";
import {grantIamAccess,grantInput,proposeIamReview,revokeIamAssignment,decideIamReview,reviewInput} from "@erpx/identity-access-server/public/iam-service";
import {iamOverview,iamAuditHistory} from '@erpx/identity-access-server/public/iam-service-reads';
import {validateIamGrant} from '@erpx/identity-access-server/public/iam-grants';
import {proposeMapping,mappingInput} from "@erpx/identity-access-server/public/directory-mapping";
import {
  prepareMigration,
  migrationInput,
  applyMigration,
  proposeEmergency,
  applyEmergency,
} from "@erpx/identity-access-server/public/iam-migrations";
import { requireFreshMfa } from "@erpx/identity-access-server/public/iam-mfa";
import {nativeAccountHttp} from "@erpx/identity-access-server/public/native-account-http";
import { nativeIamSessionProbe } from './native-iam-session-probe';
import { nativeAccountSecurityRead } from '@erpx/identity-access-server/adapters/native-account-security';
import { productHostForHost } from '@erpx/platform-runtime-ui/lib/product-hosts';
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { iamCommand } from "@erpx/identity-access-server/public/iam-transactions";
import { runtimeEnv, activeHoldingBindings } from "../../../../../platform/runtime/server/src/public/runtime";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { iamPermission } from "@erpx/identity-access-server/public/iam-context";
import {
  createNativeIamAssignmentsClient,
  nativeIamAssignmentsFailure,
  nativeIamAssignmentsConfiguration,
  NativeIamAssignmentsError,
  type NativeIamPageContext,
} from "../public/native-iam-assignments";

const versionInput = z.object({
  expectedVersion: z.number().int().positive(),
  reason: z.string().trim().min(3).max(1000).default("Administrator action"),
});
function sameOrigin(request: Request) {
  const origin = request.headers.get("origin");
  if (origin && origin !== requestPublicOrigin(request))
    throw new ApiError(
      403,
      "ORIGIN_FORBIDDEN",
      "Use the ERPX application to submit this request.",
    );
}

async function nativeIamAssignmentRevoke(
  actor: {
    userId: string;
    holdingId: string | null;
    companyId: string;
    branchId: string | null;
    departmentId: string | null;
    assignmentId: string;
    role: string;
    scopeKind: string;
    platform: boolean;
    authority?: { revision: number; assignmentVersion: number };
    iam?: { permissions: readonly string[] };
  },
  holdingSlug: string | null,
  request: Request,
  id: string,
  version: number,
  reason: string,
  key: string,
) {
  if (process.env.ERPX_NATIVE_IDENTITY_ACCESS_CONFIG === undefined || actor.platform)
    return undefined;
  if (!/^[A-Za-z0-9:_.-]{8,180}$/.test(key))
    throw new ApiError(
      422,
      "COMMAND_KEY_REQUIRED",
      "A valid Idempotency-Key is required.",
    );
  if (!holdingSlug || !actor.holdingId || !actor.authority || !actor.iam)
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
  const raw = process.env.ERPX_NATIVE_IDENTITY_ACCESS_CONFIG;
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
/**
 * Single-sign-in revoke on the Account audience via the native
 * account_security HTTP owner (`POST /api/v1/account/security`). The fresh
 * seed read supplies the CAS accountKey/revision; the native transaction
 * re-checks fresh MFA, deletes the whole sign-in family, and writes the
 * receipt and audit. A raw session id is not a family handle and cannot be
 * mapped from the seed, so it fails closed instead of falling back to
 * TypeScript writes. Holding-host callers keep the retained path below.
 */
async function nativeAccountSecurityRevoke(request: Request, id: string) {
  const seed = await nativeAccountSecurityRead(request.headers);
  if (!seed.families.some((family) => family.handle === id))
    throw new ApiError(
      503,
      "ACCOUNT_SESSION_FAMILY_REQUIRED",
      "Reload Account security and revoke this sign-in there.",
    );
  const host = request.headers.get("host")!;
  const headers = new Headers({
    host,
    accept: "application/json",
    "content-type": "application/json",
    "cache-control": "no-cache",
  });
  const cookie = request.headers.get("cookie");
  if (cookie) headers.set("cookie", cookie);
  const origin = request.headers.get("origin");
  if (origin) headers.set("origin", origin);
  const key = request.headers.get("idempotency-key");
  if (key) headers.set("idempotency-key", key);
  const body = JSON.stringify({
    accountKey: seed.accountKey,
    expectedRevision: seed.revision,
    scope: "family",
    family: id,
    reason: "Revoke session from account IAM",
  });
  const response = await nativeAccountHttp(
    new Request(`https://${host}/api/v1/account/security`, {
      method: "POST",
      headers,
      body,
      cache: "no-store",
      redirect: "error",
    }),
  );
  let value: unknown;
  try {
    value = JSON.parse(await response.text());
  } catch {
    value = null;
  }
  if (!response.ok) {
    const record =
      value && typeof value === "object" && !Array.isArray(value)
        ? (value as Record<string, unknown>)
        : undefined;
    const error =
      record?.error && typeof record.error === "object" && !Array.isArray(record.error)
        ? (record.error as Record<string, unknown>)
        : undefined;
    const code =
      typeof error?.code === "string" && /^[A-Z0-9_]{3,80}$/.test(error.code)
        ? error.code
        : "NATIVE_ACCOUNT_SECURITY_UNAVAILABLE";
    const message =
      typeof error?.message === "string" && error.message.length <= 1000
        ? error.message
        : "The Account security request could not be completed.";
    throw new ApiError(response.status, code, message);
  }
  const data =
    value && typeof value === "object" && !Array.isArray(value)
      ? (value as Record<string, unknown>).data
      : undefined;
  const row =
    data && typeof data === "object" && !Array.isArray(data)
      ? (data as Record<string, unknown>)
      : undefined;
  if (
    !row ||
    row.revoked !== true ||
    !Number.isSafeInteger(row.count) ||
    typeof row.reauthenticate !== "boolean"
  )
    throw new ApiError(
      503,
      "NATIVE_ACCOUNT_SECURITY_RESPONSE_INVALID",
      "The Account security response did not match its contract.",
    );
  return { revoked: true };
}
export async function iamAccountApi(request: Request, path: string[]) {
  if(path.join('/')==='mfa/enroll'||path.join('/')==='mfa/verify'){
    // Static logical path from this owned entry, independent of the external
    // Holding namespace. Rust owns authentication, rate/counter and writes.
    const url=new URL(request.url);url.pathname='/api/v1/account/iam/'+path.join('/');
    return nativeAccountHttp(new Request(url,request));
  }
  try {
    sameOrigin(request);
    const { session } = await currentSession(),
      actor = { userId: session.user.id, sessionId: session.session.id };
    if (request.method === "GET") {
      if (path.join("/") === "emergency/active")
        return Response.json(
          canonicalDestinationLinks({ data: await nativeEmergencyAccess.active(request) }),
          { headers: { "Cache-Control": "no-store" } },
        );
      // Account audience reads MFA state from the native account_security
      // seed (fail-closed when unconfigured); Holding audiences keep the
      // native-plan probe because the personal security read is
      // Account-audience only.
      const accountAudience = productHostForHost(request.headers.get("host")) === "account";
      const env = accountAudience ? null : await runtimeEnv();
      return Response.json(
        canonicalDestinationLinks({
          data: {
            mfaEnabled: accountAudience
              ? (await nativeAccountSecurityRead(request.headers)).mfaEnabled
              : !!await executeNativeFirst(env!.CONTROL_DB, await planIdentityControlRead(PC_MFA_ENABLED_PROBE, [actor.userId])),
            sessions: await nativeIamSessionProbe(
              { userId: actor.userId },
              request.headers,
            ),
            currentSessionId: actor.sessionId,
          },
        }),
        { headers: { "Cache-Control": "no-store" } },
      );
    }
    const input = await request.json();
    if (path.join("/") === "emergency/activate")
      return Response.json(canonicalDestinationLinks({
        data: await nativeEmergencyAccess.activate(
          request,
          request.headers.get("Idempotency-Key") ?? "",
          input,
        ),
      }));
    if (path.join("/") === "emergency/revoke")
      return Response.json(canonicalDestinationLinks({
        data: await nativeEmergencyAccess.revoke(
          request,
          request.headers.get("Idempotency-Key") ?? "",
          input,
        ),
      }));
    if (path.join("/") === "sessions/revoke") {
      const id = z.object({ id: z.string().min(1) }).parse(input).id;
      if (productHostForHost(request.headers.get("host")) === "account") {
        // Native account_security HTTP owns fresh-MFA, revision CAS, the
        // family deletion, receipt and audit; no TypeScript write fallback
        // on the Account audience.
        return Response.json(
          canonicalDestinationLinks({
            data: await nativeAccountSecurityRevoke(request, id),
          }),
        );
      }
      await requireFreshMfa(actor);
      const env = await runtimeEnv();
      if (
        await executeNativeFirst(
          env.CONTROL_DB,
          await planIdentityControlRead(PC_SESSION_EXISTS, [id, actor.userId]),
        )
      ) {
        for (const _holding of await activeHoldingBindings())
          await nativePrepare("w_52777ef4470d")
            .bind(id, Date.now(), actor.userId)
            .run();
        await nativePrepare("w_1a1bf71b659f")
          .bind(id, actor.userId, Date.now())
          .run();
      }
      await nativePrepare("w_0668ea9cd0dd")
        .bind(id, actor.userId)
        .run();
      return Response.json(canonicalDestinationLinks({ data: { revoked: true } }));
    }
    throw new ApiError(404, "NOT_FOUND", "Account action not found.");
  } catch (error) {
    return errorResponse(error);
  }
}
function csvCell(value: unknown) {
  const s = String(value ?? "");
  return (
    '"' + (/^[=+@\-\t\r]/.test(s) ? "'" : "") + s.replaceAll('"', '""') + '"'
  );
}
function nativePeopleRelationshipsContext(
  actor: {
    userId: string;
    holdingId: string | null;
    companyId: string;
    branchId: string | null;
    departmentId: string | null;
    assignmentId: string;
    role: string;
    scopeKind: string;
    platform: boolean;
    authority?: { revision: number; assignmentVersion: number };
    iam?: { permissions: readonly string[] };
  },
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
async function nativePeopleRelationshipsCommand(
  actor: Parameters<typeof nativePeopleRelationshipsContext>[0],
  holdingSlug: string | null,
  request: Request,
  command: { kind: "preview"; change: unknown } | { kind: "apply"; token: string; key: string },
) {
  const raw = process.env.ERPX_NATIVE_IDENTITY_ACCESS_CONFIG;
  if (!nativePeopleRelationshipsAvailable() || !raw || !holdingSlug)
    throw new ApiError(
      503,
      "NATIVE_PEOPLE_RELATIONSHIPS_REQUIRED",
      "This People relationship command requires the native owner service.",
    );
  if (actor.platform || !actor.authority || !actor.iam || !actor.holdingId)
    throw new ApiError(403, "COMPANY_SCOPE_REQUIRED", "Select a Company workspace for People access.");
  try {
    const client = createNativePeopleRelationshipsClient(
      nativePeopleRelationshipsConfiguration(raw),
    );
    const context = nativePeopleRelationshipsContext(actor, holdingSlug);
    return command.kind === "preview"
      ? await client.preview(request.headers, context, command.change)
      : await client.apply(request.headers, context, command.token, command.key);
  } catch (error) {
    const failure = nativePeopleRelationshipsFailure(error);
    if (failure) throw new ApiError(failure.status, failure.code, failure.message);
    throw error;
  }
}
async function nativePeopleAccessCommand(
  actor: Parameters<typeof nativePeopleRelationshipsContext>[0],
  holdingSlug: string | null,
  request: Request,
  command: { kind: "preview"; change: unknown } | { kind: "apply"; token: string; key: string },
) {
  const raw = process.env.ERPX_NATIVE_IDENTITY_ACCESS_CONFIG;
  if (!nativePeopleAccessAvailable() || !raw || !holdingSlug)
    throw new ApiError(
      503,
      "NATIVE_PEOPLE_ACCESS_REQUIRED",
      "This People access command requires the native owner service.",
    );
  if (actor.platform || !actor.authority || !actor.iam || !actor.holdingId)
    throw new ApiError(403, "COMPANY_SCOPE_REQUIRED", "Select a Company workspace for People access.");
  if (command.kind === "apply" && !/^[A-Za-z0-9:_.-]{8,180}$/.test(command.key))
    throw new ApiError(422, "COMMAND_KEY_REQUIRED", "A valid Idempotency-Key is required.");
  try {
    const client = createNativePeopleAccessClient(
      nativePeopleRelationshipsConfiguration(raw),
    );
    const context = nativePeopleRelationshipsContext(actor, holdingSlug);
    return command.kind === "preview"
      ? await client.preview(request.headers, context, command.change)
      : await client.apply(request.headers, context, command.token, command.key);
  } catch (error) {
    const failure = nativePeopleAccessFailure(error);
    if (failure) throw new ApiError(failure.status, failure.code, failure.message);
    throw error;
  }
}
export async function iamApi(
  request: Request,
  holdingSlug: string | null,
  path: string[],
) {
  try {
    const { db: raw, actor } = await iamContext(holdingSlug),
      db = raw,
      route = path.join("/"),
      key = request.headers.get("Idempotency-Key") ?? "";
    if (request.method === "GET") {
      if (route === "people-relationships") return Response.json({ data: await peopleRelationshipsSnapshot(db, actor) }, { headers: { "Cache-Control": "private, no-store" } });
      if (route === "people-access") return Response.json(canonicalDestinationLinks({ data: await peopleAccessSnapshot(db, actor) }), { headers: { "Cache-Control": "no-store" } });
      if (route === "audit") {
        const params = new URL(request.url).searchParams;
        return Response.json(
          canonicalDestinationLinks({
            data: await iamAuditHistory(
              db,
              actor,
              params.get("search") ?? "",
              params.get("cursor") ?? undefined,
            ),
          }),
          { headers: { "Cache-Control": "no-store" } },
        );
      }
      const data = await iamOverview(db, actor, route === "my-access");
      if (route === "matrix/export") {
        requirePermission(actor, iamPermission(actor, "iam.export"));
        const ids = new URL(request.url).searchParams.getAll("assignment");
        if (!ids.length || ids.length > 12)
          throw new ApiError(
            422,
            "EXPORT_SELECTION_REQUIRED",
            "Select one to twelve assignments.",
          );
        const lines = [
          [
            "User",
            "Assignment",
            "Permission",
            "Decision",
            "Role",
            "Scope",
            "Expires",
            "Policy revision",
            "Reason",
            "Conditions",
          ],
        ];
        for (const entry of data.decisions.filter((d) =>
          ids.includes(d.assignmentId),
        ))
          for (const d of entry.decisions)
            lines.push([
              entry.userId,
              entry.assignmentId,
              d.permission,
              d.result,
              d.role,
              d.scope ?? "",
              String(d.expiresAt ?? ""),
              String(d.revision),
              d.reasons.join("; "),
              d.conditions.join("; "),
            ]);
        await nativePrepare("w_e130d1b143d2")
          .bind(
            crypto.randomUUID(),
            actor.companyId,
            actor.userId,
            actor.assignmentId,
            "matrix.export",
            actor.companyId,
            JSON.stringify({ assignments: ids, rows: lines.length - 1 }),
            Date.now(),
          )
          .run();
        return new Response(
          lines.map((row) => row.map(csvCell).join(",")).join("\r\n"),
          {
            headers: {
              "Content-Type": "text/csv; charset=utf-8",
              "Content-Disposition": 'attachment; filename="erpx-access.csv"',
              "Cache-Control": "no-store",
            },
          },
        );
      }
      if (route === "inspector") {
        const params = Object.fromEntries(new URL(request.url).searchParams);
        for (const k of Object.keys(params))
          if (params[k] === "") delete params[k];
        return Response.json(
          canonicalDestinationLinks({
            data: await inspectIamAccess(
              raw,
              actor,
              inspectorInput.parse(params),
            ),
          }),
          { headers: { "Cache-Control": "no-store" } },
        );
      }
      return Response.json(
        canonicalDestinationLinks({ data }),
        { headers: { "Cache-Control": "no-store" } },
      );
    }
    sameOrigin(request);
    const input = await request.json();
    let result: unknown;
    if (route === "people-relationships/preview") result = await nativePeopleRelationshipsCommand(actor, holdingSlug, request, { kind: "preview", change: input.change });
    else if (route === "people-relationships/apply") result = await nativePeopleRelationshipsCommand(actor, holdingSlug, request, { kind: "apply", token: z.string().uuid().parse(input.previewToken), key });
    else if (route === "people-access/preview") result = await nativePeopleAccessCommand(actor, holdingSlug, request, { kind: "preview", change: input.change });
    else if (route === "people-access/apply") result = await nativePeopleAccessCommand(actor, holdingSlug, request, { kind: "apply", token: z.string().uuid().parse(input.previewToken), key });
    else if(holdingSlug&&path.length===3&&path[2]==='evidence'&&path[0]==='reviews')
      result=await bindIamReviewEvidence(db,await requireWorkContext(holdingSlug),path[1],input,key);
    else if(holdingSlug&&path.length===3&&path[2]==='evidence'&&path[0]==='migrations')
      result=await bindIamMigrationEvidence(db,await requireWorkContext(holdingSlug),path[1],input,key);
    else if (holdingSlug && path[0] === "user-management" && ["preview", "save"].includes(path[1])) {
      if (!nativeUserManagementAvailable())
        throw new ApiError(503, "NATIVE_USER_MANAGEMENT_REQUIRED", "The native user-management service is unavailable.");
      result =
        path[1] === "preview"
          ? await nativeUserManagementPreview(request.headers, holdingSlug, input.change)
          : await nativeUserManagementSave(
              request.headers,
              holdingSlug,
              input.change,
              z.string().parse(input.previewToken),
              key,
            );
    }
    else if (route === "assignments")
      result = await grantIamAccess(db, actor, grantInput.parse(input), key);
    else if (path[0] === "assignments" && path[2] === "revoke") {
      const v = versionInput.parse(input);
      result =
        (await nativeIamAssignmentRevoke(
          actor,
          holdingSlug,
          request,
          path[1],
          v.expectedVersion,
          v.reason,
          key,
        )) ??
        (await revokeIamAssignment(
          db,
          actor,
          path[1],
          v.expectedVersion,
          v.reason,
          key,
        ));
    } else if (route === "mappings")
      result = await proposeMapping(db, actor, mappingInput.parse(input), key);
    else if (path[0] === "mappings" && path[2] === "revoke") {
      const v = versionInput.parse(input);
      result = await iamCommand(
        db,
        actor,
        key,
        "mapping.revoke",
        { id: path[1], ...v },
        "iam.manage",
        async (c) => {
          const changed = await nativeIdentityWrite("w_477f64b8b491", [
              path[1],
              actor.companyId,
              v.expectedVersion,
              actor.scopeNodeId,
              ["holding", "platform"].includes(actor.scopeKind),
            ]);
          if (!changed.rows)
            throw new ApiError(
              409,
              "MAPPING_CHANGED",
              "The mapping changed or is outside your scope.",
            );
          const plan = await planIdentityControlRead(actor.platform ? PC_DIRECTORY_REVOKE_PLATFORM : PC_DIRECTORY_REVOKE_COMPANY, [Date.now(), path[1]]);
          await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan);
          return { revoked: true };
        },
      );
    } else if (route === "migrations")
      result = await prepareMigration(
        db,
        actor,
        migrationInput.parse(input),
        key,
      );
    else if (route === "emergency")
      result = await proposeEmergency(
        db,
        actor,
        z.object({ userId: z.string() }).parse(input).userId,
        key,
      );
    else if (path[0] === "reviews" && path[1] && holdingSlug && nativeUserManagementAvailable() && await executeNativeFirst(db, await planIdentityControlRead(PC_POLICY_GRANT_REVIEW_PROBE, [path[1], actor.companyId])))
      result = await nativeUserManagementDecideReview(request.headers, holdingSlug, path[1], reviewInput.parse(input), key);
    else if (path[0] === "reviews" && path[1])
      {
      let directoryOperation: Record<string, unknown> | undefined;
      result = await decideIamReview(
        db,
        actor,
        path[1],
        reviewInput.parse(input),
        key,
        async (c, kind, p) => {
          if (!actor.platform && kind === "people.provision.grant") return applyProvisioningReview(c,actor,p);
          if (!actor.platform && kind === "directory.operation") { directoryOperation = p as Record<string, unknown>; return; }
          if (!actor.platform && kind.startsWith("people.lifecycle.")) return applyLifecycleReview(c, actor, kind, p);
          if (kind === "identity.restore") {
            if (
              p.userId === actor.userId ||
              (
                await executeNativeQuery<QueryResult<{ same: boolean }>>(c, await planIdentityControlRead(PC_SAME_PERSON_QUERY, [
                  p.userId,
                  actor.userId,
                  actor.companyId,
                ]))
              ).rows[0].same
            )
              throw new ApiError(
                403,
                "SELF_ACCESS_CHANGE",
                "Another person must approve your restoration.",
              );
            const changed = await nativeIdentityWrite("w_d0707ba38dc2", [actor.companyId, p.userId, p.version]);
            if (!changed.rows)
              throw new ApiError(
                409,
                "IDENTITY_CHANGED",
                "The suspended identity changed.",
              );
            return;
          }
          if (kind === "beta.invitation") {
            const invitationPlan = await planIdentityControlRead(PC_BETA_TEAM_INVITATION_ACTIVE, [p.invitationId, actor.companyId, Date.now()]);
            const invitation = (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, invitationPlan)).rowCount;
            if (!invitation)
              throw new ApiError(
                409,
                "INVITATION_UNAVAILABLE",
                "The invitation expired or was revoked.",
              );
            for (const grant of z.array(grantInput).parse(p.grants))
              await validateIamGrant(c, actor, grant, String(p.parentId));
            return;
          }
          if (kind === "invitation.authorize") {
            const invitation = await executeNativeFirst(
              (await runtimeEnv()).CONTROL_DB,
              await planIdentityControlRead(PC_PENDING_INVITATION_PROBE, [p.invitationId, actor.companyId, Date.now()]),
            );
            if (!invitation)
              throw new ApiError(
                409,
                "INVITATION_UNAVAILABLE",
                "This invitation expired or was revoked.",
              );
            await validateIamGrant(
              c,
              actor,
              grantInput.parse(p),
              String(p.parentId),
            );
            return;
          }
          if (kind === "migration.activate") return applyMigration(c, actor, p);
          if (kind === "emergency.designate")
            return applyEmergency(c, actor, p);
          throw new ApiError(409, "REVIEW_UNSUPPORTED", "The review kind is not supported here.");
        },
        async (c, kind, p) => {
          if (!actor.platform && kind === "people.provision.grant") return applyProvisioningReview(c,actor,p,"reject");
          if (!actor.platform && kind === "directory.operation") { directoryOperation = p as Record<string, unknown>; return; }
          if (!actor.platform && kind.startsWith("people.lifecycle."))
            await applyLifecycleReview(c, actor, kind, p, "reject");
        },
      );
      if (directoryOperation && holdingSlug) {
        // The review decision committed above. Queue the reviewed Directory
        // operation natively; a transport failure leaves it recoverable by the
        // native worker, which sweeps approved pending reviews.
        const { nativeDirectoryOperationsAvailable, nativeDirectoryOperationsReview } = await import("@erpx/identity-access-server/adapters/native-directory-operations");
        const parsed = reviewInput.parse(input);
        if (nativeDirectoryOperationsAvailable())
          try {
            await nativeDirectoryOperationsReview(
              request.headers,
              holdingSlug,
              { ...directoryOperation, decision: parsed.decision },
              key + ":directory",
            );
          } catch {}
      }
      }
    else if (path[0] === "users" && path[2] === "sessions") {
      const userId = path[1];
      result = await iamCommand(
        db,
        actor,
        key,
        "user.sessions.revoke",
        { userId },
        "iam.manage",
        async (c) => {
          if (!["holding", "platform"].includes(actor.scopeKind))
            throw new ApiError(
              403,
              "COMPANY_SCOPE_REQUIRED",
              "Session revocation requires company scope.",
            );
          const target = (
            await executeNativeQuery<QueryResult<Record<string, unknown>>>(
              c,
              await planIdentityControlRead(actor.platform ? PC_API_USER_ASSIGNMENT_PLATFORM : PC_API_USER_ASSIGNMENT_COMPANY, actor.platform ? [userId] : [userId, actor.companyId]),
            )
          ).rowCount;
          if (!target)
            throw new ApiError(
              404,
              "USER_NOT_FOUND",
              "User not found in this company.",
            );
          const sessions = (
            await executeNativeAll<{ id: string }>(
              (await runtimeEnv()).CONTROL_DB,
              await planIdentityControlRead(PC_SESSION_IDS_BY_USER, [userId]),
            )
          ).results;
          for (const session of sessions)
            await nativeIdentityWrite("w_d162e4b42ba4", [session.id, actor.companyId, userId, Date.now()]);
          if (!actor.platform)
            await nativeIdentityWrite("w_8774a0e28e6e", [actor.companyId, userId]);
          return {
            revoked: sessions.length,
            message: "Company sessions revoked. The user must sign in again.",
          };
        },
      );
    } else if (path[0] === "users" && path[2] === "restore") {
      await requireFreshMfa(actor);
      const v = versionInput.parse(input),
        userId = path[1];
      result = await iamCommand(
        db,
        actor,
        key,
        "identity.restore.propose",
        { userId, ...v },
        "iam.manage",
        async (c) => {
          if (!["holding", "platform"].includes(actor.scopeKind))
            throw new ApiError(
              403,
              "COMPANY_SCOPE_REQUIRED",
              "Restore access in company scope.",
            );
          const m = (
            await executeNativeQuery<QueryResult<Record<string, unknown>>>(
              c,
              await planIdentityControlRead(PC_SUSPENDED_MEMBER_PROBE, [actor.companyId, userId, v.expectedVersion]),
            )
          ).rows[0];
          if (!m)
            throw new ApiError(
              409,
              "IDENTITY_CHANGED",
              "Only suspended identities can be restored.",
            );
          return proposeIamReview(
            c,
            actor,
            "identity.restore",
            { userId, version: v.expectedVersion },
            v.reason,
          );
        },
      );
    } else if (path[0] === "users" && path[2] === "suspend") {
      const v = versionInput.parse(input),
        userId = path[1];
      result = await iamCommand(
        db,
        actor,
        key,
        "identity.suspend",
        { userId, ...v },
        "iam.manage",
        async (c) => {
          if (userId === actor.userId)
            throw new ApiError(
              403,
              "SELF_ACCESS_CHANGE",
              "Another administrator must suspend your access.",
            );
          const grants = (
            await executeNativeQuery<QueryResult<{ role: string }>>(
              c,
              await planIdentityControlRead(actor.platform ? PC_API_USER_GRANT_LOCKS_PLATFORM : PC_API_USER_GRANT_LOCKS_COMPANY, actor.platform ? [userId] : [userId, actor.companyId]),
            )
          ).rows;
          if (
            !grants.length ||
            !["holding", "platform"].includes(actor.scopeKind)
          )
            throw new ApiError(
              403,
              "COMPANY_SCOPE_REQUIRED",
              "Account suspension requires company administration scope.",
            );
          if (
            grants.some((g) =>
              ["holding_owner", "platform_admin"].includes(g.role),
            )
          )
            throw new ApiError(
              409,
              "PROTECTED_ADMINISTRATOR",
              "Revoke the administrator role through the protected assignment workflow first.",
            );
          const member = (
            await executeNativeQuery<QueryResult<Record<string, unknown>>>(
              c,
              await planIdentityControlRead(PC_MEMBER_LOCK, [actor.companyId, userId]),
            )
          ).rows[0];
          if (Number(member?.version ?? 1) !== v.expectedVersion)
            throw new ApiError(
              409,
              "IDENTITY_CHANGED",
              "The identity changed.",
            );
          if (member?.login_policy === "emergency")
            throw new ApiError(
              409,
              "PROTECTED_IDENTITY",
              "Emergency access requires an independent review.",
            );
          await nativeIdentityWrite("w_f78e88caed87", [actor.companyId, userId, `local:${userId}`]);
          if (!actor.platform)
            await nativeIdentityWrite("w_8774a0e28e6e", [actor.companyId, userId]);
          return { suspended: true };
        },
      );
    } else throw new ApiError(404, "NOT_FOUND", "IAM action not found.");
    return Response.json(canonicalDestinationLinks({ data: result }));
  } catch (error) {
    return errorResponse(error);
  }
}
