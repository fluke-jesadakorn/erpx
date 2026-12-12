/** r41: byte-identical, read-only SQL heads shared across files owner adapters.
 * Text only: every call site still prepares and executes its own statement in
 * its supplied transaction with its own binds; no SQL text is accepted from a
 * caller and no result is cached here. Advisory locks, row locks, LOCK TABLE,
 * native writes and every r1-r40 helper are left untouched. */
/** Lane620: the former export from this module is retired; no exports remain. */
