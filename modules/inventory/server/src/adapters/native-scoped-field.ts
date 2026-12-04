import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {INVENTORY_RD_ATTACHMENT_LOT_IMAGE,INVENTORY_RD_ATTACHMENT_QUALITY_IMAGE,INVENTORY_RD_COUNT_ATTACHMENT_IMAGE,INVENTORY_RD_COUNT_ATTACHMENT_QUALITY_IMAGE,INVENTORY_RD_COUNT_RECORD_EXISTS,INVENTORY_RD_LOT_BALANCE_VERSION,INVENTORY_RD_STOCK_HISTORY_EXISTS,INVENTORY_RD_TRANSFER_STATUS,nativeInventoryReadFirst} from './native-inventory-read';

/** Owner-native successors of the r33 scoped-field point reads. The Rust
 * registry owns every byte-identical statement; these bridges emit no SQL and
 * execute on the caller's already-open unit. */
export async function lotBalanceVersion(database:SqlDatabase,lotId:string|number|null,warehouseId:string|number|null):Promise<{version:number}|null>{
  return nativeInventoryReadFirst<{version:number}>(INVENTORY_RD_LOT_BALANCE_VERSION,[lotId,warehouseId],database);
}

export async function transferStatus(database:SqlDatabase,id:string,companyId:string):Promise<{status:string}|null>{
  return nativeInventoryReadFirst<{status:string}>(INVENTORY_RD_TRANSFER_STATUS,[id,companyId],database);
}

/** Count-attachment owner witness image. The caller compares the exact text. */
export async function countAttachmentImage(database:SqlDatabase,id:string,companyId:string):Promise<string|null>{
  const row=await nativeInventoryReadFirst<{image:string}>(INVENTORY_RD_COUNT_ATTACHMENT_IMAGE,[id,companyId],database);
  return row?.image??null;
}

/** Count-attachment controlled-disposal witness image. */
export async function countAttachmentQualityImage(database:SqlDatabase,id:string,companyId:string):Promise<string|null>{
  const row=await nativeInventoryReadFirst<{image:string}>(INVENTORY_RD_COUNT_ATTACHMENT_QUALITY_IMAGE,[id,companyId],database);
  return row?.image??null;
}

/** Attachment-read Inventory lot image for the selected lot ids. */
export async function attachmentLotImage(database:SqlDatabase,companyId:string,lotIds:readonly string[]):Promise<string|null>{
  const row=await nativeInventoryReadFirst<{image:string}>(INVENTORY_RD_ATTACHMENT_LOT_IMAGE,[companyId,JSON.stringify(lotIds)],database);
  return row?.image??null;
}

/** Attachment-read Quality disposal witness image. */
export async function attachmentQualityImage(database:SqlDatabase,id:string,companyId:string):Promise<string|null>{
  const row=await nativeInventoryReadFirst<{image:string}>(INVENTORY_RD_ATTACHMENT_QUALITY_IMAGE,[id,companyId],database);
  return row?.image??null;
}

/** Stock-history existence probe with the original warehouse/product pairs and
 * the excluded count id in the same bind order. */
export async function stockHistoryExists(database:SqlDatabase,warehouseId:string,productId:string,except:string|null):Promise<boolean>{
  const row=await nativeInventoryReadFirst<{history:boolean}>(INVENTORY_RD_STOCK_HISTORY_EXISTS,[warehouseId,productId,warehouseId,productId,warehouseId,productId,warehouseId,productId,warehouseId,productId,warehouseId,productId,except,except],database);
  return row?.history===true;
}

/** Count-record existence probe used before the purchased read gate. */
export async function countRecordExists(database:SqlDatabase,id:string):Promise<boolean>{
  return !!(await nativeInventoryReadFirst<Record<string,unknown>>(INVENTORY_RD_COUNT_RECORD_EXISTS,[id],database));
}
