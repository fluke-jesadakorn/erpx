import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {nativeCommerceGuard,nativeCommerceReadAll,RD_GUARD_PURCHASE_ORDER_VERSION,RD_PURCHASE_REQUEST_ORDER_ROWS} from "./native-commerce-read";
import {
  NativeCommerceEmployeeOrderError,
  nativeCommerceEmployeeOrderReader,
} from '@erpx/commerce-ui/public/native-commerce-employee-request-order';

type EmployeeOrder = {
  kind: string;
  company_id: string;
  branch_id: string;
  department_id: string | null;
  state: string;
  version: number;
};
const orderUnavailable = () => new ApiError(
  503,
  'NATIVE_COMMERCE_EMPLOYEE_ORDER_UNAVAILABLE',
  'The native Commerce employee-request order reader is unavailable.',
);
const orderFailure = (error: unknown): never => {
  if (error instanceof NativeCommerceEmployeeOrderError)
    throw new ApiError(error.status, error.code, error.message);
  throw error instanceof Error ? error : orderUnavailable();
};
/** Fail-closed bridge to the mounted owner read. No SQL is prepared on the
 * caller's unit; a missing, malformed or failing native read never falls back. */
async function nativeOrder(purchaseOrderId: string, companyId: string): Promise<EmployeeOrder | null> {
  let reader: ReturnType<typeof nativeCommerceEmployeeOrderReader>;
  try {
    reader = nativeCommerceEmployeeOrderReader();
  } catch (error) {
    throw orderFailure(error);
  }
  // The retired reader typed `branch_id` as string while permitting SQL NULL;
  // the cast preserves that exact runtime shape and its scope comparison.
  return reader
    .read(companyId, purchaseOrderId)
    .then((order) => order as EmployeeOrder | null)
    .catch(orderFailure);
}
export function EmployeeRequestsCommerceOwnedFacts(database: SqlDatabase) {
    return { readActOnEmployeeRequestOrders(company_id: string, branch_id: string | null, department_id: string | null, purchase_order_id: string, id: string) {
            return nativeCommerceReadAll<{
                id: string;
                state: string;
                version: number;
            }>(RD_PURCHASE_REQUEST_ORDER_ROWS,[company_id, branch_id, department_id, purchase_order_id, id],database);
        },
        guard15(key: string, value: string, id: string, company_id: string, version: number, state: string, branch_id: string | null, department_id: string | null) {
            return nativeCommerceGuard(database, key, value, RD_GUARD_PURCHASE_ORDER_VERSION, [
                id,
                company_id,
                version,
                state,
                branch_id,
                department_id,
            ]);
        },
        readActOnEmployeeRequestOrder(purchaseOrderId: string, company_id: string) {
            return nativeOrder(purchaseOrderId, company_id);
        },
        guard20(key: string, value: "linked-order-version", purchaseOrderId: string, company_id: string, value2: number, value3: string, branch_id: string, department_id: string | null) {
            return nativeCommerceGuard(database, key, value, RD_GUARD_PURCHASE_ORDER_VERSION, [
                purchaseOrderId,
                company_id,
                value2,
                value3,
                branch_id,
                department_id,
            ]);
        } };
}
