import "server-only";
import {finalRootOwnerProjectionSources as identityAccessSources} from "@erpx/identity-access-server/public/final-root-owner-projection-sources";
/** Closed, byte-identical read/lock SQL fragments shared by legal owner adapters.
 * Every call site prepares and executes its own statement; no result is cached. */
export const legalManagerAvailableSql = `SELECT 1 FROM (${identityAccessSources.assignments}) assignments WHERE company_id=? AND role='legal_manager' AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND legal_person_eligible(company_id,user_id,?,?,'legal.review')`;
