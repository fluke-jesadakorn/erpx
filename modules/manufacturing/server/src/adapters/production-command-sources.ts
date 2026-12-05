import {productionReadProjection as productioncommerceProjection} from '@erpx/commerce-server/public/production-read-projections';
import type {SqlDatabase,SqlResult} from '@erpx/platform-runtime-server/public/runtime/types';import type {Row} from '@erpx/commerce-server/public/commerce';import {assertion} from "@erpx/workflow-server/public/command-assertions";import {ownerWrite} from '@erpx/manufacturing-server/adapters/native-owner-write';
import {nativeManufacturingReadAll,nativeManufacturingReadFirst,nativeManufacturingGuard,MANUFACTURING_RD_SPECIFICATION,MANUFACTURING_RD_SPECIFICATION_VERSION,MANUFACTURING_RD_SPECIFICATION_LINES,MANUFACTURING_RD_ORDER_SPECIFICATION_LINES,MANUFACTURING_RD_ORDERS,MANUFACTURING_RD_ORDER_DETAIL,MANUFACTURING_RD_ORDER_EVENTS,MANUFACTURING_RD_PRODUCT_GENEALOGY,MANUFACTURING_RD_ACCOUNTING_PROFILES,MANUFACTURING_RD_MATERIAL_RESERVATIONS,MANUFACTURING_RD_ORDER_POSTINGS,MANUFACTURING_RD_ORDER_OPERATIONS,MANUFACTURING_RD_LOT_GENEALOGY,MANUFACTURING_RD_SPECIFICATIONS,MANUFACTURING_RD_OPEN_ORDERS,MANUFACTURING_RD_MATERIAL_RESERVATION,MANUFACTURING_RD_SPECIFICATION_OPERATION,MANUFACTURING_RD_COST_SNAPSHOT,MANUFACTURING_RD_REPORT_ACTOR_LATEST,MANUFACTURING_RD_REPORT_ACTOR_VERSION,MANUFACTURING_GUARD_APPROVED_SPECIFICATION,MANUFACTURING_GUARD_INDEPENDENT_QC,MANUFACTURING_GUARD_ORDER_VERSION,MANUFACTURING_GUARD_CURRENT_MATERIAL_RESERVATION} from './native-manufacturing-read';
import {manufacturingExistsSelect,manufacturingIdSelect} from './manufacturing-read-sql-fragments';
import {manufacturingOrderJoinSelect} from './manufacturing-read-tail-r15-sql';

/** A null specification id binds SQL NULL on the live unit and matches no row;
 * the native plan requires a specification id, so fail with the same empty
 * projection instead of planning an invalid scope. No SQL is emitted here. */
const emptyRows = <T>():SqlResult<T> => ({results:[],success:true,meta:{changes:0,duration:0}});

/** Owner-local fixed guard SQL: the completed-operation witness shared by the
 * routing-completion and operation-sequence guards. Both guards execute the
 * identical nested EXISTS on the caller's open production unit; one definition
 * keeps them from drifting and removes the redundant TypeScript SQL. It stays a
 * live statement inside its assertion on the same transaction and snapshot (no
 * fail-closed live-read replacement) and is deliberately outside the RD_* read
 * plan registry (an atomic witness, not a projection). */
const operationEventDoneGuardSql =
  "AND NOT EXISTS(SELECT 1 FROM manufacturing_operation_events e WHERE e.order_id=? AND e.operation_id=op.id))";
/** Owner-local fixed SQL: the specification-operation EXISTS prefix shared by
 * the routing-completion and operation-sequence guards. Its trailing optional
 * predicate keeps the two guards' text byte for byte while keeping one fixed
 * definition on this caller unit. It is an atomic witness, not a projection,
 * and stays outside the RD_* read-plan registry. */
const specificationOperationsGuardSql=(extra=" ")=>`NOT EXISTS(${manufacturingExistsSelect("manufacturing_specification_operations op",`op.specification_id=?${extra}`)}`;

export function productionCommandSources(db:SqlDatabase){
  /** One owner-local assertion per identical guard family keeps the caller
   * unit's atomic witness, bind order and SQL text unchanged while removing
   * the duplicated TypeScript call sites. */
  const approvedSpecGuard=(key:string,value:"specification-source",specificationId:string,companyId:string,version:number)=>nativeManufacturingGuard(db,key,value,MANUFACTURING_GUARD_APPROVED_SPECIFICATION,{id:specificationId,companyId,version});
  const independentQcGuard=(key:string,value:"independent-qc",id:string,version:number,userId:string)=>nativeManufacturingGuard(db,key,value,MANUFACTURING_GUARD_INDEPENDENT_QC,{orderId:id,version,userId});
  const completedRoutingGuard=(key:string,value:"completed-routing" | "routing-sequence",specificationId:string,orderId:string,ordinal?:number)=>assertion(db,key,value,`${specificationOperationsGuardSql(ordinal===undefined ? " " : " AND op.ordinal<? ")}${operationEventDoneGuardSql}`,ordinal===undefined ? [specificationId,orderId] : [specificationId,ordinal,orderId]);
  const latestReportActor=(id:string)=>nativeManufacturingReadFirst<string>(MANUFACTURING_RD_REPORT_ACTOR_LATEST,{orderId:id},db);
  return {async specification(value:(string | number)[],v:number|undefined){return v!==undefined
    ? nativeManufacturingReadFirst<Row>(MANUFACTURING_RD_SPECIFICATION_VERSION,{id:String(value[0]),companyId:String(value[1]),version:v},db)
    : nativeManufacturingReadFirst<Row>(MANUFACTURING_RD_SPECIFICATION,{id:String(value[0]),companyId:String(value[1])},db);},
async specifications(companyId:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_SPECIFICATIONS,{companyId},db);},
async orders(companyId:string,branchId:string | null,_branchId2:string | null){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_ORDERS,{companyId,branchId:branchId ?? undefined},db);},
async accountingProfiles(companyId:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_ACCOUNTING_PROFILES,{companyId},db);},
async specificationLines(specificationId:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_SPECIFICATION_LINES,{specificationId},db);},
guardScenarioSpecification(key:string,value:"specification-source",specificationId:string,companyId:string,specificationVersion:number){return approvedSpecGuard(key,value,specificationId,companyId,specificationVersion);},
guardRecommendationSpecification(key:string,value:"specification-source",value2:string,companyId:string,value3:number){return approvedSpecGuard(key,value,value2,companyId,value3);},
 prepareManufacturingOrder(orderId:string,companyId:string,branch_id:string | number | null,warehouse_id:string | number | null,id:string,specification_id:string | number | null,specification_version:string | number | null,recommended_quantity_milli:string | number | null,userId:string,now:number,now2:number){return ownerWrite('order.create',[orderId,companyId,branch_id,warehouse_id,id,specification_id,specification_version,recommended_quantity_milli,userId,now,now2],String(orderId));},
 prepareManufacturingReleaseEvent(value:string,orderId:string,userId:string,reason:string,now:number){return ownerWrite('order.release-event',[value,orderId,userId,reason,now],String(orderId));},
async scopedOrder(id:string,companyId:string,branchId:string | null,branchId2:string | null){return db
      .prepare(
        manufacturingOrderJoinSelect(
          "o.*,s.output_product_id,s.batch_quantity_milli,p.tracking_mode output_tracking_mode",
          ` ${productioncommerceProjection.outputProduct}`,
          "o.id=? AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?)",
        ),
      )
      .bind(id, companyId, branchId, branchId2)
      .first<Row>();},
async orderSpecificationLines(specification_id:string | number | null){return specification_id==null
        ? emptyRows<Row>()
        : nativeManufacturingReadAll<Row>(MANUFACTURING_RD_ORDER_SPECIFICATION_LINES,{specificationId:String(specification_id)},db);},
lockOrder(id:string){return db.prepare(`${manufacturingIdSelect("manufacturing_orders")} WHERE id=? FOR UPDATE`).bind(id);},
guardOrderVersion(key:string,value:"order",id:string,expectedVersion:number,status:string | number | null){return nativeManufacturingGuard(db,key,value,MANUFACTURING_GUARD_ORDER_VERSION,{id,version:expectedVersion,status:status==null?undefined:String(status)});},
 prepareMaterialReservation(value:string,id:string,warehouse_id:string | number | null,product_id:string | number | null,required:number,expiresAt:number,userId:string,now:number){return ownerWrite('order.reservation',[value,id,warehouse_id,product_id,required,expiresAt,userId,now],String(id));},
async materialReservation(id:string,product_id:string | number | null){return product_id==null
          ? null
          : nativeManufacturingReadFirst<Row>(MANUFACTURING_RD_MATERIAL_RESERVATION,{orderId:id,productId:String(product_id)},db);},
guardCurrentMaterialReservation(key:string,value:string,id:string | number | null,now:number){return nativeManufacturingGuard(db,key,value,MANUFACTURING_GUARD_CURRENT_MATERIAL_RESERVATION,{id:String(id),now});},
guardCompleteRouting(key:string,value:"completed-routing",value2:string,id:string){return completedRoutingGuard(key,value,value2,id);},
 prepareOutputReport(value:number,value2:number,value3:number,value4:number,id:string){return ownerWrite('order.output-report',[value,value2,value3,value4,id],String(id));},
async lastReportActor(id:string){return latestReportActor(id);},
guardIndependentPass(key:string,value:"independent-qc",id:string,expectedVersion:number,userId:string){return independentQcGuard(key,value,id,expectedVersion,userId);},
async currentReportActor(id:string,expectedVersion:number){return nativeManufacturingReadFirst<string>(MANUFACTURING_RD_REPORT_ACTOR_VERSION,{orderId:id,version:expectedVersion},db);},
guardIndependentFail(key:string,value:"independent-qc",id:string,expectedVersion:number,userId:string){return independentQcGuard(key,value,id,expectedVersion,userId);},
async lastOutputReportActor(id:string){return latestReportActor(id);},
async operation(operationId:string,specification_id:string | number | null){return specification_id==null
      ? null
      : nativeManufacturingReadFirst<Row>(MANUFACTURING_RD_SPECIFICATION_OPERATION,{id:operationId,specificationId:String(specification_id)},db);},
guardOperationSequence(key:string,value:"routing-sequence",value2:string,value3:number,id:string){return completedRoutingGuard(key,value,value2,id,value3);},
 prepareOperationEvent(value:string,id:string,operationId:string,next:number,laborMinutes:number,machineMinutes:number,reason:string,userId:string,now:number){return ownerWrite('order.operation-event',[value,id,operationId,next,laborMinutes,machineMinutes,reason,userId,now],String(id));},
 prepareReservationRelease(id:string){return ownerWrite('order.reservation-release',[id],String(id));},
 prepareOrderTransition(status:string,now:number,id:string){return ownerWrite('order.transition',[status,now,id],String(id));},
 prepareOrderEvent(value:string,id:string,next:number,action:"cancel" | "reserve" | "issue" | "report" | "pass-qc" | "fail-qc" | "rework" | "scrap" | "complete-operation",userId:string,reason:string,status:string,value2:string,now:number){return ownerWrite('order.event',[value,id,next,action,userId,reason,status,value2,now],String(id));},
async detailedOrder(id:string,companyId:string,branchId:string | null,_branchId2:string | null){return nativeManufacturingReadFirst<Row>(MANUFACTURING_RD_ORDER_DETAIL,{id,companyId,branchId:branchId ?? undefined},db);},
async orderReservations(id:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_MATERIAL_RESERVATIONS,{orderId:id},db);},
async orderEvents(id:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_ORDER_EVENTS,{orderId:id},db);},
async costSnapshot(id:string){return nativeManufacturingReadFirst<Row>(MANUFACTURING_RD_COST_SNAPSHOT,{orderId:id},db);},
async productGenealogy(id:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_PRODUCT_GENEALOGY,{orderId:id},db);},
async orderPostings(id:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_ORDER_POSTINGS,{orderId:id},db);},
async orderOperations(id:string,specification_id:string | number | null){return specification_id==null
      ? emptyRows<Row>()
      : nativeManufacturingReadAll<Row>(MANUFACTURING_RD_ORDER_OPERATIONS,{orderId:id,specificationId:String(specification_id)},db);},
async lotGenealogy(id:string){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_LOT_GENEALOGY,{orderId:id},db);},
async openOrders(companyId:string,branchId:string | null,_branchId2:string | null){return nativeManufacturingReadAll<Row>(MANUFACTURING_RD_OPEN_ORDERS,{companyId,branchId:branchId ?? undefined},db);}};}
