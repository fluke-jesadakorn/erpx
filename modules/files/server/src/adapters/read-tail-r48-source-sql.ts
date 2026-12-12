/** r48: native-owned read-only SQL heads shared across files owner adapters.
 * The statement bytes live in the Rust-owned contract
 * `settlement-head-sources.json`; every call site still prepares and executes
 * its own statement in its supplied transaction with its own alias, column/WHERE
 * tail and binds. Advisory locks, row locks, LOCK TABLE, native writes and
 * every r1-r47 helper are left untouched. */
/** Lane620: the former TypeScript export from this module is retired; the
 * statement bytes remain in settlement-head-sources.json. */
