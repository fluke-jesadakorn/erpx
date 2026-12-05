import {
  ME_RD_BETA_POLICY_POINT_ALL,
  ME_RD_BETA_POLICY_POINT_BRANCH,
  ME_RD_BETA_POLICY_POINT_MEMBER,
} from './native-owner-read';

/** Closed beta_policy point-read projection union. The statement bytes live
 * only in the mounted native `/manage/command-plan` registry. */
export type BetaPolicyPointProjection = '*' | 'member_limit' | 'branch_limit';

/** Closed projection-to-kind map. No other projection can reach the native
 * reader; an unregistered kind fails closed in both the transport and Rust. */
export const betaPolicyPointKind: Readonly<Record<BetaPolicyPointProjection, string>> = {
  '*': ME_RD_BETA_POLICY_POINT_ALL,
  member_limit: ME_RD_BETA_POLICY_POINT_MEMBER,
  branch_limit: ME_RD_BETA_POLICY_POINT_BRANCH,
};
