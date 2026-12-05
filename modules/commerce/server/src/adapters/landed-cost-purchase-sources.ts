import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {COMMERCE_LOCK_LANDED_COST_SOURCES,nativeCommerceLockContract} from "./native-commerce-lock";
import {nativeCommerceReadFirst,RD_LANDED_COST_RECEIPT} from "./native-commerce-read";
/** Original receipt/order/line identities. Source labels on an accounting or
 * Inventory record cannot manufacture this relationship. */
export const commerceLandedCostReceiptSources=`SELECT f.id,o.id order_id,o.company_id,o.branch_id,o.warehouse_id,f.journal_id,w.status='active' warehouse_active,
 jsonb_build_object('receipt',jsonb_build_array(f.id,f.order_id,f.fulfillment_date,f.journal_id,f.created_at),'order',jsonb_build_array(o.id,o.company_id,o.branch_id,o.warehouse_id,o.kind,o.currency),'lines',COALESCE((SELECT jsonb_agg(jsonb_build_object('id',fl.id,'orderLine',fl.order_line_id,'product',ol.product_id,'kind',ol.item_type,'quantity',fl.quantity_milli,'value',fl.value_minor,'lots',COALESCE((SELECT jsonb_agg(to_jsonb(a) ORDER BY a.id) FROM inventory_fulfillment_lot_allocations a WHERE a.fulfillment_line_id=fl.id),'[]'::jsonb)) ORDER BY fl.id) FROM commerce_fulfillment_lines fl JOIN commerce_order_lines ol ON ol.id=fl.order_line_id AND ol.order_id=o.id WHERE fl.fulfillment_id=f.id),'[]'::jsonb)) witness
 FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id AND o.kind='purchase' JOIN commerce_warehouses w ON w.id=o.warehouse_id AND w.company_id=o.company_id AND w.branch_id=o.branch_id
 WHERE EXISTS(SELECT 1 FROM commerce_fulfillment_lines fl JOIN commerce_order_lines ol ON ol.id=fl.order_line_id AND ol.order_id=o.id AND ol.item_type<>'service' WHERE fl.fulfillment_id=f.id)`;
export type LandedReceiptPurchaseSource={id:string;order_id:string;company_id:string;branch_id:string;warehouse_id:string;journal_id:string;warehouse_active:boolean;witness:string};
export async function commerceLandedCostReceiptSource(database:SqlDatabase,scope:{companyId:string;branchId:string|null},id:string){return nativeCommerceReadFirst<LandedReceiptPurchaseSource>(RD_LANDED_COST_RECEIPT,[id,scope.companyId,scope.branchId,scope.branchId],database);}
export function commerceLandedCostSourceReadLocks(database:SqlDatabase){return nativeCommerceLockContract(COMMERCE_LOCK_LANDED_COST_SOURCES,database);}
