import 'server-only';
/** Canonical byte-identical SELECT-only owner reads shared across People Payroll
 * adapters (G4 read-tail r15). Each constant owns one literal; a consumer imports
 * the constant and keeps no local copy. The remaining literal is a pure read: no
 * INSERT, UPDATE, DELETE, LOCK TABLE, FOR UPDATE/SHARE or advisory lock. The
 * former receipt-replay, active-payee and final-pay validity reads are now
 * owner-native kinds run through `pp-read-tail-r53-native`. The people-snapshot
 * literal stays a shared SQL fragment because Benefits/Finance adapters embed
 * its text inside their own composite queries; it cannot move to the native
 * point-read transport without editing those out-of-scope consumers. */
export const PP_RD15_PEOPLE_SNAPSHOT_SQL = "SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people";
