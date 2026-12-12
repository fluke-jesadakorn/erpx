import 'server-only';
import { packageClockSql } from '@erpx/commercial-server/public/purchased-capability-sql';
/** Canonical byte-identical SELECT-only owner fragments shared across People Payroll
 * adapters (G4 read-tail r21). Each constant/builder owns one literal copied verbatim
 * from its former inline copies; consumers import it and keep no local copy. All are
 * pure reads: no INSERT, UPDATE, DELETE, LOCK TABLE, FOR UPDATE/SHARE or advisory lock. */
export const PP_RD21_CLOCK_NOW_MS_SQL = `(SELECT ${packageClockSql} now_ms)`;
