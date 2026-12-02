import { nativePrepare } from '@erpx/identity-access-server/public/native-identity-write';
import "server-only";
import { createHash } from "node:crypto";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { bindingIsCurrent, sessionLifetime, type SsoSessionBinding } from "@erpx/identity-access-server/domain/product-sso";
import {deviceSessionSelected} from '@erpx/identity-access-server/adapters/device-account-store';

export const ssoHash = (value: string) => createHash("sha256").update(value).digest("base64url");
function rejected(): never { throw new Error("INVALID_SSO_TRANSACTION"); }
type BindingRow = { session_id: string; audience: string; environment: string; parent_session_id: string | null; authenticated_at: number; absolute_expires_at: number };
const binding = (row: BindingRow): SsoSessionBinding => ({ sessionId: row.session_id, audience: row.audience, environment: row.environment, parentSessionId: row.parent_session_id, authenticatedAt: Number(row.authenticated_at), absoluteExpiresAt: Number(row.absolute_expires_at) });

/** Compatibility registration and session readback for retained Better Auth consumers. */
export function productSsoStore(db: SqlDatabase, environment: "development", origins: Readonly<Record<string, string>>, now = Date.now) {
  async function central(database: SqlDatabase, id: string, instant: number) {
    const row = await database.prepare(`SELECT b.*,s."userId" AS user_id,s."expiresAt" AS session_expires_at
      FROM sso_session_bindings b JOIN session s ON s.id=b.session_id
      WHERE b.session_id=?`).bind(id).first<BindingRow & { user_id: string; session_expires_at: string }>();
    if (!row || row.parent_session_id || !bindingIsCurrent(binding(row), "account", environment, instant) || new Date(row.session_expires_at).getTime() <= instant || !await deviceSessionSelected(database, id)) return rejected();
    return row;
  }
  return {
    /** Called only for a newly created account-host credential/directory session. */
    async registerCentral(session: { id: string; createdAt: Date; expiresAt: Date }) {
      const authenticatedAt = session.createdAt.getTime();
      await nativePrepare("w_7af4b209d194").bind(session.id, environment, authenticatedAt, Math.min(session.expiresAt.getTime(), authenticatedAt + sessionLifetime)).run();
    },
    async centralIsCurrent(sessionId: string) {
      try { await central(db, sessionId, now()); return true; } catch (error) {
        if (error instanceof Error && error.message === "INVALID_SSO_TRANSACTION") return false;
        throw error;
      }
    },
    async session(token: string, audience: string) {
      if (!/^[A-Za-z0-9_-]{43}$/.test(token) || !Object.hasOwn(origins, audience) || audience === "account") return null;
      const instant = now();
      const row = await db.prepare(`SELECT s.id,s."expiresAt",s."userId",b.*,u.name,u.email,u."emailVerified",u.image,u."createdAt" AS user_created_at,u."updatedAt" AS user_updated_at,
        p."expiresAt" AS parent_expires_at,p."userId" AS parent_user_id,pb.audience AS parent_audience,pb.environment AS parent_environment,pb.parent_session_id AS grandparent,
        pb.absolute_expires_at AS parent_absolute_expires_at,pb.authenticated_at AS parent_authenticated_at
        FROM session s JOIN sso_session_bindings b ON b.session_id=s.id JOIN "user" u ON u.id=s."userId"
        JOIN session p ON p.id=b.parent_session_id JOIN sso_session_bindings pb ON pb.session_id=p.id
        WHERE s.token=?`).bind(ssoHash(token)).first<BindingRow & {
          id: string; expiresAt: string; userId: string; name: string; email: string; emailVerified: number; image: string | null; user_created_at: number; user_updated_at: number;
          parent_expires_at: string; parent_user_id: string; parent_audience: string; parent_environment: string; grandparent: string | null; parent_absolute_expires_at: number; parent_authenticated_at: number;
        }>();
      // Device adoption is native (`account_sso_postgres`). This retained oracle
      // still reads children minted before native grouping existed; when a
      // device row is present it must still select this exact parent.
      if (!row || !bindingIsCurrent(binding(row), audience, environment, instant) || row.parent_audience !== "account" || row.parent_environment !== environment || row.grandparent ||
        row.parent_user_id !== row.userId || Number(row.parent_authenticated_at) !== Number(row.authenticated_at) || Number(row.parent_absolute_expires_at) < Number(row.absolute_expires_at) ||
        new Date(row.parent_expires_at).getTime() <= instant || new Date(row.expiresAt).getTime() <= instant || !await deviceSessionSelected(db, row.parent_session_id!,false)) return null;
      return {
        session: { id: row.id, userId: row.userId, token: "", expiresAt: new Date(Math.min(new Date(row.expiresAt).getTime(), new Date(row.parent_expires_at).getTime(), Number(row.absolute_expires_at))), createdAt: new Date(Number(row.authenticated_at)), updatedAt: new Date(Number(row.authenticated_at)), ipAddress: null, userAgent: null },
        user: { id: row.userId, name: row.name, email: row.email, emailVerified: Boolean(Number(row.emailVerified)), image: row.image, createdAt: new Date(Number(row.user_created_at)), updatedAt: new Date(Number(row.user_updated_at)) },
      };
    },
  };
}
