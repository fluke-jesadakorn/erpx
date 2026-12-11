import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { z } from "zod";
import {
  bookingCatalog,
  bookingDatabase,
  bookingEnv,
  bookingError,
  bookingRateLimit,
  bookingPaymentStatus,
  cancelPublicReservation,
  createPublicReservation,
  manageBooking,
  publicOffers,
  publicQuote,
  recoverBooking,
} from "@erpx/pms-server/public/pms-booking";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import {guestBookingDocument} from "@erpx/pms-server/public/pms/guest-document";
import { publicChangeQuote, confirmBookingChange } from "@erpx/pms-server/public/pms-booking-changes";
import { readBoundedPublicBookingBody } from "@erpx/pms-server/public/public-booking-body";
export const dynamic = "force-dynamic";
// Surface partition (migrate.surface.booking): catalog/manage/recover/document
// ride PMS owner ports that have native Rust counterparts (link/token, mail,
// rate limit, management summary — modules/pms/server/src/public/booking.rs).
// Both GET reads are rate-limited per IP (60/min); presented payment-attempt
// and Bearer tokens are bounded at the native 200-char cap before crossover.
// The poll requires exactly one non-empty attempt, like the SSR payment-return
// page (missing/repeated values are rejected before any DB or owner call).
// The actions in BLOCKED_ACTIONS still call the retained TypeScript PMS owner
// because their native producers do not exist yet (public quote/offers pricing,
// reservation creation, Stripe payment settlement/allocation, refunds, change
// settlement). GET reservations (payment-status poll) is in the same blocked
// set: it settles via the missing Stripe producer, not a native read. Blocked
// actions stay callable for pilot consumers behind PMS_STRIPE_BOOKING_ENABLED
// and must NOT be reported as native-wired. PMS_PUBLIC_BOOKING_NATIVE_ONLY=true
// fails blocked actions closed with a typed 503 (no retained-TS fallback);
// drop the retained calls below when those producers land in composition.
const BLOCKED_ACTIONS = new Set([
  "availability",
  "quote",
  "reservations",
  "cancel",
  "change-quote",
  "change-confirm",
  "cancel-quote",
  "cancel-confirm",
]);
const POST_ACTIONS = new Set([
  ...BLOCKED_ACTIONS,
  "manage",
  "recover",
  "document",
]);
// Mutations under the strict per-IP rate limit (5/min vs 60/min reads).
const STRICT_ACTIONS = new Set([
  "reservations",
  "recover",
  "cancel",
  "change-confirm",
  "cancel-confirm",
]);
// Token-bearing URLs (payment attempt, bearer flows) must not leak via
// Referrer, be stored by shared caches, or be sniffed as non-JSON — on
// success and error responses alike.
const HEADERS = {
  "Cache-Control": "private, no-store",
  "Referrer-Policy": "no-referrer",
  "X-Content-Type-Options": "nosniff",
};
function failure(error: unknown) {
  const response = errorResponse(bookingError(error));
  for (const [key, value] of Object.entries(HEADERS)) response.headers.set(key, value);
  return response;
}
function nativeOnly(action: string) {
  if (process.env.PMS_PUBLIC_BOOKING_NATIVE_ONLY === "true" && BLOCKED_ACTIONS.has(action))
    throw new ApiError(503, "BOOKING_NATIVE_UNAVAILABLE", "The native public booking service is unavailable.");
}
// Only the Cloudflare edge address may key a rate-limit bucket; a
// client-supplied X-Forwarded-For chain is spoofable and must not rotate
// buckets (mirrors the marketing public surface). Absent (local dev)
// keeps the historical 'local' bucket; a malformed value fails closed.
function clientIp(request: Request) {
  const ip = request.headers.get("cf-connecting-ip")?.trim() || "local";
  if (ip.length > 200 || /[\s,\u0000-\u001f\u007f]/.test(ip))
    throw new ApiError(422, "BOOKING_CLIENT_INVALID", "Use the booking website");
  return ip;
}
type Context = { params: Promise<{ holdingSlug: string; action: string }> };
export async function GET(request: Request, { params }: Context) {
  try {
    if (process.env.PMS_STRIPE_BOOKING_ENABLED === 'false')
      throw new ApiError(404, "BOOKING_COMING_SOON", "Online booking is not available in the pilot");
    const { holdingSlug, action } = await params;
    if(action==='reservations'){nativeOnly(action);const attempts=new URL(request.url).searchParams.getAll('attempt');const attempt=attempts.length===1?attempts[0]:"";if(!attempt||attempt.length>200||/[\s\u0000-\u001f\u007f]/.test(attempt))throw new ApiError(422,"BOOKING_ATTEMPT_INVALID","Invalid booking payment link");const db=await bookingDatabase(holdingSlug);await bookingRateLimit(db,`public:reservations-poll:${clientIp(request)}`,60);return Response.json(canonicalDestinationLinks({data:await bookingPaymentStatus(db,attempt,await bookingEnv())}),{headers:HEADERS});}
    if (action !== "catalog")
      throw new ApiError(404, "NOT_FOUND", "Page not found");
    const catalogDb = await bookingDatabase(holdingSlug);
    await bookingRateLimit(catalogDb, `public:catalog:${clientIp(request)}`, 60);
    return Response.json(
      canonicalDestinationLinks({ data: await bookingCatalog(catalogDb) }),
      { headers: HEADERS },
    );
  } catch (e) {
    return failure(e);
  }
}
export async function POST(request: Request, { params }: Context) {
  try {
    if (process.env.PMS_STRIPE_BOOKING_ENABLED === 'false')
      throw new ApiError(404, "BOOKING_COMING_SOON", "Online booking is not available in the pilot");
    if (request.headers.get("origin") !== requestPublicOrigin(request))
      throw new ApiError(403, "ORIGIN_FORBIDDEN", "Use the booking website");
    const { holdingSlug, action } = await params;
    if (!POST_ACTIONS.has(action))
      throw new ApiError(404, "NOT_FOUND", "Page not found");
    nativeOnly(action);
    if (request.headers.get("content-type")?.split(";")[0]?.trim().toLowerCase() !== "application/json")
      throw new ApiError(415, "CONTENT_TYPE_UNSUPPORTED", "Use booking JSON.");
    const text = await readBoundedPublicBookingBody(request);
    let body: unknown;
    try {
      body = JSON.parse(text);
    } catch {
      throw new ApiError(422, "INVALID_JSON", "Invalid request");
    }
    const db = await bookingDatabase(holdingSlug),
      env = await bookingEnv();
    const ip = clientIp(request);
    await bookingRateLimit(
      db,
      `public:${action}:${ip}`,
      STRICT_ACTIONS.has(action) ? 5 : 60,
    );
    await bookingRateLimit(
      db,
      `global:${action}`,
      action === "recover" ? 100 : 1000,
    );
    // RFC 6750 scheme is case-insensitive; anything else stays an empty
    // token and is rejected by the owner port. The owner port caps presented
    // tokens at 200 chars (native MAX_TOKEN_LEN, authorizedBooking), so an
    // oversized value collapses to that same empty-token rejection instead
    // of reaching hashing/storage unbounded. Issued tokens are
    // `uuid.signature` with no whitespace, so an interior-whitespace/control
    // value collapses the same way. (proposalToken is exempt: it is a signed
    // payload and stays bounded by its zod schema below.)
    const presented = /^Bearer\s+(.+)$/i.exec(request.headers.get("authorization") ?? "")?.[1].trim() ?? "";
    const token = presented.length > 200 || /[\s\u0000-\u001f\u007f]/.test(presented) ? "" : presented;
    let data: unknown;
    if (action === "availability") {
      const v = z
        .object({
          search: z.unknown(),
          propertyId: z.string().max(128).optional(),
        })
        .parse(body);
      data = await publicOffers(db, v.search, v.propertyId);
    } else if (action === "quote") {
      const v = z
        .object({ propertyId: z.string().min(1).max(128), rooms: z.unknown() })
        .parse(body);
      data = await publicQuote(db, v.propertyId, v.rooms, env);
    } else if (action === "reservations")
      data = await createPublicReservation(
        db,
        holdingSlug,
        body,
        request.headers.get("Idempotency-Key") ?? "",
        env,
      );
    else if (action === "manage") data = await manageBooking(db, token);
    else if(action === "document")data=await guestBookingDocument(db,token,body);
    else if (action === "change-quote" || action === "cancel-quote") data = await publicChangeQuote(db, token, action === "change-quote" ? "change" : "cancel", body, env);
    else if (action === "change-confirm" || action === "cancel-confirm") {
      const v = z.object({proposalToken:z.string().min(1).max(100000)}).parse(body);
      data = await confirmBookingChange(db, holdingSlug, token, v.proposalToken, request.headers.get("Idempotency-Key") ?? "", env,Date.now(),undefined,action.startsWith("cancel")?"cancel":"change");
    }
    else if (action === "cancel")
      data = await cancelPublicReservation(db, holdingSlug, token, env);
    else if (action === "recover")
      data = await recoverBooking(db, holdingSlug, body, env);
    else throw new ApiError(404, "NOT_FOUND", "Page not found");
    return Response.json(
      canonicalDestinationLinks({ data }),
      { headers: HEADERS },
    );
  } catch (e) {
    return failure(e);
  }
}
