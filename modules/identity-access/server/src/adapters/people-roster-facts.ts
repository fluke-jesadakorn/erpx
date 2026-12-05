import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeFirst } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_ROLE_ALLOWS_QUERY, planIdentityControlRead } from "./native-control-read-plan";
/** The roster role-authorization read uses the owner's single fixed role probe. */
export function rosterIdentityFacts(database: SqlDatabase) {
    return { async readRescheduleRosterShift(fact0: string, fact1: string, fact2: "roster.manage") { return executeNativeFirst<Record<string, unknown>>(database, await planIdentityControlRead(PC_ROLE_ALLOWS_QUERY, [fact0, fact1, fact2])); },
        async readRosterCommand(fact0: string, fact1: string, fact2: string) { return executeNativeFirst<Record<string, unknown>>(database, await planIdentityControlRead(PC_ROLE_ALLOWS_QUERY, [fact0, fact1, fact2])); } };
}
