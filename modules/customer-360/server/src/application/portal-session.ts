import type { HoldingId } from "../../../../../platform/runtime/server/src/public/runtime";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";

export type CustomerPortalSessionActor = { userId: string; email: string; holdingId?: HoldingId; holdingSlug?: string; holdingName?: string };
export type CustomerPortalBindingScope = { id: string; company_id: string; branch_id: string | null; department_id: string | null; version: number };
export type CustomerSharedFile = { linkId: string; label: string; previewAvailable: true };
export function customerPortalWorkContext(session: Required<CustomerPortalSessionActor>, binding: CustomerPortalBindingScope): WorkContext {
  return { userId: session.userId, name: session.email, email: session.email.toLowerCase(), assignmentId: `customer-portal:${binding.id}`, role: "external_customer", companyId: binding.company_id, branchId: null, departmentId: null, holdingId: session.holdingId, holdingSlug: session.holdingSlug, holdingName: session.holdingName, scope: { kind: "holding", holdingId: session.holdingId, holdingSlug: session.holdingSlug, holdingName: session.holdingName, companyId: binding.company_id }, assignmentScope: "holding", inherited: false, modules: [], assignments: [], workspaces: [] };
}

export function createCustomerPortalSessionApplication(ports: { error(status: number, code: string, message: string): Error }) {
  return {
    verify(user: { id: string; email: string; emailVerified: boolean }) {
      if (!user.emailVerified) throw ports.error(403, "CUSTOMER_EMAIL_UNVERIFIED", "Verify your account email before opening customer documents.");
      return { userId: user.id, email: user.email.toLowerCase() };
    },
    actor(user: { userId: string; email: string }, holding: { id: HoldingId; slug: string; displayName: string }): Required<CustomerPortalSessionActor> {
      return { ...user, holdingId: holding.id, holdingSlug: holding.slug, holdingName: holding.displayName };
    },
  };
}
