import { expect, it } from "vitest";
import { createChannelApplication, type ChannelRepository } from "@erpx/ecommerce-server/application/channel";
import { createEcommerceApplication, type EcommerceRepository } from "@erpx/ecommerce-server/application/commerce";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { createCustomerTimeline, type CustomerTimelineRepository } from "@erpx/customer-360-server/application/timeline";
type LotViolation = { status: number; code: string; message: string };
type MaterialLotAllocation = { productId: string; lotId: string; quantity: string; balanceVersion: number };
type OutputLotAllocation = { quantity: string; lotCode?: string; serialNumber?: string; expiryDate?: string };
function materialAllocationViolation(trackingMode: string, requiredMilli: number, allocations: MaterialLotAllocation[], quantityMilli: (quantity: string) => number): LotViolation | null {
  if (trackingMode === "none") return allocations.length ? { status: 422, code: "LOT_ALLOCATION_UNEXPECTED", message: "This manufacturing material does not use lot tracking." } : null;
  if (!allocations.length || allocations.reduce((sum, allocation) => sum + quantityMilli(allocation.quantity), 0) !== requiredMilli)
    return { status: 422, code: "MANUFACTURING_LOT_ALLOCATION_REQUIRED", message: "Allocate the entire issued material quantity to its available lots or serial numbers." };
  if (new Set(allocations.map(allocation => allocation.lotId)).size !== allocations.length)
    return { status: 422, code: "LOT_ALLOCATION_DUPLICATE", message: "Use each material lot or serial once in this run." };
  return null;
}
function materialLotViolation(lot: Record<string, unknown> | null, facts: { balanceVersion: number; quantity: number; trackingMode: string; entryDate: string }): LotViolation | null {
  if (!lot || lot.status !== "active" || lot.held || Number(lot.balance_version) !== facts.balanceVersion || Number(lot.quantity_milli) < facts.quantity || (lot.expiry_date && String(lot.expiry_date) < facts.entryDate))
    return { status: 409, code: "MANUFACTURING_LOT_UNAVAILABLE", message: "A selected material lot is changed, expired, quarantined or unavailable." };
  if (facts.trackingMode === "serial" && facts.quantity !== 1000)
    return { status: 422, code: "SERIAL_QUANTITY_INVALID", message: "Issue each material serial as exactly one unit." };
  return null;
}
function outputAllocationViolation(trackingMode: string, outputMilli: number, allocations: OutputLotAllocation[], quantityMilli: (quantity: string) => number): LotViolation | null {
  if (trackingMode === "none") return allocations.length ? { status: 422, code: "LOT_ALLOCATION_UNEXPECTED", message: "This finished product does not use lot or serial tracking." } : null;
  if (!allocations.length || allocations.reduce((sum, allocation) => sum + quantityMilli(allocation.quantity), 0) !== outputMilli)
    return { status: 422, code: "MANUFACTURING_OUTPUT_LOTS_REQUIRED", message: "Allocate the accepted output quantity to new production lots or serial numbers." };
  const identities = allocations.map(allocation => trackingMode === "serial" ? allocation.serialNumber : allocation.lotCode);
  if (identities.some(identity => !identity) || new Set(identities).size !== identities.length)
    return { status: 422, code: "MANUFACTURING_OUTPUT_IDENTITY", message: "Use a unique lot code or serial number for each output allocation." };
  return null;
}

const error = (_status: number, code: string) => new Error(code);
const ecommerceActor = { userId: "author", companyId: "company", branchId: null, departmentId: null } as WorkContext;
function ecommerceRepository(overrides: Partial<EcommerceRepository>): EcommerceRepository {
  return new Proxy(overrides as EcommerceRepository, { get(target, property) {
    if (property === "then") return undefined;
    if (property === "transaction") return target.transaction;
    if (property in target) return Reflect.get(target, property);
    return () => { throw new Error(`unexpected repository operation: ${String(property)}`); };
  } });
}
function ecommerce(repository: EcommerceRepository, overrides: Partial<Parameters<typeof createEcommerceApplication>[0]> = {}) {
  return createEcommerceApplication({ actor: ecommerceActor, authorize: () => {}, authorizeReview: () => {}, repository: async () => repository, clock: { now: () => 100 }, error, ...overrides });
}
it("E-commerce replays a listing before currency, money or clock work, and checks revocation first", async () => {
  const receipt = { id: "listing", version: 1, status: "draft" }, repository = ecommerceRepository({ replay: async () => receipt });
  const input = { channelId: "channel", productId: "product", title: "Online item", currency: "thb", price: "10.00" };
  expect(await ecommerce(repository, { clock: { now: () => { throw new Error("clock accessed during replay"); } } }).createListing(input, "key")).toEqual(receipt);
  await expect(ecommerce(repository, { authorize: () => { throw new Error("revoked"); } }).createListing({}, "key")).rejects.toThrow("revoked");
});
it("E-commerce rejects stale listing terms before money preparation or a cart write", async () => {
  const repository = ecommerceRepository({ replay: async () => null, cart: async () => ({ id: "cart", status: "open", version: 2, channel_id: "channel", currency: "THB" }), listing: async () => ({ id: "listing", status: "published", channel_status: "active", version: 3, channel_id: "channel", currency: "THB" }) });
  await expect(ecommerce(repository).addCartLine({ cartId: "cart", expectedVersion: 2, listingId: "listing", listingVersion: 2, quantity: "1" }, "key")).rejects.toThrow("ECOMMERCE_SOURCE_CHANGED");
});
it("E-commerce rejects functional-currency mismatch before Finance recognition", async () => {
  const repository = ecommerceRepository({ replay: async () => null, functionalCurrency: async () => ({ currency: "THB", base_currency: "USD" }) });
  await expect(ecommerce(repository).createListing({ channelId: "channel", productId: "product", title: "Online item", currency: "THB", price: "10.00" }, "key")).rejects.toThrow("ECOMMERCE_CURRENCY_MAPPING_REQUIRED");
});
it("E-commerce checkout passes every Sales operation through the transaction repository", async () => {
  const calls: string[] = [], cart = { id: "cart", status: "open", version: 2, branch_id: "branch", department_id: null, party_id: "customer", warehouse_id: "warehouse" };
  const transaction = ecommerceRepository({ cart: async (_id, lock) => { expect(lock).toBe(true); calls.push("lock"); return cart; }, replay: async () => null, cartLines: async () => [{ product_id: "product", quantity_milli: 1500, price_minor: 1250 }],
    saveSalesOrder: async (actor, input, key) => { expect(actor.branchId).toBe("branch"); expect(input.lines).toEqual([{ productId: "product", quantity: "1.500", price: "12.50", taxBps: 0 }]); expect(key).toBe("ecommerce-order-cart"); calls.push("sales-draft"); return { id: "order" }; },
    transitionSalesOrder: async (_actor, id, input, key) => { expect([id, input, key]).toEqual(["order", { action: "submit", expectedVersion: 1 }, "ecommerce-submit-cart"]); calls.push("sales-submit"); },
    checkout: async (command, source, id) => { expect([command.id, source.id, id]).toEqual(["ecommerce-checkout-cart", "cart", "order"]); calls.push("checkout-receipt"); return { id: command.id, status: "submitted", version: 1 }; } });
  const pooled = ecommerceRepository({ transaction: async action => { calls.push("begin"); const result = await action(transaction); calls.push("commit"); return result; } });
  expect(await ecommerce(pooled).checkoutCart({ cartId: "cart", expectedVersion: 2, orderDate: "2026-10-05", dueDate: "2026-10-07" }, "key")).toMatchObject({ status: "submitted" });
  expect(calls).toEqual(["begin", "lock", "sales-draft", "sales-submit", "checkout-receipt", "commit"]);
});
it("E-commerce submission failure leaves checkout persistence to the transaction rollback", async () => {
  const calls: string[] = [], transaction = ecommerceRepository({ cart: async () => ({ id: "cart", status: "open", version: 1 }), replay: async () => null, cartLines: async () => [{ product_id: "product", quantity_milli: 1000, price_minor: 100 }], saveSalesOrder: async () => ({ id: "order" }), transitionSalesOrder: async () => { throw new Error("Sales permission revoked"); } });
  const pooled = ecommerceRepository({ transaction: async action => { try { return await action(transaction); } catch (failure) { calls.push("rollback"); throw failure; } } });
  await expect(ecommerce(pooled).checkoutCart({ cartId: "cart", expectedVersion: 1, orderDate: "2026-10-05", dueDate: "2026-10-07" }, "key")).rejects.toThrow("Sales permission revoked");
  expect(calls).toEqual(["rollback"]);
});
it("E-commerce channel review enforces independence and Company scope before committing", async () => {
  const repository = ecommerceRepository({ replay: async () => null, reviewRecord: async () => ({ status: "draft", version: 1, created_by: "author" }) }), input = { action: "activate", expectedVersion: 1, reason: "Independent review" };
  await expect(ecommerce(repository).changeEcommerce("channel", "channel", input, "key")).rejects.toThrow("CONFLICT");
  await expect(ecommerce(repository, { actor: { ...ecommerceActor, userId: "reviewer", branchId: "branch" } }).changeEcommerce("channel", "channel", input, "key")).rejects.toThrow("COMPANY_ECOMMERCE_REQUIRED");
});
function timeline(repository: CustomerTimelineRepository, overrides: Partial<Parameters<typeof createCustomerTimeline>[0]> = {}) {
  return createCustomerTimeline({ requireRead: () => {}, parseQuery: () => ({ limit: 1 }), decodeCursor: () => { throw new Error("bad cursor"); }, encodeCursor: cursor => JSON.stringify(cursor), repository: async () => repository, coverage: () => ["Sales quotations/orders"], error, ...overrides });
}
it("an invalid cursor or an invisible customer cannot read source events", async () => {
  let reads = 0;
  const repository: CustomerTimelineRepository = { visibleCustomer: async () => null, events: async () => { reads++; return []; } };
  await expect(timeline(repository, { parseQuery: () => ({ cursor: "invalid", limit: 1 }) })("customer")).rejects.toThrow("TIMELINE_CURSOR_INVALID");
  await expect(timeline(repository)("foreign-customer")).rejects.toThrow("CUSTOMER_TIMELINE_NOT_FOUND"); expect(reads).toBe(0);
});
it("the Customer 360 projection strips source internals and advances from the last displayed event", async () => {
  const row = { id: "order:1", source_id: "1", source_type: "order", title: "Sales order", status: "confirmed", version: 2, at: 100, href: "/commerce/orders/1", customer_id: "customer", customer_name: "Customer", internal_note: "private source note" };
  const result = await timeline({ visibleCustomer: async () => ({ id: "customer", name: "Customer", code: "CUS" }), events: async (_id, _cursor, limit) => { expect(limit).toBe(2); return [row, { ...row, id: "order:0", at: 99 }]; } })("customer");
  expect(result.hasMore).toBe(true); expect(result.nextCursor).toBe('{"at":100,"id":"order:1"}');
  expect(result.items[0]).not.toHaveProperty("internal_note"); expect(result.items[0]).not.toHaveProperty("customer_name"); expect(result.items[0]).not.toHaveProperty("customer_id");
});
it("E-commerce channel replay retains the command identity without another clock or write", async () => {
  let receipt: Record<string, unknown> | null = null, writes = 0, ticks = 0;
  const repository: ChannelRepository = { replay: async () => receipt, create: async (command, at) => { expect(command).toMatchObject({ operation: "ecommerce.channel.create", id: "ecommerce-channel-key", input: { name: "Shop" } }); expect(at).toBe(50); writes++; return receipt = { id: command.id, version: 1, status: "draft" }; } };
  const create = createChannelApplication({ authorize: () => {}, repository: async () => repository, clock: { now: () => { ticks++; return 50; } } });
  const input = { name: " Shop ", channelType: "web", configuration: {} }, first = await create(input, "key");
  expect(await create(input, "key")).toEqual(first); expect([writes, ticks]).toEqual([1, 1]);
});
it("manufacturing allocations reject duplicates, quarantined/stale lots, and partial serials", () => {
  const milli = (value: string) => Number(value) * 1000, allocation = { productId: "material", lotId: "lot", quantity: "1", balanceVersion: 1 };
  expect(materialAllocationViolation("lot", 2000, [allocation, allocation], milli)?.code).toBe("LOT_ALLOCATION_DUPLICATE");
  const lot = { status: "active", held: false, balance_version: 1, quantity_milli: 2000, expiry_date: "2026-10-01" }, facts = { balanceVersion: 1, quantity: 500, trackingMode: "serial", entryDate: "2026-09-30" };
  expect(materialLotViolation({ ...lot, held: true }, facts)?.code).toBe("MANUFACTURING_LOT_UNAVAILABLE");
  expect(materialLotViolation(lot, { ...facts, balanceVersion: 2 })?.code).toBe("MANUFACTURING_LOT_UNAVAILABLE");
  expect(materialLotViolation(lot, { ...facts, entryDate: "2026-10-02" })?.code).toBe("MANUFACTURING_LOT_UNAVAILABLE");
  expect(materialLotViolation(lot, facts)?.code).toBe("SERIAL_QUANTITY_INVALID");
  expect(outputAllocationViolation("serial", 1000, [{ quantity: "1" }], milli)?.code).toBe("MANUFACTURING_OUTPUT_IDENTITY");
  expect(materialAllocationViolation("none", 1000, [], () => { throw new Error("must not parse"); })).toBeNull();
});
