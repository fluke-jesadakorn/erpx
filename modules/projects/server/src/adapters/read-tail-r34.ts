import {selectProjectionFrom} from './read-tail-r40';

/** Byte-identical SQL heads for the Projects SELECT-only read tail (r34).
 * Family A covers point reads on staff_tasks keyed by task id and Company;
 * Family B covers by-reference reads on staff_projects whose id/company_id
 * come from another relation's columns. Only closed column lists, aliases,
 * reference expressions and whitespace gaps vary. Every caller keeps its own
 * trailing predicates, binds, result types and lock clauses; no SQL comes
 * from an external caller. */


/** staff_projects by-reference head. `refId` and `refCompany` are closed
 * column references; `whereGap`/`andGap` reproduce the original whitespace
 * byte for byte. */
export const staffProjectByRefHead = (
  columns: string,
  alias: string,
  refId: string,
  refCompany: string,
  whereGap = ' ',
  andGap = ' ',
) => `${selectProjectionFrom(columns, `staff_projects ${alias}`)}${whereGap}WHERE ${alias}.id=${refId}${andGap}AND ${alias}.company_id=${refCompany}`;
