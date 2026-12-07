import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { createBetaAccess } from "@erpx/identity-access-server/application/beta-access";
import {planIdentityStatement,PC_BETA_ACCESS_POLICY} from './native-control-read-plan';
export { betaDestinationAllowed } from "@erpx/identity-access-server/domain/beta-access";
export async function betaAccess(db: SqlDatabase, companyId: string, requestHeaders: Headers) { return createBetaAccess({ enabled: async (companyId) => !!await planIdentityStatement(db,PC_BETA_ACCESS_POLICY,[companyId]).first(), error: (status, code, message) => new ApiError(status, code, message) })(companyId, requestHeaders); }
