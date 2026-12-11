import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeManageOwnerLock} from "./native-owner-read";

export async function lockLegacyBetaAccess(db: SqlDatabase) {
  await nativeManageOwnerLock('manage_lock_beta_policy_share',[],db);
}
