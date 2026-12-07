import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {planIdentityStatement,PC_LOCK_IAM_REVIEWS_SHARE} from "./native-control-read-plan";
/** Lifecycle-owned review identity only. Standing Organization grants and
 * independent IT preparation do not belong to the People product. */
export const peoplePackageReviewSources="SELECT id,company_id,status,version,reviewed_by FROM iam_reviews";
export function peoplePackageReviewSourceReadLocks(database:SqlDatabase){return [planIdentityStatement(database,PC_LOCK_IAM_REVIEWS_SHARE,[])];}
