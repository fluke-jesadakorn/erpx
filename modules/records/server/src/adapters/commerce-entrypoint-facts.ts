import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeRecordsReadFirst, RECORDS_RD_COMMERCE_ENTRYPOINT_LINKED_REQUEST } from './native-records-read';
export function commerceEntrypointRecordFacts(db:SqlDatabase){return {
 linkedRequest:(companyId:string,orderId:string)=>nativeRecordsReadFirst<{id:string;title:string}>(RECORDS_RD_COMMERCE_ENTRYPOINT_LINKED_REQUEST,[companyId,orderId],companyId,db)
 };}
