import { commerceFinalOwnerProjectionSources as procurementProjectionSources } from "@erpx/procurement-server/public/commerce-final-owner-projection-sources";
import { commercialOwnerProjectionSources as financeProjectionSources } from "@erpx/finance-server/public/commercial-owner-projection-sources";
import { COMMERCE_FLOW_PARENT_SQL } from "./projection-source-dedupe-sql";
import { nativeCommerceReadFirst, RD_FLOW_FULFILLMENT_PENDING, RD_FLOW_SERVICE_ORDER, RD_FULFILLMENT_ORDER_ID } from './native-commerce-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
export function createFlowRoutingSourceRepository(database:SqlDatabase){return {readServiceOrder(companyId:string,id:string){return nativeCommerceReadFirst(RD_FLOW_SERVICE_ORDER,[id,companyId],database);},readWorkFulfillmentsRows(companyId:string){return database.prepare(`SELECT f.id,f.order_id,f.invoice_id,j.status journal_status,
      (NOT EXISTS(SELECT 1 FROM (${procurementProjectionSources.procurement_bill_match_receipts}) br WHERE br.fulfillment_id=f.id AND br.active=TRUE)
       OR EXISTS(SELECT 1 FROM (${procurementProjectionSources.procurement_bill_match_receipts}) br JOIN (${procurementProjectionSources.procurement_bill_matches}) m ON m.id=br.match_id WHERE br.fulfillment_id=f.id AND br.active=TRUE AND m.status='approved')) ready
      FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id
      LEFT JOIN (${financeProjectionSources.finance_journals}) j ON j.id=f.journal_id WHERE o.company_id=?`).bind(companyId)
      .all<{id:string;order_id:string;invoice_id:string|null;journal_status:string|null;ready:boolean}>();},
readDefinitionsPending(id:string | number | null){return nativeCommerceReadFirst<Record<string, unknown>>(RD_FLOW_FULFILLMENT_PENDING,[id],database);},
readDefinitionsReady(id:string | number | null){return database.prepare(`SELECT 1 FROM commerce_fulfillments f WHERE f.order_id=? AND f.invoice_id IS NULL AND (NOT EXISTS(SELECT 1 FROM (${procurementProjectionSources.procurement_bill_match_receipts}) br WHERE br.fulfillment_id=f.id AND br.active=TRUE) OR EXISTS(SELECT 1 FROM (${procurementProjectionSources.procurement_bill_match_receipts}) br JOIN (${procurementProjectionSources.procurement_bill_matches}) m ON m.id=br.match_id WHERE br.fulfillment_id=f.id AND br.active=TRUE AND m.status='approved')) LIMIT 1`).bind(id).first();},
readDefinitionsStockGl(id:string | number | null){return database.prepare(`SELECT 1 FROM commerce_fulfillments f JOIN (${financeProjectionSources.finance_journals}) j ON j.id=f.journal_id WHERE f.order_id=? AND j.status IN ('draft','in_review') LIMIT 1`).bind(id).first();},
readDefinitionsDelivery(source_id:string | number | null){return nativeCommerceReadFirst<{order_id:string}>(RD_FULFILLMENT_ORDER_ID,[source_id],database);},
readPrepareFlowCommandParent(id:string,companyId:string){return database.prepare(COMMERCE_FLOW_PARENT_SQL).bind(id,companyId).first<{order_id:string}>();},
readAssignFlowPrimaryParent(id:string,companyId:string){return database.prepare(COMMERCE_FLOW_PARENT_SQL).bind(id,companyId).first<{order_id:string}>();}};}
