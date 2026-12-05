import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {ME_LK_BETA_POLICY_SHARE,nativeManageOwnerLock} from "./native-owner-read";

export async function lockLegacyBetaAccess(db: SqlDatabase) {
  await nativeManageOwnerLock(ME_LK_BETA_POLICY_SHARE,[],db);
}
