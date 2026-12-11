import "server-only";
import {one} from '@erpx/platform-runtime-server/public/runtime/sql';
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativePmsOwnerWrite} from "@erpx/pms-ui/public/native-pms";
import {nativePmsReadFirst} from './native-pms-read';
import {pmsRefundPaymentJoinHeadSql} from './pms-read-tail-r34-sql';
import {PMS_STRIPE_PAYMENT_ID_HEAD_SQL} from './pms-read-tail-r37-sql';

export function posStripePmsFacts(db:SqlDatabase,companyId = ''){return {
readPmsStripePayments1:(facts:{counterId:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>nativePmsReadFirst<Record<string,string|number|boolean|null>>('pms_rd_pos_stripe_payment',[facts.counterId,facts.company_id,facts.account_id,facts.livemode],db),
writePmsStripePayments1:(facts:{provider_created_at:string | number | true;counterId:string;})=>nativePmsOwnerWrite(companyId,'pms_w098',[facts.provider_created_at,facts.counterId]),
readPmsBookingPayments1:(facts:{bookingId:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>nativePmsReadFirst<Record<string,string|number|boolean|null>>('pms_rd_pos_booking_payment',[facts.bookingId,facts.company_id,facts.account_id,facts.livemode],db),
writePmsBookingPayments1:(facts:{provider_created_at:string | number | true;bookingId:string;})=>nativePmsOwnerWrite(companyId,'pms_w099',[facts.provider_created_at,facts.bookingId]),
readPmsStripePayments2:(facts:{counterId:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>nativePmsReadFirst<Record<string,string|number|boolean|null>>('pms_rd_pos_stripe_payment',[facts.counterId,facts.company_id,facts.account_id,facts.livemode],db),
readPmsBookingPayments2:(facts:{bookingId:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>nativePmsReadFirst<Record<string,string|number|boolean|null>>('pms_rd_pos_booking_payment',[facts.bookingId,facts.company_id,facts.account_id,facts.livemode],db),
readPmsBookingPayments3:(facts:{bookingId:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>nativePmsReadFirst<Record<string,string|number|boolean|null>>('pms_rd_pos_booking_payment_id_status',[facts.bookingId,facts.company_id,facts.account_id,facts.livemode],db),
readPmsStripePayments3:(facts:{counterId:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>one(db,`${PMS_STRIPE_PAYMENT_ID_HEAD_SQL} id=? AND company_id=? AND account_id=? AND livemode=? AND state='succeeded'`,facts.counterId,facts.company_id,facts.account_id,facts.livemode),
readPmsBookingRefundRequests1:(facts:{source:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>one(db,`${pmsRefundPaymentJoinHeadSql('requestId')} WHERE r.provider_id=? AND p.company_id=? AND p.account_id=? AND p.livemode=?`,facts.source,facts.company_id,facts.account_id,facts.livemode),
readPmsStripePayments4:(facts:{source:string;company_id:string | number | boolean | null;account_id:string | number | boolean | null;livemode:string | number | boolean | null;})=>one(db,`${PMS_STRIPE_PAYMENT_ID_HEAD_SQL} refund_id=? AND company_id=? AND account_id=? AND livemode=? AND state='succeeded'`,facts.source,facts.company_id,facts.account_id,facts.livemode),
readPmsProperties1:(facts:{companyId:string;})=>nativePmsReadFirst<Record<string,string|number|boolean|null>>('pms_rd_pos_property_config_booking',[facts.companyId],db),
readPmsProperties2:(facts:{companyId:string;})=>nativePmsReadFirst<Record<string,string|number|boolean|null>>('pms_rd_pos_property_config_stripe',[facts.companyId],db)
};}
