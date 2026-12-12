/** r44: native-owned read-only witness heads shared across files owner
 * adapters. The statement bytes live in the Rust-owned contract
 * `witness-head-sources.json`; every call site still prepares and executes its
 * own statement in its supplied database/transaction with its own prefix,
 * alias, state tail and binds. Advisory locks, row locks, LOCK TABLE and native
 * writes stay at their call sites; no LOCK TABLE statement is introduced here. */
/** Lane620: the former TypeScript exports from this module are retired; the
 * statement bytes remain in witness-head-sources.json. */
