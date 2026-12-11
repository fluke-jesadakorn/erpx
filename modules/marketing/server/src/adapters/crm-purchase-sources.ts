import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {marketingPointExistsSql} from './marketing-point-exists-sql';
import {marketingSelectHeadSql} from './select-head-sql';
import {MARKETING_LK_CRM_PURCHASE_SOURCE_READ,nativeMarketingLock} from './native-marketing-read';
/** Captured form identity and immutable submission event survive later form
 * retirement; a supplied source label is never a candidate handoff witness. */
export const crmMarketingCandidateSources=marketingSelectHeadSql(`candidate.* FROM marketing_lead_candidates candidate
 JOIN marketing_assets form ON form.id=candidate.form_id AND form.company_id=candidate.company_id AND form.kind='form' AND form.version>=candidate.form_version
 JOIN marketing_asset_events captured ON captured.asset_id=form.id AND captured.version=candidate.form_version AND captured.action='activate' AND captured.status='active'
 JOIN marketing_engagement_events submission ON submission.candidate_id=candidate.id AND submission.version=1 AND submission.event_type='form_submit'
 WHERE length(trim(candidate.consent_evidence))>=3`,'');
export const crmMarketingCampaignSources=marketingSelectHeadSql('id,company_id',' FROM marketing_campaigns');
/** One fixed owner projection for the retired public-submission receipt
 * witness, kept as a frozen byte oracle for the native read plan
 * (`marketing-public-submission-receipt-witness`). The purchase path and the
 * public-form load plan that exact statement on the native port and execute
 * it inside the caller's Holding transaction; no production caller prepares
 * this string. Callers supplied only the key, Company, form id and form
 * version as positional binds. */
export const publicSubmissionReceiptWitness=marketingPointExistsSql('marketing_public_receipts receipt JOIN ('+crmMarketingCandidateSources+') candidate ON candidate.id=receipt.candidate_id','receipt.key=? AND candidate.company_id=? AND candidate.form_id=? AND candidate.form_version=?');
export async function crmMarketingSourceReadLocks(database:SqlDatabase){return [await nativeMarketingLock(MARKETING_LK_CRM_PURCHASE_SOURCE_READ,{},database)];}
