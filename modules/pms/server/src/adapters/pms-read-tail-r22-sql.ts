/** Byte-identical PMS read-tail r22 SQL fragments shared across owner-local readers.
 * Text only: every call site still prepares/executes its own statement with its own
 * binds, filters and result type; nothing is cached or executed here.
 * Locking reads (FOR UPDATE / FOR SHARE / advisory) stay inline at call sites. */

import { pmsSourcesSql } from "@erpx/pms-server/adapters/pms/source-query";

/** Parameterized recipient FROM fragment used by source-scoped point and set reads. */
export const PMS_RECIPIENT_FROM_SQL = `FROM (SELECT ?::text user_id) recipient CROSS JOIN (${pmsSourcesSql}) pr`;


