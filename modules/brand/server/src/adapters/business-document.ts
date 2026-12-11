import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { resolveDocumentBrand } from "@erpx/brand-server/public/branding";
import { nativeBrandRecordBranch } from "./native-brand-presentation";

export async function businessDocumentBrand(actor: WorkContext, input: { kind?: "order" | "invoice" | "payment" | "journal" | "expense"; recordId?: string; branchId?: string | null; requestedMode?: string | null }) {
  const branchId = input.kind && input.recordId ? await nativeBrandRecordBranch(actor, input.kind, input.recordId) : input.branchId ?? null;
  return resolveDocumentBrand(actor, { branchId, requestedMode: input.requestedMode });
}
