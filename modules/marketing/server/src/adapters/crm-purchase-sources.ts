import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {marketingSelectHeadSql} from './select-head-sql';
import {nativeMarketingLock} from './native-marketing-read';
/** Captured form identity and immutable submission event survive later form
 * retirement; a supplied source label is never a candidate handoff witness. */
export const crmMarketingCandidateSources=marketingSelectHeadSql(`candidate.* FROM marketing_lead_candidates candidate
 JOIN marketing_assets form ON form.id=candidate.form_id AND form.company_id=candidate.company_id AND form.kind='form' AND form.version>=candidate.form_version
 JOIN marketing_asset_events captured ON captured.asset_id=form.id AND captured.version=candidate.form_version AND captured.action='activate' AND captured.status='active'
 JOIN marketing_engagement_events submission ON submission.candidate_id=candidate.id AND submission.version=1 AND submission.event_type='form_submit'
 WHERE length(trim(candidate.consent_evidence))>=3`,'');
export async function crmMarketingSourceReadLocks(database:SqlDatabase){return [await nativeMarketingLock('marketing-lock-crm-purchase-source-read',{},database)];}
