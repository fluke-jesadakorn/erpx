import 'server-only';
import {INVENTORY_RD_INITIAL_ENTRY_SERVICE_HISTORY,INVENTORY_RD_INITIAL_ENTRY_SERVICE_NEW,nativeInventoryReadFirst} from './native-inventory-read';
import {loadIamAuthority} from '@erpx/identity-access-server/public/iam-store';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {serviceInitialPhysicalStockCountSource} from '@erpx/inventory-server/adapters/service-initial-physical-stock-count-source';
export type ServiceInitialPhysicalStockCountProductScope={companyId:string;branchId:string|null;departmentId:string|null;userId:string;assignmentId:string;assignmentVersion:number;role:string;sessionId:string};
export async function serviceInitialPhysicalStockCountProductEntry(database:SqlDatabase,scope:ServiceInitialPhysicalStockCountProductScope,target:{countId?:string}){
 if(scope.departmentId||!scope.sessionId||!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1)return null;
 try{await loadIamAuthority(database,scope.companyId,scope.userId,scope.role,scope.sessionId);}catch(error){if(error instanceof ApiError&&(error.status===401||error.status===403))return null;throw error;}
 const count=target.countId?await serviceInitialPhysicalStockCountSource(database,scope,target.countId):null;if(target.countId&&!count)return null;
 const result=await nativeInventoryReadFirst<{id:string}>(target.countId?INVENTORY_RD_INITIAL_ENTRY_SERVICE_HISTORY:INVENTORY_RD_INITIAL_ENTRY_SERVICE_NEW,[scope.companyId,scope.branchId,scope.assignmentId,scope.userId,scope.role,scope.assignmentVersion,scope.assignmentId,scope.userId,scope.role,...(target.countId?[]:[scope.assignmentId,scope.userId,scope.role])],database);
 return result?{capability:'service.parts-assets' as const,purchasePurpose:'history' as const}:null;
}
