import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";

/**
 * The invoice-payment/supplier-bill version guard and step are owned by the
 * single mounted whole-command binding route. This adapter no longer authors
 * descriptors or SQL; it is retained only as the typed owner-read surface for
 * the service-attachment policy.
 */
export function attachmentServiceFinanceFacts(_db: SqlDatabase) {
    return {};
}
