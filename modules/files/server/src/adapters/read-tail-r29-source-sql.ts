/** Byte-identical read-tail SQL fragments shared by the r29 families.
 * Text only: every call site still prepares and executes its own statement in
 * its supplied transaction with its own binds; no result is cached here.
 * Locks, advisory statements and native write boundaries are not part of
 * these families. r10-r28 helpers are left untouched. */

/** Approved-publication EXISTS prefix shared by creative, legal and rollback
 * guards; only the publication alias and tail vary per caller. */
export const PUBLICATION_EXISTS_SQL = 'EXISTS(SELECT 1 FROM attachment_publications';

