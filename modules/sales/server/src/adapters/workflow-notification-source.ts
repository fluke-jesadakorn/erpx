import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeSalesReadFirst,SALES_RD_NOTIFICATION_BY_FULFILLMENT} from './native-sales-read';
export async function workflowCustomerNotificationId(db:SqlDatabase,fulfillmentId:string){return (await nativeSalesReadFirst<{id:string}>(SALES_RD_NOTIFICATION_BY_FULFILLMENT,[fulfillmentId],db))?.id??null;}
