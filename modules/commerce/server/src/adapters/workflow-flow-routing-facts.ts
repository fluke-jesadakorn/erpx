import { nativeCommerceReadAll, nativeCommerceReadFirst, RD_FLOW_DEFINITIONS_READY, RD_FLOW_DEFINITIONS_STOCK_GL, RD_FLOW_FULFILLMENT_PENDING, RD_FLOW_PARENT, RD_FLOW_SERVICE_ORDER, RD_FULFILLMENT_ORDER_ID, RD_WORK_FULFILLMENTS_ROWS } from './native-commerce-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
export function createFlowRoutingSourceRepository(database:SqlDatabase){return {readServiceOrder(companyId:string,id:string){return nativeCommerceReadFirst(RD_FLOW_SERVICE_ORDER,[id,companyId],database);},readWorkFulfillmentsRows(companyId:string){return nativeCommerceReadAll<{id:string;order_id:string;invoice_id:string|null;journal_status:string|null;ready:boolean}>(RD_WORK_FULFILLMENTS_ROWS,[companyId],database).then(results=>({results}));},
readDefinitionsPending(id:string | number | null){return nativeCommerceReadFirst<Record<string, unknown>>(RD_FLOW_FULFILLMENT_PENDING,[id],database);},
readDefinitionsReady(id:string | number | null){return nativeCommerceReadFirst(RD_FLOW_DEFINITIONS_READY,[id],database);},
readDefinitionsStockGl(id:string | number | null){return nativeCommerceReadFirst(RD_FLOW_DEFINITIONS_STOCK_GL,[id],database);},
readDefinitionsDelivery(source_id:string | number | null){return nativeCommerceReadFirst<{order_id:string}>(RD_FULFILLMENT_ORDER_ID,[source_id],database);},
readPrepareFlowCommandParent(id:string,companyId:string){return nativeCommerceReadFirst<{order_id:string}>(RD_FLOW_PARENT,[id,companyId],database);},
readAssignFlowPrimaryParent(id:string,companyId:string){return nativeCommerceReadFirst<{order_id:string}>(RD_FLOW_PARENT,[id,companyId],database);}};}
