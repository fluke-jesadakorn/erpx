/** G4 / retire.crm.read-tail-r40 byte-identical read-tail heads.
 *
 * Three owner-local read families share one renderer each: the scoped
 * descending option lists, the distinct owner directory reads and the lead
 * row sources. Callers pass their own body (and fixed ORDER BY / lead source
 * tail) so rendered SQL, multiline whitespace and bind order stay byte-identical
 * to the retired inline literals. Locks, command-receipt reads, native command
 * kinds and the r8-r39 families are untouched.
 */

import { crmSelectBodySql } from './read-tail-r46-sql';

/** Lead row source head. Both callers pass the full FROM/WHERE body, including
 * any interpolation boundaries and NOT EXISTS / EXISTS tails; the shared lead
 * projection lives only here. */
export const crmLeadRowSourceSql = (body: string) => crmSelectBodySql(`lead.* ${body}`);
