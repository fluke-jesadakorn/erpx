import "server-only";
/** Owner-local EXISTS prefix retained for the r43 attachment source-witness
 * head. Emits the byte-identical EXISTS prefix; the row source and predicate
 * stay in the caller. Text only: nothing is cached or executed here. */
export const existsGuardPrefix = (source: string) => `EXISTS(SELECT 1 FROM ${source} WHERE `;
