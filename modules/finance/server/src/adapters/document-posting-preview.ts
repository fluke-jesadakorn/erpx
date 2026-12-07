import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { documentPostingPreviewFacts as inventoryFacts } from "@erpx/inventory-server/public/document-posting-preview-facts";
import { documentPostingPreviewFacts as procurementFacts } from "@erpx/procurement-server/public/document-posting-preview-facts";
import { createDocumentPostingPreview } from "@erpx/finance-server/application/document-posting-preview";
import type { PostingPreviewConfiguration, PostingPreviewLine, PostingPreviewRow } from "@erpx/finance-server/domain/document-posting-preview";
import {nativeFinanceReadFirst,FINANCE_RD_DOC_PREVIEW_INVOICE,FINANCE_RD_DOC_PREVIEW_CUSTOMER} from "./native-finance-read";
import {
  documentPostingAccounts,
  documentPostingJournalLines,
  documentPostingStockConfiguration,
} from './native-lane-1/doc-preview-client';

/**
 * The three Finance-owned preview reads (accounts, posted journal lines and
 * stock configuration) are now executed by the native lane 1 axum router.
 * This adapter keeps the original application ports and cross-owner fact
 * inputs; it contains none of the replaced SQL and has no fallback.
 */
export async function documentPostingPreview(actor: WorkContext, kind: "invoice" | "stock_count", id: string, provided?: SqlDatabase) {
  const db = provided ?? (await holdingResources(actor.holdingId)).write;
  return createDocumentPostingPreview({
    ...inventoryFacts(db), ...procurementFacts(db),
    invoice: (companyId, invoiceId) => nativeFinanceReadFirst<PostingPreviewRow>(FINANCE_RD_DOC_PREVIEW_INVOICE,[invoiceId,companyId],db),
    accounts: companyId => documentPostingAccounts(db, actor, companyId),
    journalLines: journalId => documentPostingJournalLines(db, actor, journalId),
    stockConfiguration: companyId => documentPostingStockConfiguration(db, actor, companyId),
  })(actor.companyId, kind, id);
}

export async function editedCustomerParty(actor: WorkContext, id: string, provided?: SqlDatabase) {
  const db = provided ?? (await holdingResources(actor.holdingId)).write;
  return nativeFinanceReadFirst<PostingPreviewRow>(FINANCE_RD_DOC_PREVIEW_CUSTOMER,[id,actor.companyId],db);
}
