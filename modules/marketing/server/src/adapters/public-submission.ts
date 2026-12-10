import 'server-only';
import { submitNativeMarketingPublicSubmission } from '@erpx/marketing-ui/public/native/native-marketing-public';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import type { PublicMarketingForm } from '@erpx/marketing-server/application/public-form';
import type { PublicMarketingSubmission, PublicMarketingReceipt } from '@erpx/marketing-server/domain/public-submission';

/**
 * Anonymous public-form submission delegates to the native owner route
 * (rate limit, candidate + engagement creation and receipt in one native
 * transaction). The retained TypeScript application/transaction writer is
 * retired: this adapter carries no SQL and fails closed with the native
 * transport's 503 when the native public route is not configured. The
 * `db` parameter is retained only for the existing consumer signature; the
 * form row still pins the Company/form/version the owner re-derives.
 */
async function submit(
  _db: SqlDatabase,
  row: PublicMarketingForm,
  body: PublicMarketingSubmission,
  key: string,
  ip: string,
  versioned: boolean,
): Promise<PublicMarketingReceipt> {
  return submitNativeMarketingPublicSubmission({
    companyId: row.company_id,
    formId: row.id,
    versioned,
    key,
    ip,
    body: {
      contactName: body.contactName,
      contactDetail: body.contactDetail,
      brief: body.brief,
      consentAccepted: true,
      source: body.source,
      ...(body.campaignId !== undefined ? { campaignId: body.campaignId } : {}),
      ...(body.formVersion !== undefined ? { formVersion: body.formVersion } : {}),
    },
  });
}
export function submitPublicMarketingForm(db: SqlDatabase, row: PublicMarketingForm, body: PublicMarketingSubmission, key: string, ip: string) { return submit(db, row, body, key, ip, false); }
export function submitVersionedPublicMarketingForm(db: SqlDatabase, row: PublicMarketingForm, body: PublicMarketingSubmission, key: string, ip: string) { return submit(db, row, body, key, ip, true); }
