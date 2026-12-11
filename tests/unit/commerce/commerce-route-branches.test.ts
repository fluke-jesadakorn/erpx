import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { holdingHosts } from '@erpx/platform-contracts/holding-hosts';
import { describe, expect, it } from 'vitest';
import { nativeApiPath } from '../../../scripts/local/native-api-proxy';

const root = resolve(import.meta.dirname ?? process.cwd(), '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const routePath = 'platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/commerce/[...path]/route.ts';
const route = read(routePath);
const gate = read('platform/composition/src/private_development_api.rs');
const orderHttp = read('modules/commerce/server/src/adapters/order_http.rs');

// Subpaths the Next catch-all still owns. A token leaves this list only when
// its branch is deleted because the native handler, the composition mount
// and the private-development gate arm all cover the exact method + path.
const stillOwned = [
  // GET reads (TS owner functions).
  'salesServiceProducts', 'salesGoodsPostingSetup', 'salesPostingSetup',
  'supplyPostingPrerequisites', 'commercePostingSetup', 'pricingWorkspace',
  'listInventoryReorderPolicies', 'commerceOverview',
  // POST setup writes (TS owner functions).
  'createSalesServiceProduct', 'initializeCommercePostingSetup',
  'createSupplyPostingChart', 'createSupplyPostingAccount',
  'createSupplyPostingPeriod', 'confirmSupplyPostingRate',
  'initializeSalesGoodsPostingSetup', 'createSalesPostingChart',
  'createSalesPostingAccount', 'createSalesPostingPeriod',
  'confirmSalesPostingRate', 'prepareSalesPostingDefaults',
  'decideSalesPostingDefaults',
  // POST order writes. The orders save branch stays whole because the
  // purchase kind still dispatches to the TS saveOrder in the same branch.
  'saveOrder', 'nativeCommerceOrderSave', 'changeOrderReservation',
  'nativeCommerceOrderFulfill', 'nativeCommerceGoodsReceipt',
  'nativeCommerceSalesDelivery',
  // POST fulfilment, invoice, settlement and return writes (TS functions).
  'invoiceFulfillment', 'settleInvoice', 'requestCommerceReturn',
  'decideCommerceReturn', 'completeCommerceReturn', 'saveMaster',
  // POST native delegates owned by other modules. The Next branch is their
  // only browser transport, so it stays until a gateway arm replaces it.
  'nativeReorderCommand', "nativePricing(actor,'create'",
  "nativePricing(actor,'update'", "nativePricing(actor,'decide'",
  'nativeQueueDeliveryNotification', 'nativeUpdateCustomerNotificationSettings',
  'nativeSalesNotificationReconcile', 'nativeRetryCustomerNotification',
];

describe('commerce catch-all route branch ownership', () => {
  it('keeps the catch-all file (no wholesale deletion)', () => {
    expect(existsSync(resolve(root, routePath))).toBe(true);
  });

  it('retires only the order transition branch, proven native-mounted and gated', () => {
    expect(route).not.toContain('p[2]==="transition"');
    expect(route).not.toContain('nativeCommerceOrderTransition');
    expect(route).not.toContain('nativeSalesConfirmedCancellation');
    expect(route).not.toContain('transitionSchema');
    expect(orderHttp).toContain('"/api/v1/holdings/{holding_slug}/commerce/orders/{order_id}/transition"');
    expect(orderHttp).toContain('post(transition_handler)');
    expect(gate).toMatch(/"commerce",\s+"orders",\s+order_id,\s+"transition",/);
  });

  it('pins every remaining branch the Next route still owns', () => {
    for (const token of stillOwned) expect(route, token).toContain(token);
    // GET order detail stays a 404 guard so no TS owner executes the read;
    // the Axum detail handler owns the path (see native-commerce-orders-transport).
    expect(route).toContain("if(path[0]==='orders'&&path[1])throw new ApiError(404,'NOT_FOUND','Workflow action not found.');");
  });

  it('keeps fulfilment in TS because the gate has no fulfill arm', () => {
    expect(route).toContain('p[2]==="fulfill"');
    expect(gate).not.toContain('"fulfill"');
  });

  it('leaves pending-quotations to the native handler and gateway cutover', () => {
    expect(route).not.toContain('pending-quotations');
    expect(orderHttp).toContain('"/api/v1/holdings/{holding_slug}/commerce/pending-quotations"');
    const cutover = read('scripts/local/native-cutover-routes.ts');
    expect(cutover).toContain('segment === "pending-quotations"');
    expect(cutover).toContain('"quotation-summary"');
  });

  it('planned gateway entries match every registered Holding without a rewrite', () => {
    const planned = (method: string, template: (slug: string) => string) =>
      holdingHosts.map(({ hostname, holdingSlug }) =>
        `${hostname}|${method}|${template(holdingSlug)}`).join(',');
    const gateway = {
      NODE_ENV: 'test' as const,
      ERPX_DEV_NATIVE_PATHS: [
        planned('POST', s => `/api/v1/holdings/${s}/commerce/orders/{orderId}/transition`),
        planned('POST', s => `/api/v1/holdings/${s}/commerce/orders`),
        planned('GET', s => `/api/v1/holdings/${s}/commerce/orders/{orderId}`),
      ].join(','),
      ERPX_DEV_NATIVE_REWRITES: '',
    };
    for (const { hostname, holdingSlug } of holdingHosts) {
      const base = `/api/v1/holdings/${holdingSlug}/commerce/orders/order-1`;
      expect(nativeApiPath(gateway, `${base}/transition`, hostname, 'POST'), hostname).toBe(true);
      expect(nativeApiPath(gateway, `${base}/transition`, hostname, 'GET'), hostname).toBe(false);
      expect(nativeApiPath(gateway, `/api/v1/holdings/${holdingSlug}/commerce/orders`, hostname, 'POST'), hostname).toBe(true);
      expect(nativeApiPath(gateway, base, hostname, 'GET'), hostname).toBe(true);
      expect(nativeApiPath(gateway, `${base}/transition`, 'unregistered.example.test', 'POST'), hostname).toBe(false);
    }
  });
});
