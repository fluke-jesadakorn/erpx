import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { nativeWorkAll, WP_RD_WORK_CACHE_REVISIONS } from "./native-work-plan";
export async function appExecutiveCacheRevisions(db: SqlDatabase) { return (await nativeWorkAll(WP_RD_WORK_CACHE_REVISIONS, [], db)).results; }
