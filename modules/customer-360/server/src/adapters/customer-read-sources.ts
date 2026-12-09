import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { hasPermission } from '@erpx/identity-access-ui/lib/permissions';
import { hasModuleAccess } from '@erpx/platform-catalogue/module-access';
import { visibility as legalVisibility } from "@erpx/legal-server/public/legal/access";
import { supportTicketReadPredicate } from '@erpx/support-server/public/support-ticket-read';
import { supportWorkspacePurchaseAccess } from '@erpx/support-server/public/support';
import { finalRootOwnerProjectionSources as commerceProjectionSources } from "@erpx/commerce-server/public/final-root-owner-projection-sources";
import { finalRootOwnerProjectionSources as crmProjectionSources } from "@erpx/crm-server/public/final-root-owner-projection-sources";
import { finalRootOwnerProjectionSources as financeProjectionSources } from "@erpx/finance-server/public/final-root-owner-projection-sources";
import { finalRootOwnerProjectionSources as legalProjectionSources } from "@erpx/legal-server/public/final-root-owner-projection-sources";

/** Parameterized byte-identical projection head shared by the scoped CTE family, the timeline
 * customer set, the directory/visible-customer reads and the scoped EXISTS rows. Only the
 * columns/source/predicate vary, so emitted SQL stays unchanged; r5-r12 helpers, source locks
 * and cross-owner pins remain authoritative. */
export const scopedProjection = (columns: string, from: string, where: string) =>
  `SELECT ${columns} FROM ${from} WHERE ${where}`;
/** Scoped EXISTS row template. The visibility branches differ only by projected column,
 * relation and alias; r13 composes them through the single scopedProjection head, and
 * r14 composes the legal IN branch through that same head (no second projection literal). */
const scopedRow = (column: string, relation: string, alias: string, key: string) =>
  scopedProjection(column, `${relation} ${alias}`, `${alias}.${key}=p.id`);
const existsScoped = (relation: string, alias: string, key: string) =>
  `EXISTS(${scopedRow('1', relation, alias, key)})`;

/** Fixed customer-visibility predicate shared by the directory and timeline
 * visible-customer reads. Each caller keeps its own binding and scope; only the
 * module/permission gates are passed in. */
export function customerVisiblePredicate(
  serviceVisible: boolean,
  financeVisible: boolean,
  legalVisible: boolean,
) {
  const legal = `EXISTS(${scopedProjection('1', 'scoped_legal lg', `lg.order_id IN (${scopedRow('id', 'scoped_orders', 'so', 'party_id')})`)})`;
  return `(${existsScoped('scoped_orders', 'o', 'party_id')} OR ${existsScoped('scoped_leads', 'l', 'customer_id')} OR ${serviceVisible ? existsScoped('scoped_service', 'g', 'customer_id') : 'FALSE'} OR ${financeVisible ? existsScoped('scoped_invoices', 'i', 'party_id') : 'FALSE'} OR ${legalVisible ? legal : 'FALSE'})`;
}

/** One-value Company scope sources are now closed native read plans served by the
 * mounted Customer 360 read-plan route; the portal release and package-obligation
 * facts callers plan them instead of emitting a TypeScript SQL literal. */

/** Shared timeline scope/axis inputs for the timeline events federation, the
 * directory/visible-customer reads and the dynamic metric planner bridge.
 * Extracted verbatim from timeline.ts visible() + inline axis computations;
 * the scoped-CTE head and bind order are byte-identical for every consumer. */
export interface TimelineScope {
  sql: string;
  args: unknown[];
  legalRequester: boolean;
  serviceVisible: boolean;
  financeVisible: boolean;
  legalVisible: boolean;
  supportPolicy: ReturnType<typeof supportTicketReadPredicate>;
}

export function timelineScope(a: WorkContext): TimelineScope {
  const legal = legalVisibility(a);
  return {
    sql: `WITH scoped_orders AS (${scopedProjection('id,company_id,party_id,kind,number,state,version,created_at,updated_at', `(${commerceProjectionSources.commerce_orders}) commerce_orders`, `company_id=? AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND kind IN ('sales','quote')`)}),scoped_leads AS (${scopedProjection('l.id,l.title,l.status,l.version,l.created_at,l.updated_at,v.customer_id,v.stage', `(${crmProjectionSources.crm_leads}) l JOIN (${crmProjectionSources.crm_opportunities}) v ON v.lead_id=l.id`, `l.company_id=? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.department_id=?)`)}),scoped_service AS (${scopedProjection('g.id,g.customer_id,g.branch_id,g.department_id', 'field_service_agreements g', `g.company_id=? AND (?::text IS NULL OR g.branch_id=?) AND (?::text IS NULL OR g.department_id=?)`)}),scoped_invoices AS (${scopedProjection('i.id,i.party_id', `(${financeProjectionSources.finance_invoices}) i`, 'i.company_id=?')}),scoped_legal AS (${scopedProjection('i.id,i.title,i.state,i.version,i.updated_at,n.target_id order_id', `(${legalProjectionSources.legal_items}) i JOIN (${legalProjectionSources.legal_native_references}) n ON n.item_id=i.id`, `${legal.sql} AND n.target_module='commerce_order'`)})`,
    args: [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.companyId, ...legal.values],
    legalRequester: a.role === 'legal_requester',
    serviceVisible: hasModuleAccess(a.modules, 'field_service'),
    financeVisible: hasPermission(a, 'finance.read'),
    legalVisible: hasPermission(a, 'legal.read'),
    supportPolicy: supportTicketReadPredicate(a),
  };
}

/** Support axis: support.read permission AND purchased support.tickets
 * history (DB axis computed by the caller via timelinePurchasedSupport). */
export function timelineSupportVisible(a: WorkContext, purchasedSupport: boolean): boolean {
  return hasPermission(a, 'support.read') && purchasedSupport;
}

/** DB support axis through the existing native purchase-facts plan. */
export async function timelinePurchasedSupport(a: WorkContext, db?: SqlDatabase): Promise<boolean> {
  return (await supportWorkspacePurchaseAccess(a, db)).history;
}
