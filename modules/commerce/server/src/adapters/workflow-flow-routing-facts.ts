import { commerceFinalOwnerProjectionSources as procurementProjectionSources } from "@erpx/procurement-server/public/commerce-final-owner-projection-sources";
import { commercialOwnerProjectionSources as financeProjectionSources } from "@erpx/finance-server/public/commercial-owner-projection-sources";
import { nativeCommerceReadFirst, RD_FLOW_DEFINITIONS_READY, RD_FLOW_DEFINITIONS_STOCK_GL, RD_FLOW_FULFILLMENT_PENDING, RD_FLOW_PARENT, RD_FLOW_SERVICE_ORDER, RD_FULFILLMENT_ORDER_ID } from './native-commerce-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
export function createFlowRoutingSourceRepository(database:SqlDatabase){return {readServiceOrder(companyId:string,id:string){return nativeCommerceReadFirst(RD_FLOW_SERVICE_ORDER,[id,companyId],database);},readWorkFulfillmentsRows(companyId:string){return database.prepare(`SELECT f.id,f.order_id,f.invoice_id,j.status journal_status,
      (NOT EXISTS(SELECT 1 FROM (${procurementProjectionSources.procurement_bill_match_receipts}) br WHERE br.fulfillment_id=f.id AND br.active=TRUE)
       OR EXISTS(SELECT 1 FROM (${procurementProjectionSources.procurement_bill_match_receipts}) br JOIN (${procurementProjectionSources.procurement_bill_matches}) m ON m.id=br.match_id WHERE br.fulfillment_id=f.id AND br.active=TRUE AND m.status='approved')) ready
      FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id
      LEFT JOIN (${financeProjectionSources.finance_journals}) j ON j.id=f.journal_id WHERE o.company_id=?`).bind(companyId)
      .all<{id:string;order_id:string;invoice_id:string|null;journal_status:string|null;ready:boolean}>();},
readDefinitionsPending(id:string | number | null){return nativeCommerceReadFirst<Record<string, unknown>>(RD_FLOW_FULFILLMENT_PENDING,[id],database);},
readDefinitionsReady(id:string | number | null){return nativeCommerceReadFirst(RD_FLOW_DEFINITIONS_READY,[id],database);},
readDefinitionsStockGl(id:string | number | null){return nativeCommerceReadFirst(RD_FLOW_DEFINITIONS_STOCK_GL,[id],database);},
readDefinitionsDelivery(source_id:string | number | null){return nativeCommerceReadFirst<{order_id:string}>(RD_FULFILLMENT_ORDER_ID,[source_id],database);},
readPrepareFlowCommandParent(id:string,companyId:string){return nativeCommerceReadFirst<{order_id:string}>(RD_FLOW_PARENT,[id,companyId],database);},
readAssignFlowPrimaryParent(id:string,companyId:string){return nativeCommerceReadFirst<{order_id:string}>(RD_FLOW_PARENT,[id,companyId],database);}};}
