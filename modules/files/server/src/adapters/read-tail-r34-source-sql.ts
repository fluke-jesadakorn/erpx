/** r34: byte-identical, parameterized read-head shared by the two
 * attachment-reference read witnesses (the generic service upload/destroy
 * preflight and the messaging upload rollback preflight). The head is a pure
 * EXISTS projection; every call site still prepares and executes its own
 * statement in its supplied transaction with its own binds, and no result is
 * cached here. Advisory locks, row locks, native writes and every r1-r33
 * helper are left untouched. */
/** Lane620: the former export from this module is retired; no exports remain. */
