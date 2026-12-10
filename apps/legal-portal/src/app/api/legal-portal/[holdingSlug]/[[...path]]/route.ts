// App-owned entry; shared payloads do not import another application.
// Native Legal + Files ports own this surface (native-planned Legal
// reads/writes and Files staged/readable ports under the product handler).
// No local TS fallback: owner-port failures fail closed with an explicit
// 503; successful responses, including exact original download bytes,
// pass through untouched.
import { GET as get, POST as post } from "@erpx/product-legal-portal-ui/routes/api/legal-portal/[holdingSlug]/[[...path]]/route";
export const dynamic = "force-dynamic";
type Ctx = { params: Promise<{ holdingSlug: string; path?: string[] }> };
type Handler = (req: Request, ctx: Ctx) => Promise<Response>;
const PORT = /TRANSACTION_REQUIRED|UNAVAILABLE|FILES_REQUIRED|REPOSITORY_MISMATCH|UPLOAD_CONTEXT_REQUIRED|SESSION_PREFERENCE_(?:CONFIG(?:URATION)?_INVALID|FAILED)|READ_PLAN_INVALID|LOCK_PLAN_INVALID|CONFIG(?:URATION)?_INVALID/;
function unavailable() {
  return Response.json(
    { error: { code: "LEGAL_PORTAL_NATIVE_UNAVAILABLE", message: "The native Legal portal service is unavailable." } },
    { status: 503, headers: { "Cache-Control": "private, no-store" } },
  );
}
function fileUnavailable(message: string) {
  return Response.json(
    { error: { code: "FILE_UNAVAILABLE", message } },
    { status: 503, headers: { "Cache-Control": "private, no-store" } },
  );
}
function bind(handler: Handler): Handler {
  return async (req, ctx) => {
    try {
      const res = await handler(req, ctx);
      if (res.status === 500) {
        await res.body?.cancel().catch(() => undefined);
        return unavailable();
      }
      if (res.status === 503) {
        const text = await res.clone().text().catch(() => "");
        // FILE_UNAVAILABLE is the audited Files denial (denied access event
        // already committed by the owner read); keep its precise 503 code.
        // Every other 503 is an owner-port failure and normalizes to the
        // contract code. LEGAL_INTEGRITY (409) passes through below untouched.
        if (!text.includes("FILE_UNAVAILABLE")) {
          await res.body?.cancel().catch(() => undefined);
          return unavailable();
        }
      }
      return res;
    } catch (e) {
      const x = e as { code?: unknown; status?: unknown };
      if (x?.code === "FILE_UNAVAILABLE")
        return fileUnavailable(
          e instanceof Error && e.message ? e.message : "The private file is temporarily unavailable.",
        );
      const text = `${typeof x?.code === "string" ? x.code : ""} ${e instanceof Error ? e.message : ""}`;
      const s = typeof x?.status === "number" ? x.status : undefined;
      if (s === 503 || ((s === undefined || s >= 500) && PORT.test(text))) return unavailable();
      throw e;
    }
  };
}
export const GET = bind(get);
export const POST = bind(post);
