import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeSalesReadFirst} from './native-sales-read';
export async function workflowCustomerNotificationId(db:SqlDatabase,fulfillmentId:string){return (await nativeSalesReadFirst<{id:string}>('sales_rd_notification_by_fulfillment',[fulfillmentId],db))?.id??null;}
