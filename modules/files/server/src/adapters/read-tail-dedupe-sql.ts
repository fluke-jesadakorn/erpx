/** Byte-identical read-tail SQL shared by owner adapters. Text only: every call
 * site still prepares and executes its own statement in its supplied transaction
 * with its own binds; no SQL text is accepted from a caller and no result is
 * cached here. */
/** Lane620: all former exports from this module are retired; no exports remain. */
