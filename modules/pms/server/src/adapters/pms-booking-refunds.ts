import { assertPmsProviderAuthority } from "@erpx/pms-server/adapters/provider-authority";
import 'server-only';
import { randomUUID } from 'node:crypto';
import { type Snapshot } from "@erpx/pms-server/public/rules/pms";
import { bookingSnapshot, persist, bookingEnv, type BookingPaymentRow } from "@erpx/pms-server/public/pms-booking";
import { effects } from "../public/pms";
import {stripeCall} from '@erpx/pos-server/public/stripe-provider';
import { verifiedStripePaymentTime } from "@erpx/pos-server/public/stripe-payment-time";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase, TransactionalSqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { Effects } from "@erpx/pms-ui/lib/pms-engine";
import { refundRequestContext } from "@erpx/pms-server/adapters/native-refund-context";
import { nativeRefundSettleCommand } from "@erpx/pms-server/adapters/native-refund-command";
import { createPmsBookingRefund, type PmsBookingRefundUnit, type PmsBookingRefundRepository, type Request } from "@erpx/pms-server/application/pms-booking-refunds";
import { holdingResources as resolveResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { requirePmsFinancialRead, withPmsPropertyPurchasedTransaction } from "@erpx/pms-server/adapters/property-purchase-boundary";
import { nativePmsLockFirst, nativePmsReadAll, nativePmsReadFirst, PMS_RD_BOOKING_ALLOCATIONS, PMS_RD_REFUND_REQUEST_ALLOCATIONS, PMS_RD_REFUND_BY_ID, PMS_RD_REFUND_PROPERTY, PMS_RD_REFUND_RECEIPTS, PMS_LOCK_BOOKING_PAYMENT_PROPERTY, PMS_LOCK_BOOKING_REFUND_REQUEST, PMS_RD_WRITE_CONTEXT } from "./native-pms-read";
function unit(db: SqlDatabase, _whole?: TransactionalSqlDatabase, companyId = ''): PmsBookingRefundUnit {
        const write = (kind: string, values: unknown[]): any => nativePmsOwnerWrite(companyId, kind, values);
    void _whole;
    return {
        authorize: (actor,permission)=>assertPmsProviderAuthority(db,actor,permission),
        readPmsBookingPayments: (facts: {
            paymentId: string;
            id: string;
        }) => nativePmsLockFirst<BookingPaymentRow>(PMS_LOCK_BOOKING_PAYMENT_PROPERTY, [facts.paymentId, facts.id], db),
        readPmsBookingRefundRequests: (facts: {
            requestId: `${string}-${string}-${string}-${string}-${string}`;
        }) => nativePmsReadFirst<Request>(PMS_RD_REFUND_BY_ID, [facts.requestId], db),
        readPmsBookingAllocations: (facts: {
            paymentId: string;
        }) => nativePmsReadAll<{
            stay_id: string;
            guest_account_id: string;
            entry_id: string;
            amount_minor: number;
        }>(PMS_RD_BOOKING_ALLOCATIONS, [facts.paymentId], db),
        readPmsBookingRefundRequests2: (facts: {
            paymentId: string;
        }) => nativePmsReadAll<{
            amount_minor: number;
            allocations_json: string;
        }>(PMS_RD_REFUND_REQUEST_ALLOCATIONS, [facts.paymentId], db),
        insertPmsBookingRefundRequests: (facts: {
            requestId: `${string}-${string}-${string}-${string}-${string}`;
            paymentId: string;
            amount: number;
            fact3: string;
            reason: string;
            requestedBy: string;
            now: number;
            now2: number;
        }) => write('pms_w009', [facts.requestId, facts.paymentId, facts.amount, facts.fact3, facts.reason, facts.requestedBy, facts.now, facts.now2]),
        updatePmsBookingPayments: (facts: {
            now: number;
            now2: number;
            paymentId: string;
        }) => write('pms_w010', [facts.now, facts.now2, facts.paymentId]),
        readPmsBookingRefundRequests3: (facts: {
            id: string;
            id2: string;
            companyId: string;
        }) => nativePmsReadFirst<{
            id: string;
            property_id: string;
        }>(PMS_RD_REFUND_PROPERTY, [facts.id, facts.id2, facts.companyId], db),
        readWriteContext: () => nativePmsReadFirst(PMS_RD_WRITE_CONTEXT, [], db),
        readPmsBookingRefundRequests4: (facts: {
            id: string;
        }) => nativePmsLockFirst<Request>(PMS_LOCK_BOOKING_REFUND_REQUEST, [facts.id], db),
        updatePmsBookingRefundRequests: (facts: {
            userId: string;
            fact1: number;
            id: string;
        }) => write('pms_w011', [facts.userId, facts.fact1, facts.id]),
        updatePmsBookingPayments2: (facts: {
            userId: string;
            fact1: number;
            payment_id: string;
        }) => write('pms_w012', [facts.userId, facts.fact1, facts.payment_id]),
        readPmsRecords: (facts: {
            companyId: string;
        }) => nativePmsReadAll<{
            id: string;
            payment_id: string;
            property_id: string;
            amount_minor: number;
            status: string;
            refund_state: string;
            last_error: string | null;
            reason: string;
            created_at: number;
            needs_receipt_recovery: boolean;
        }>(PMS_RD_REFUND_RECEIPTS, [facts.companyId], db),
        persist: (arg0: Snapshot, arg1: Map<string, string>) => persist(db, arg0, arg1),
        bookingSnapshot: (arg0: string, arg1?: undefined, arg2?: true) => bookingSnapshot(db, arg0, arg1, arg2),
        effects: (arg0: WorkContext, arg1: Snapshot, arg2: Effects) => effects(db, arg0, arg1, arg2),
    };
}
function repository(db: TransactionalSqlDatabase, companyId = ''): PmsBookingRefundRepository { return { ...unit(db, db, companyId), transaction: (work, purchase) => withPmsPropertyPurchasedTransaction(db, tx => work(unit(tx, db, companyId)), purchase) }; }
const application = createPmsBookingRefund({ clock: { now: () => Date.now() }, uuid: randomUUID, hash: value => createHash("sha256").update(value).digest("hex"), liveEnabled: () => process.env.PMS_STRIPE_LIVE_ENABLED, require: requirePermission, error: (status, code, message) => new ApiError(status, code, message), forActor: async (actor) => { const database=(await resolveResources(actor.holdingId)).write; await requirePmsFinancialRead(database,actor); return unit(database, undefined, actor.companyId); }, stripeCall: (...args) => stripeCall(...args), verifiedStripePaymentTime: (...args) => verifiedStripePaymentTime(...args), bookingEnv: (...args) => bookingEnv(...args), refundRequestContext });
import { createHash } from "node:crypto";
import { nativePmsOwnerWrite } from "@erpx/pms-ui/public/native-pms";
export function requestBookingRefund(tx: SqlDatabase, s: Snapshot, paymentId: string, wanted: Array<{
    stayId: string;
    amount: number;
}>, reason: string, requestedBy: string, now = Date.now(), requestId = randomUUID()) { return application.requestBookingRefund(unit(tx, undefined), s, paymentId, wanted, reason, requestedBy, now, requestId); }
export function approveBookingRefund(db: TransactionalSqlDatabase, actor: WorkContext, id: string) { return application.approveBookingRefund(repository(db, actor.companyId), actor, id); }
export function bookingRefundsForFinance(actor: WorkContext) { return application.bookingRefundsForFinance(actor); }
export function processBookingRefund(_db: TransactionalSqlDatabase, incoming: Pick<Headers, 'get'>, holdingId: string, id: string, now = Date.now()) { void _db; return nativeRefundSettleCommand(incoming, holdingId, id, now); }
