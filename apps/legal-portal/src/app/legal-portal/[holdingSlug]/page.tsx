// App-owned entry; shared payloads do not import another application.
// Native Legal + Files ports own this surface (native-planned Legal
// reads/writes and Files staged/readable ports under the product page).
// No local TS fallback: owner-port failures fail closed with an explicit
// unavailable surface; successful responses pass through untouched.
import ProductPage from "@erpx/product-legal-portal-ui/routes/legal-portal/[holdingSlug]/page";
export const dynamic = "force-dynamic";
const PORT = /TRANSACTION_REQUIRED|UNAVAILABLE|FILES_REQUIRED|REPOSITORY_MISMATCH|UPLOAD_CONTEXT_REQUIRED|SESSION_PREFERENCE_(?:CONFIG(?:URATION)?_INVALID|FAILED)|READ_PLAN_INVALID|LOCK_PLAN_INVALID|CONFIG(?:URATION)?_INVALID/;
type Props = {
  params: Promise<{ holdingSlug: string }>;
  searchParams: Promise<{ share?: string | string[] }>;
};
export default async function Page(props: Props) {
  try {
    return await ProductPage(props);
  } catch (e) {
    const x = e as { code?: unknown; status?: unknown; digest?: unknown };
    if (typeof x?.digest === "string" && x.digest.startsWith("NEXT_")) throw e;
    const text = `${typeof x?.code === "string" ? x.code : ""} ${e instanceof Error ? e.message : ""}`;
    const s = typeof x?.status === "number" ? x.status : undefined;
    // Owner-port failures only: 503s and native-plan/taxonomy 500s become
    // the unavailable surface; business denials (404 expired share,
    // 409 LEGAL_SHARE_CHANGED) keep their product error handling.
    if (s === 503 || ((s === undefined || s >= 500) && PORT.test(text)))
      return (
        <main>
          <h1>Shared documents unavailable</h1>
          <p>The native Legal portal service is unavailable. Please try again later.</p>
        </main>
      );
    throw e;
  }
}
