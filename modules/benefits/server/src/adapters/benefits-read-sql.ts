/** The released payroll-input read (formerly `benefitPayrollInputsSql`) is now
 * owned by the native lane-32 Rust reader; see
 * `adapters/native_lane_32/postgres.rs::SOURCE_SQL`. No TS SQL remains for it. */
/** Byte-identical owner-local select-one source head shared by the Benefits
 *  assignment select and the native-source/attachment probes
 *  (record purchases); rendered SQL and bind order are unchanged. */
export const selectOneFrom = (source: string, tail: string) => `SELECT 1 FROM ${source}${tail}`;
/** Parameterized owner-local source existence probe shared by the Benefits
 *  attachment file-source and native-source read scopes; generated SQL is unchanged. */
export const benefitSourceProbe = (source: string, alias: string) =>
  selectOneFrom(`(${source})`, ` ${alias}`);
