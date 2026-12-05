import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {ME_RD_BETA_POLICY_POINT_STORAGE,nativeManageOwnerReadFirst} from './native-owner-read';
import {betaPolicyLimitSql} from './beta-policy-limit-sql';
export const betaPolicyStorageBytesSql = betaPolicyLimitSql('storage_bytes');
export function attachmentServiceManageErpxFacts(db: SqlDatabase) { return { readBetaPolicy20: (facts: {
        companyId: string;
    }) => nativeManageOwnerReadFirst<{
        storage_bytes: number;
    }>(ME_RD_BETA_POLICY_POINT_STORAGE,[facts.companyId],db) }; }
