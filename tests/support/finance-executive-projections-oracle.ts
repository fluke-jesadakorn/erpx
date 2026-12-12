/**
 * TEST ORACLE — lane 308 retired the finance `inventory-executive-owner-projections`
 * barrel (Rust successors in the finance read heads). The runtime executive
 * suite still asserts the closed projection column lists; this copy is the
 * adapter object verbatim (relative import paths adjusted).
 */
import { FINANCE_ACCOUNTS_PROJECTION_SQL } from "../../modules/finance/server/src/adapters/finance-tail-dedupe-sql";
import { FINANCE_JOURNALS_PROJECTION_SQL } from "../../modules/finance/server/src/adapters/finance-journals-projection-dedupe-sql";
import { FINANCE_CHARTS_PROJECTION_SQL } from "../../modules/finance/server/src/adapters/finance-charts-projection-dedupe-sql";
import { FINANCE_JOURNAL_LINES_PROJECTION_SQL } from "../../modules/finance/server/src/adapters/finance-journal-lines-projection-dedupe-sql";

export const inventoryExecutiveOwnerProjections = Object.freeze({
  finance_accounts: FINANCE_ACCOUNTS_PROJECTION_SQL,
  finance_charts: FINANCE_CHARTS_PROJECTION_SQL,
  finance_journal_lines: FINANCE_JOURNAL_LINES_PROJECTION_SQL,
  finance_journals: FINANCE_JOURNALS_PROJECTION_SQL,
} as const);
