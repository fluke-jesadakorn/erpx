import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { executeNativeFirst } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_ROLE_ALLOWS_QUERY, planIdentityControlRead } from "./native-control-read-plan";
export function calendarAccessIdentityAccessFacts(db: SqlDatabase) { return { permission: async (actor: WorkContext, permission: string) => executeNativeFirst(db, await planIdentityControlRead(PC_ROLE_ALLOWS_QUERY, [actor.role, actor.companyId, permission])) }; }
