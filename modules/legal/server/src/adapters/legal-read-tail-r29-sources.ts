import "server-only";
import contract from './legal-read-tail-r29-sources.json' with { type: 'json' };

/** Byte-identical purchased-capability clock CTE and EXISTS wrapper (rounds
 * 21/29). The SQL text lives in the JSON owner contract, also bound into
 * Rust by `legal_read_tail_r29.rs`; this shim only substitutes the fixed
 * clock name, the caller's composed predicate and the original separator,
 * in that order, and every call site still prepares its own statement. */
export const legalPurchaseClockCteSql = contract.purchaseClockCte;
export const legalPurchaseClockExistsSql = (clock: string, predicate: string, separator = ' ') =>
  contract.purchaseClockExists
    .split('{purchaseClockCte}').join(legalPurchaseClockCteSql)
    .split('{clock}').join(clock)
    .split('{separator}').join(separator)
    .split('{predicate}').join(predicate);
