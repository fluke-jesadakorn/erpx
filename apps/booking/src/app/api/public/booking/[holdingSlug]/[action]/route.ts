// App-owned entry; shared payloads do not import another application.
// Native-producer partition (BLOCKED_ACTIONS, PMS_PUBLIC_BOOKING_NATIVE_ONLY)
// lives in the product route re-exported below; do not duplicate it here.
export { GET, POST } from "@erpx/product-booking-ui/routes/api/public/booking/[holdingSlug]/[action]/route";
export const dynamic = "force-dynamic";
