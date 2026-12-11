/** Owner-local fixed authorization probes. Lane 142 retired every probe
 * except revokedSessionProbeSql below (zero production call sites; the
 * native control read-plan registry in control_read_plan.rs owns those
 * statements now, and the read-tail r13-r23 dedupe tests hold the byte
 * oracles). The surviving probe stays byte-identical for its live
 * record-source-authority caller. */
/** Parameterized revoked-session probe shared by the two qmark authorization
 * reads (legal AI actor facts and record source authority) and the pg IAM
 * transaction caller. The qmark callers wrap this probe in NOT EXISTS; the pg
 * caller runs it as a standalone positional-parameter statement. Only the
 * three fixed placeholder tokens from those owner callers are accepted; the
 * probed table, projection and predicates are fixed here. No lock, write or
 * control-plane read is changed. */
export const revokedSessionProbeSql = (sessionParam: string, companyParam: string, userParam: string) =>
  `SELECT 1 FROM iam_revoked_sessions WHERE session_id=${sessionParam} AND company_id=${companyParam} AND user_id=${userParam}`;
