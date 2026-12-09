import "server-only";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { Row } from "@erpx/files-server/public/contracts/attachments-finance";
import { nativeFinanceReadFirst, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BILLING_CORRECTION, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BUSINESS_BILL, FINANCE_RD_ATTACHMENT_FACT_FINANCE_PLAN_EDITION, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BOOK_RULE, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BOOK_ADJUSTMENT, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_MATCH_GROUP, FINANCE_RD_ATTACHMENT_FACT_FINANCE_COLLECTION_CASE, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BUSINESS_CONTRACT, FINANCE_RD_ATTACHMENT_FACT_FINANCE_RECOGNITION_RUN, FINANCE_RD_ATTACHMENT_FACT_FINANCE_INSTRUMENT, FINANCE_RD_ATTACHMENT_FACT_FINANCE_INSTRUMENT_RUN, FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET_POLICY, FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET_POLICY_RUN, FINANCE_RD_ATTACHMENT_FACT_FINANCE_GROUP_REPORT, FINANCE_RD_ATTACHMENT_FACT_FINANCE_OWNERSHIP_INTEREST, FINANCE_RD_ATTACHMENT_FACT_FINANCE_ACQUISITION, FINANCE_RD_ATTACHMENT_FACT_FINANCE_INTERCOMPANY_PAIR, FINANCE_RD_ATTACHMENT_FACT_FINANCE_JOURNAL, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_STATEMENT, FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_TRANSACTION, FINANCE_RD_ATTACHMENT_FACT_FINANCE_PERIOD, FINANCE_RD_ATTACHMENT_FACT_FINANCE_ACCRUAL_SCHEDULE, FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET, FINANCE_RD_ATTACHMENT_FACT_FINANCE_TAX_IDENTITY, FINANCE_RD_ATTACHMENT_FACT_FINANCE_LEASE, FINANCE_RD_ATTACHMENT_FACT_FINANCE_LOAN, FINANCE_RD_ATTACHMENT_FACT_FINANCE_REVENUE_CONTRACT, FINANCE_RD_ATTACHMENT_FACT_FINANCE_PAYMENT, FINANCE_RD_ATTACHMENT_FACT_FINANCE_REFUND_OBLIGATION, FINANCE_RD_ATTACHMENT_FACT_FINANCE_SUPPLIER_BATCH } from "./native-finance-read";

/**
 * Owner read facts only. The version guard and version step are owned by the
 * single mounted whole-command binding route; no descriptor is authored here.
 * Each reachable (targetType, purposeKey) pair dispatches to its native kind,
 * which carries the exact retired statement; binds stay [targetId, companyId].
 */
const financeFacts: Record<string, { version: string; kinds: Record<string, string> }> = {
  finance_billing_correction: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BILLING_CORRECTION } },
  finance_business_bill: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BUSINESS_BILL } },
  finance_plan_edition: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_PLAN_EDITION } },
  finance_book_rule: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BOOK_RULE } },
  finance_book_adjustment: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BOOK_ADJUSTMENT } },
  finance_bank_match_group: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_MATCH_GROUP } },
  finance_collection_case: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_COLLECTION_CASE } },
  finance_business_contract: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BUSINESS_CONTRACT } },
  finance_recognition_run: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_RECOGNITION_RUN } },
  finance_instrument: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_INSTRUMENT } },
  finance_instrument_run: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_INSTRUMENT_RUN } },
  finance_asset_policy: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET_POLICY } },
  finance_asset_policy_run: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET_POLICY_RUN } },
  finance_group_report: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_GROUP_REPORT } },
  finance_ownership_interest: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_OWNERSHIP_INTEREST } },
  finance_acquisition: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_ACQUISITION } },
  finance_intercompany_pair: { version: "version", kinds: { finance_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_INTERCOMPANY_PAIR } },
  finance_journal: { version: "version", kinds: { journal_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_JOURNAL } },
  finance_bank_statement: { version: "version", kinds: { bank_statement: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_STATEMENT } },
  finance_bank_transaction: { version: "version", kinds: { reconciliation_workpaper: FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_TRANSACTION } },
  finance_period: { version: "close_version", kinds: { close_workpaper: FINANCE_RD_ATTACHMENT_FACT_FINANCE_PERIOD } },
  finance_accrual_schedule: { version: "version", kinds: { accrual_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_ACCRUAL_SCHEDULE } },
  finance_asset: { version: "version", kinds: { asset_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET } },
  finance_tax_identity: { version: "version", kinds: { signer_signature: FINANCE_RD_ATTACHMENT_FACT_FINANCE_TAX_IDENTITY } },
  finance_lease: { version: "version", kinds: { lease_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_LEASE } },
  finance_loan: { version: "version", kinds: { loan_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_LOAN } },
  finance_revenue_contract: { version: "version", kinds: { revenue_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_REVENUE_CONTRACT } },
  finance_payment: { version: "version", kinds: { payment_proof: FINANCE_RD_ATTACHMENT_FACT_FINANCE_PAYMENT } },
  finance_refund_obligation: { version: "version", kinds: { refund_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_REFUND_OBLIGATION, refund_proof: FINANCE_RD_ATTACHMENT_FACT_FINANCE_REFUND_OBLIGATION } },
  finance_supplier_batch: { version: "version", kinds: { payment_batch_support: FINANCE_RD_ATTACHMENT_FACT_FINANCE_SUPPLIER_BATCH, payment_proof: FINANCE_RD_ATTACHMENT_FACT_FINANCE_SUPPLIER_BATCH } },
};

export function FinanceAttachmentFinanceFacts(db: SqlDatabase) {
  return {
    readOwner1: (facts: { companyId: string; targetId: string; targetType: string; purposeKey: string }) => {
      const finance = financeFacts[facts.targetType];
      // Preserve the retired adapter's unknown-target failure exactly: reading
      // `version` of the missing record throws TypeError before any plan runs.
      void finance.version;
      const kind = finance.kinds[facts.purposeKey];
      if (!kind) throw new ApiError(500, "FINANCE_ATTACHMENT_FACT_UNREGISTERED", "The Finance attachment fact kind is not registered for this target.");
      return nativeFinanceReadFirst<Row>(kind, [facts.targetId, facts.companyId], db);
    },
  };
}
