/** Byte-identical Finance read-tail SQL families shared across the initial-stock
 * journal sources and People package-obligation facts. Text only: each call site
 * keeps its own binds and prepares the rendered text. Lock-taking (FOR UPDATE /
 * FOR SHARE) variants stay inline; r15-r22 helpers are untouched. */

export const bookRootUnionSql = (alias: string) => `SELECT ${alias}.id,${alias}.company_id UNION SELECT book.primary_journal_id,${alias}.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=${alias}.id AND book.company_id=${alias}.company_id`;

