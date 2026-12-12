import "server-only";
import {heads, renderHead} from "./read-head-sources";
/** Canonical owner-local parenthesized subquery head shared by the
 * Calendar in-list scope witness and the Finance journal-line balance sums.
 * Callers pass only owner-fixed closed bodies; each composed subquery stays
 * byte-identical to its pre-dedupe literal. No LOCK statement is accepted or
 * changed. */
export const subqueryHead = (body: string): string => renderHead(heads.subqueryHead, {body});
