import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ME_RD_BETA_POLICY_POINT_STORAGE,nativeManageOwnerReadFirst} from "./native-owner-read";
export function legalPortalStorageAllowance(db:SqlDatabase,companyId:string){return nativeManageOwnerReadFirst<{storage_bytes:number}>(ME_RD_BETA_POLICY_POINT_STORAGE,[companyId],db);}
