// App-owned entry; shared payloads do not import another application.
// The native session-preference port owns this surface (fail-closed 503
// when its transport is unconfigured, under the product handler).
// No local TS fallback: owner-port failures fail closed with an explicit
// 503; successful responses pass through untouched.
import { GET as get, POST as post } from "@erpx/product-legal-portal-ui/routes/api/legal-portal/[holdingSlug]/quick-access/route";
export const dynamic = "force-dynamic";
type Ctx = { params: Promise<{ holdingSlug: string }> };
type Handler = (req: Request, ctx: Ctx) => Promise<Response>;
const PORT = /TRANSACTION_REQUIRED|UNAVAILABLE|FILES_REQUIRED|REPOSITORY_MISMATCH|UPLOAD_CONTEXT_REQUIRED|SESSION_PREFERENCE_(?:CONFIG(?:URATION)?_INVALID|FAILED)|READ_PLAN_INVALID|LOCK_PLAN_INVALID|CONFIG(?:URATION)?_INVALID/;
// Mirror the native session-preference adapter's transport validation:
// fail closed at the surface before the product handler runs its session
// read or authorized list snapshot when the port is unconfigured.
function configured() {
  const raw = process.env.ERPX_NATIVE_ACCOUNT_PROFILE_CONFIG;
  if (raw === undefined) return false;
  let value: Record<string, unknown>;
  try {
    value = JSON.parse(raw) as Record<string, unknown>;
  } catch {
    return false;
  }
  if (!value || typeof value !== "object" || Array.isArray(value)) return false;
  let base: URL;
  try {
    base = new URL(String(value.privateBaseUrl));
  } catch {
    return false;
  }
  return (
    base.protocol === "http:" &&
    ["127.0.0.1", "[::1]"].includes(base.hostname) &&
    typeof value.host === "string" &&
    value.host.length > 0 &&
    typeof value.holdingSlug === "string" &&
    /^[a-z0-9_-]{1,128}$/.test(value.holdingSlug) &&
    Number.isInteger(value.timeoutMs) &&
    (value.timeoutMs as number) >= 250 &&
    (value.timeoutMs as number) <= 30_000
  );
}
function unavailable() {
  return Response.json(
    { error: { code: "LEGAL_PORTAL_NATIVE_UNAVAILABLE", message: "The native Legal portal service is unavailable." } },
    { status: 503, headers: { "Cache-Control": "private, no-store" } },
  );
}
function bind(handler: Handler): Handler {
  return async (req, ctx) => {
    if (!configured()) return unavailable();
    try {
      const res = await handler(req, ctx);
      if (res.status === 500) {
        await res.body?.cancel().catch(() => undefined);
        return unavailable();
      }
      if (res.status === 503) {
        // No audited-denial code exists on this surface: every owner-port
        // 503 (session-preference transport or native reply) normalizes to
        // the contract code instead of leaking its internal taxonomy.
        await res.body?.cancel().catch(() => undefined);
        return unavailable();
      }
      return res;
    } catch (e) {
      const x = e as { code?: unknown; status?: unknown };
      const text = `${typeof x?.code === "string" ? x.code : ""} ${e instanceof Error ? e.message : ""}`;
      const s = typeof x?.status === "number" ? x.status : undefined;
      if (s === 503 || ((s === undefined || s >= 500) && PORT.test(text))) return unavailable();
      throw e;
    }
  };
}
export const GET = bind(get);
export const POST = bind(post);
