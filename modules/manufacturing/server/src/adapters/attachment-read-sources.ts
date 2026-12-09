import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {executeNativeFirst} from '@erpx/platform-runtime-server/public/native-plan';
import {manufacturingPurchaseSourceReadLocks} from '@erpx/manufacturing-server/adapters/purchases';
import {nativeManufacturingLock,nativeManufacturingPlan,MANUFACTURING_LOCK_ATTACHMENT_SOURCES,MANUFACTURING_RD_ATTACHMENT_SPECIFICATION_IMAGE,MANUFACTURING_RD_ATTACHMENT_SCENARIO_IMAGE,MANUFACTURING_RD_ATTACHMENT_ORDER_IMAGE} from './native-manufacturing-read';

export function isManufacturingAttachmentReadTarget(target:string){return target==='manufacturing_spec'||target==='production_run'||target==='planning_scenario';}
export async function manufacturingAttachmentReadSourceLocks(database:SqlDatabase){
 return [...manufacturingPurchaseSourceReadLocks(database,true),...await nativeManufacturingLock(MANUFACTURING_LOCK_ATTACHMENT_SOURCES,[],database)];
}
/** Full native current headers supplement the original command lineage, which
 * intentionally omits fields a command is allowed to change itself. Optional
 * lineage remains optional for an original default-disabled legacy File read.
 * Each target plans one exact registered native image statement on the owner
 * route (binds [id, companyId]) and executes it on the caller's open unit,
 * keeping the `.first<string>('image')` column semantics. */
export async function manufacturingAttachmentReadSourceImage(database:SqlDatabase,companyId:string,target:string,id:string){
 if(!isManufacturingAttachmentReadTarget(target))throw new Error('MANUFACTURING_FILE_SOURCE_TARGET_REQUIRED');
 const kind=target==='manufacturing_spec'?MANUFACTURING_RD_ATTACHMENT_SPECIFICATION_IMAGE:target==='planning_scenario'?MANUFACTURING_RD_ATTACHMENT_SCENARIO_IMAGE:MANUFACTURING_RD_ATTACHMENT_ORDER_IMAGE;
 return executeNativeFirst<string>(database,await nativeManufacturingPlan(kind,{id,companyId}),'image');
}
