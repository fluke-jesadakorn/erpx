import "server-only";
import type { QueryResult } from "pg";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { transactionDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { executeNativeQuery } from "@erpx/platform-runtime-server/public/native-plan";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { iamRole, loadIamAuthority } from "@erpx/identity-access-server/adapters/iam-store";
import { sessionLifetime } from "@erpx/identity-access-server/domain/product-sso";
import { PC_BEGIN_READ_COMMITTED, PC_COMMERCIAL_CURRENT_AUTHORITY, PC_COMMERCIAL_PROVIDER_SELECTION, PC_COMMERCIAL_SESSION_BINDING, PC_COMMIT, PC_LOCK_PLATFORM_COMMERCIAL_SHARE, PC_LOCK_PROVIDER_CONTEXTS, PC_LOCK_SESSION_EXCLUSIVE, PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT, PC_ROLLBACK, PC_ROLLBACK_TO_SAVEPOINT_PROVIDER_CONTEXT, PC_SAVEPOINT_PROVIDER_CONTEXT, PC_SESSION_IDS_LOCK_JSON, PC_SET_LOCK_TIMEOUT, planIdentityControlRead } from "./native-control-read-plan";

type AuthorityRow = {
  role: string;
  version: string | number;
  assignment_active: boolean;
  user_id: string;
  parent_user_id: string;
  expires_at: string;
  parent_expires_at: string;
  authenticated_at: string | number;
  absolute_expires_at: string | number;
  parent_authenticated_at: string | number;
  parent_absolute_expires_at: string | number;
  revoked: boolean;
  fresh_mfa: boolean;
};

export type PlatformCommercialActor = { userId: string; sessionId: string; assignmentId: string; role: string; roleRevision: number };
export type PlatformCommercialLease = { actor: PlatformCommercialActor; canManage: boolean; operation: "preview" | "apply"; assertCurrent(): Promise<{ userId: string }> };

/** Holds current Control authority until the Holding command commits. Control has
 * no writes and is deliberately never retried around a cross-database side effect.
 * These rare provider commands take short SHARE locks, including absent-member
 * and tombstone predicates; revocation/role publication cannot race the commit. */
export async function withPlatformCommercialAuthority<T>(db: PostgresDatabase, actor: PlatformCommercialActor,
  permission: "platform.commercial.read" | "platform.commercial.manage", freshMfa: boolean,
  run: (lease: PlatformCommercialLease) => Promise<T>, now = Date.now): Promise<T> {
  const client = await db.pool.connect();
  const control = async (kind: string) => {
    const plan = await planIdentityControlRead(kind, []);
    return executeNativeQuery<QueryResult<Record<string, unknown>>>(client, plan);
  };
  try {
    await control(PC_BEGIN_READ_COMMITTED);
    await control(PC_SET_LOCK_TIMEOUT);
    // Match own-context selection and normal family deletion before either can
    // acquire a session row/cascading context lock. LOCK takes no data snapshot.
    await control(PC_LOCK_SESSION_EXCLUSIVE);
    let providerContextAvailable = true;
    await control(PC_SAVEPOINT_PROVIDER_CONTEXT);
    try {
      await control(PC_LOCK_PROVIDER_CONTEXTS);
      await control(PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT);
    } catch (error) {
      await control(PC_ROLLBACK_TO_SAVEPOINT_PROVIDER_CONTEXT);
      await control(PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT);
      if ((error as {code?:string}).code !== '42P01') throw error;
      providerContextAvailable = false;
    }
    await control(PC_LOCK_PLATFORM_COMMERCIAL_SHARE);
    const bindingPlan = await planIdentityControlRead(PC_COMMERCIAL_SESSION_BINDING, [actor.sessionId]);
    const binding = (await executeNativeQuery<QueryResult<{ parent_session_id: string | null }>>(client, bindingPlan)).rows[0];
    if (!binding?.parent_session_id) throw new ApiError(401, "PRODUCT_SESSION_REQUIRED", "Sign in to Administration through ERPX Account.");
    // Ordered row locks also serialize family/all-device deletion and expiry edits.
    await executeNativeQuery<QueryResult<Record<string, unknown>>>(client, await planIdentityControlRead(PC_SESSION_IDS_LOCK_JSON, [JSON.stringify([actor.sessionId, binding.parent_session_id])]));
    const database = transactionDatabase(client);
    let active = true;
    let canManage = false;
    async function assertCurrent() {
      if (!active) throw new Error("PLATFORM_AUTHORITY_LEASE_CLOSED");
      const instant = now();
      const plan = await planIdentityControlRead(PC_COMMERCIAL_CURRENT_AUTHORITY, [actor.sessionId, actor.userId, actor.assignmentId, instant]);
      const row = (await executeNativeQuery<QueryResult<AuthorityRow>>(client, plan)).rows[0];
      if (!row || row.user_id !== actor.userId || row.parent_user_id !== actor.userId || row.revoked ||
        Date.parse(row.expires_at) <= instant || Date.parse(row.parent_expires_at) <= instant ||
        Number(row.absolute_expires_at) <= instant || Number(row.parent_absolute_expires_at) < Number(row.absolute_expires_at) ||
        Number(row.authenticated_at) > instant || Number(row.parent_absolute_expires_at) > Number(row.authenticated_at) + sessionLifetime ||
        Number(row.authenticated_at) !== Number(row.parent_authenticated_at))
        throw new ApiError(401, "SESSION_REVOKED", "Sign in again to continue.");
      if (!row.assignment_active || row.role !== actor.role) throw new ApiError(403, "PLATFORM_AUTHORITY_REQUIRED", "Your selected Platform assignment is unavailable.");
      if (providerContextAvailable) {
        const selection = await planIdentityControlRead(PC_COMMERCIAL_PROVIDER_SELECTION, [actor.sessionId]);
        const selected = (await executeNativeQuery<QueryResult<{ user_id: string; assignment_id: string }>>(client, selection)).rows[0];
        if (selected && (selected.user_id !== actor.userId || selected.assignment_id !== actor.assignmentId))
          throw new ApiError(409, 'PROVIDER_CONTEXT_CHANGED', 'Your selected Platform context changed. Reload and review before continuing.');
      }
      const role = await iamRole(database, "platform", actor.role);
      if (!role?.scopes.includes("platform")) throw new ApiError(403, "PLATFORM_AUTHORITY_REQUIRED", "Your selected role is not published for Platform scope.");
      const iam = await loadIamAuthority(database, "platform", actor.userId, actor.role, actor.sessionId);
      if (iam.roleRevision !== actor.roleRevision) throw new ApiError(409, "POLICY_CHANGED", "Your Platform policy changed. Refresh and review again.");
      if (!iam.permissions.includes(permission)) throw new ApiError(403, "PLATFORM_COMMERCIAL_REQUIRED", "Your Platform role does not grant this Commercial operation.");
      canManage = iam.permissions.includes("platform.commercial.manage");
      if (freshMfa && !row.fresh_mfa) throw new ApiError(403, "FRESH_MFA_REQUIRED", "Verify an authenticator code before applying a package migration.");
      return { userId: actor.userId };
    }
    try {
      await assertCurrent();
      const result = await run({ actor, canManage, operation: permission === "platform.commercial.manage" && freshMfa ? "apply" : "preview", assertCurrent });
      // All mutation guards run inside the Holding transaction. Do not introduce
      // a fallible authorization check after its commit.
      await control(PC_COMMIT);
      return result;
    } finally { active = false; }
  } catch (error) {
    await control(PC_ROLLBACK).catch(() => {});
    if (["55P03", "40P01"].includes((error as { code?: string }).code ?? "")) throw new ApiError(409, "AUTHORITY_BUSY", "Access is changing. Refresh and review again.");
    throw error;
  } finally { client.release(); }
}
