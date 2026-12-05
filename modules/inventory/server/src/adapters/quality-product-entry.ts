import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {QualityProductEntryScope} from "@erpx/quality-server/public/rules/product-entry";
import {INVENTORY_RD_QUALITY_PRODUCT_ENTRY,nativeInventoryReadFirst} from './native-inventory-read';
/** Only a proven existing Sales disposal Count. This does not grant Supply's
 * collection, preparation, amendment or recount capabilities. */
export async function salesQualityCountProductEntry(database:SqlDatabase,scope:QualityProductEntryScope,id:string){
 if(scope.departmentId||!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1)return null;
 const row=await nativeInventoryReadFirst<{exists:boolean}>(INVENTORY_RD_QUALITY_PRODUCT_ENTRY,[id,scope.companyId,scope.branchId,scope.branchId,scope.assignmentId,scope.userId,scope.role,scope.assignmentId,scope.assignmentVersion],database);
 return row?{capability:"sales.orders",purchasePurpose:"history" as const}:null;
}
