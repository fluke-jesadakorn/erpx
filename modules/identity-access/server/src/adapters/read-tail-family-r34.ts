/** Shared query heads for the r34 identity_access read-tail families. Each
 * helper owns one statement token and pins the fixed projection/table/predicates;
 * a closed-union discriminator selects the exact pre-dedupe head so every
 * rendered statement stays byte-identical and every bind stays in place. No
 * lock, write, session authority, native kind or earlier-round helper changes. */

/** Retired in lane 142: workflowRoleNodeProbeSql and iamServiceNodeSubquerySql
 * lost all production call sites; their heads live in the native control
 * read-plan registry (control_read_plan.rs). Only iamMemberVersionProbeSql
 * below remains live. tests/unit/identity_access/read-tail-r34-dedupe.test.ts
 * holds the byte oracles. */

/** Exact pre-dedupe head shape of each iam_members identity-version probe. Only
 * the server-owned company/user expressions for the interpolated shapes are
 * passed in; all predicate text is selected from this closed union. */
type IamMemberVersionProbeShape = 'cast' | 'plain' | 'grant' | 'interp' | 'report';
export const iamMemberVersionProbeSql = (
  shape: IamMemberVersionProbeShape,
  company: string = '',
  user: string = '',
): string => {
  const aliased = shape === 'interp' || shape === 'report';
  const column = shape === 'report' ? 'm.version' : 'version';
  const table = aliased ? 'iam_members m' : 'iam_members';
  const companyExpr = shape === 'cast' ? '?::text'
    : shape === 'grant' ? 'grant_row.company_id'
    : shape === 'report' ? 'g.company_id'
    : shape === 'interp' ? company
    : '?';
  const userExpr = shape === 'cast' ? '?::text'
    : shape === 'grant' ? 'grant_row.user_id'
    : shape === 'report' ? 'g.user_id'
    : shape === 'interp' ? user
    : '?';
  return `SELECT ${column} FROM ${table} WHERE ${aliased ? 'm.company_id' : 'company_id'}=${companyExpr} AND ${aliased ? 'm.user_id' : 'user_id'}=${userExpr}`;
};
