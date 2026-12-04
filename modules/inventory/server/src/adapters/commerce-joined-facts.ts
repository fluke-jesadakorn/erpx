import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from "@erpx/commerce-server/public/commerce-contracts";
import {INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_RETURNED,INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_ORDER,INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_LINE,INVENTORY_GUARD_COMMERCE_ORDER_LINE_AVAILABLE,nativeInventoryGuard,nativeInventoryReadAll} from './native-inventory-read';
export function commerceInventoryJoinedFacts(db:SqlDatabase){return {
readCommerceReturnLotAllocations1: (facts: {
            id: string;
        }) => nativeInventoryReadAll<Row>(INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_RETURNED,[facts.id],db),
readCommerceReturnLotAllocations2: (facts: {
            id: string;
        }) => nativeInventoryReadAll<Row>(INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_ORDER,[facts.id],db),
readCommerceReturnLotAllocations4: (facts: {
            id: string | number | null;
        }) => nativeInventoryReadAll<Row>(INVENTORY_RD_COMMERCE_RETURN_ALLOCATIONS_LINE,[facts.id],db),
guardRule2: (facts: {
            key: string;
            guardId: string;
            values: (string | number | null)[];
        }) => nativeInventoryGuard(INVENTORY_GUARD_COMMERCE_ORDER_LINE_AVAILABLE,facts.key,facts.guardId,facts.values)
};}
