import { parseGuestAccountJson } from "@erpx/identity-access-ui/lib/guest-account-compat";
import type { Snapshot } from "@erpx/pms-server/domain/pms";
import { executePms } from "@erpx/pms-ui/lib/pms-engine";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { Effects } from "@erpx/pms-ui/lib/pms-engine";
import type { Clock } from "@erpx/platform-shared-server/application/ports";
import type { BookingPaymentRow } from "@erpx/pms-server/public/pms-booking";
import type { PmsPropertyPurchaseRequest } from "@erpx/pms-server/domain/property-purchases";
export type PmsProviderRows<Row> = {
    results: Row[];
};
export type PmsProviderWrite = {
    run(): Promise<PmsProviderRows<Record<string, unknown>>>;
};
export type PmsBookingRefundUnit = {
    authorize(actor: WorkContext, permission: string): Promise<void>;
    readPmsBookingPayments(facts: {
        paymentId: string;
        id: string;
    }): Promise<BookingPaymentRow | null>;
    readPmsBookingRefundRequests(facts: {
        requestId: `${string}-${string}-${string}-${string}-${string}`;
    }): Promise<Request | null>;
    readPmsBookingAllocations(facts: {
        paymentId: string;
    }): Promise<PmsProviderRows<{
        stay_id: string;
        guest_account_id: string;
        entry_id: string;
        amount_minor: number;
    }>>;
    readPmsBookingRefundRequests2(facts: {
        paymentId: string;
    }): Promise<PmsProviderRows<{
        amount_minor: number;
        allocations_json: string;
    }>>;
    insertPmsBookingRefundRequests(facts: {
        requestId: `${string}-${string}-${string}-${string}-${string}`;
        paymentId: string;
        amount: number;
        fact3: string;
        reason: string;
        requestedBy: string;
        now: number;
        now2: number;
    }): Promise<PmsProviderRows<Record<string, unknown>>>;
    updatePmsBookingPayments(facts: {
        now: number;
        now2: number;
        paymentId: string;
    }): Promise<PmsProviderRows<Record<string, unknown>>>;
    readPmsBookingRefundRequests3(facts: {
        id: string;
        id2: string;
        companyId: string;
    }): Promise<{
        id: string;
        property_id: string;
    } | null>;
    readWriteContext(facts: Record<string, never>): Promise<Record<string, unknown> | null>;
    readPmsBookingRefundRequests4(facts: {
        id: string;
    }): Promise<Request | null>;
    updatePmsBookingRefundRequests(facts: {
        userId: string;
        fact1: number;
        id: string;
    }): Promise<PmsProviderRows<Record<string, unknown>>>;
    updatePmsBookingPayments2(facts: {
        userId: string;
        fact1: number;
        payment_id: string;
    }): Promise<PmsProviderRows<Record<string, unknown>>>;
    readPmsRecords(facts: {
        companyId: string;
    }): Promise<PmsProviderRows<{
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
    }>>;
    persist(arg0: Snapshot, arg1: Map<string, string>): Promise<void>;
    bookingSnapshot(arg0: string, arg1?: undefined, arg2?: true): Promise<Snapshot>;
    effects(arg0: WorkContext, arg1: Snapshot, arg2: Effects): Promise<void>;
};
export type PmsBookingRefundRepository = PmsBookingRefundUnit & {
    transaction<Result>(work: (unit: PmsBookingRefundUnit) => Promise<Result>, purchase?: PmsPropertyPurchaseRequest): Promise<Result>;
};
export type PmsBookingRefundPorts = {
    clock: Clock;
    uuid(): `${string}-${string}-${string}-${string}-${string}`;
    hash(value: string): string;
    liveEnabled(): string | undefined;
    require(actor: WorkContext, permission: string): void;
    error(status: number, code: string, message: string): Error;
    forActor(actor: WorkContext): Promise<PmsBookingRefundUnit>;
    stripeCall: typeof import("@erpx/pos-server/public/pos-stripe").stripeCall;
    verifiedStripePaymentTime: typeof import("@erpx/pos-server/public/stripe-payment-time").verifiedStripePaymentTime;
    bookingEnv: typeof import("@erpx/pms-server/public/pms-booking").bookingEnv;
};
export type Part = {
    stayId: string;
    guestAccountId: string;
    entryId: string;
    amount: number;
};
export type Request = {
    id: string;
    payment_id: string;
    amount_minor: number;
    allocations_json: string;
    reason: string;
    requested_by: string;
    approved_by: string | null;
    provider_id: string | null;
    state: string;
    generation: number;
    legacy_review?: boolean;
};
export function createPmsBookingRefund(ports: PmsBookingRefundPorts) {
    const providerActor = (now: number) => ({ userId: 'system:stripe', now, uuid: ports.uuid, independent: () => false });
    /** Called while the Property lock is held. Reserve original receipts before another command can consume them. */
    async function requestBookingRefund(tx: PmsBookingRefundUnit, s: Snapshot, paymentId: string, wanted: Array<{
        stayId: string;
        amount: number;
    }>, reason: string, requestedBy: string, now = ports.clock.now(), requestId = ports.uuid()) {
        const payment = await tx.readPmsBookingPayments({ paymentId: paymentId, id: s.property.id });
        if (!payment || !['confirmed', 'cancelled'].includes(payment.status))
            throw ports.error(409, 'PMS_REFUND_NOT_AVAILABLE', 'Choose a confirmed original payment');
        const prior = await tx.readPmsBookingRefundRequests({ requestId: requestId });
        if (prior) {
            const old = parseGuestAccountJson(prior.allocations_json) as Part[];
            if (prior.payment_id !== paymentId || prior.reason !== reason || prior.requested_by !== requestedBy || JSON.stringify(old.map(p => ({ stayId: p.stayId, amount: p.amount }))) !== JSON.stringify(wanted))
                throw ports.error(409, 'PMS_REFUND_KEY_REUSED', 'Use a new refund request key');
            return prior;
        }
        const sources = (await tx.readPmsBookingAllocations({ paymentId: paymentId })).results;
        const previous = (await tx.readPmsBookingRefundRequests2({ paymentId: paymentId })).results;
        const used = previous.flatMap(r => parseGuestAccountJson(r.allocations_json) as Part[]);
        const parts: Part[] = [];
        for (const selection of wanted) {
            if (!Number.isSafeInteger(selection.amount) || selection.amount <= 0)
                throw ports.error(422, 'PMS_REFUND_INPUT', 'Enter a positive amount');
            const source = sources.find(p => p.stay_id === selection.stayId);
            const consumed = used.filter(p => p.stayId === selection.stayId).reduce((n, p) => n + p.amount, 0) + parts.filter(p => p.stayId === selection.stayId).reduce((n, p) => n + p.amount, 0);
            if (!source || selection.amount > Number(source.amount_minor) - consumed)
                throw ports.error(409, 'PMS_REFUND_EXCEEDS_PAYMENT', 'Refund exceeds the remaining original receipt');
            parts.push({ stayId: source.stay_id, guestAccountId: source.guest_account_id, entryId: source.entry_id, amount: selection.amount });
        }
        const amount = parts.reduce((n, p) => n + p.amount, 0);
        if (!amount || previous.reduce((n, p) => n + Number(p.amount_minor), 0) + amount > Number(payment.amount_minor))
            throw ports.error(409, 'PMS_REFUND_EXCEEDS_PAYMENT', 'Cumulative refunds exceed the payment');
        const before = new Map(s.records.map(r => [r.id, JSON.stringify(r)]));
        for (const part of parts)
            executePms(s, 'payment.refund_reserve', { guestAccountId: part.guestAccountId, amount: part.amount, sourceEntryId: part.entryId }, providerActor(now));
        await tx.persist(s, before);
        await tx.insertPmsBookingRefundRequests({ requestId: requestId, paymentId: paymentId, amount: amount, fact3: JSON.stringify(parts), reason: reason, requestedBy: requestedBy, now: now, now2: now });
        await tx.updatePmsBookingPayments({ now: now, now2: now, paymentId: paymentId });
        return { id: requestId, state: 'requested' as const, amount_minor: amount };
    }
    async function bookingRefundsForFinance(actor: WorkContext) {
        ports.require(actor, 'finance.read');
        if (actor.branchId || actor.departmentId)
            return [];
        const write = await ports.forActor(actor);
        return (await write.readPmsRecords({ companyId: actor.companyId })).results;
    }
    return { requestBookingRefund, bookingRefundsForFinance };
}
