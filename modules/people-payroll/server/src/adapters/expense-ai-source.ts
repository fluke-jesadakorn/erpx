import {ppRd36TwoPredTail} from './pp-read-tail-r36-sources';
import {ppRd43DraftPaymentProjection} from './pp-read-tail-r43-sources';
import { ppRd21IdVersionStatusGuard } from './pp-read-tail-r21-sources';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_EXPENSE_AI_CLAIM,PEOPLE_PAYROLL_RD_EXPENSE_AI_DRAFT_PAYMENT,PEOPLE_PAYROLL_RD_EXPENSE_AI_PAYMENT,PEOPLE_PAYROLL_RD_EXPENSE_AI_ACTOR,PEOPLE_PAYROLL_RD_EXPENSE_AI_APPROVERS} from './native-people-payroll-read';
import {peoplePackageEnforcementMode,checkPurchasedCapability,readPurchasedAccess} from "@erpx/commercial-server/public/purchase-command-boundary";
import type {CapabilityPurpose} from "@erpx/commercial-server/public/rules/packages";
import { hospitalityOwnerProjectionSources as filesProjectionSources } from "@erpx/files-server/public/hospitality-owner-projection-sources";
import { hospitalityOwnerProjectionSources as identity_accessProjectionSources } from "@erpx/identity-access-server/public/hospitality-owner-projection-sources";
import { hospitalityOwnerProjectionSources as workflowProjectionSources } from "@erpx/workflow-server/public/hospitality-owner-projection-sources";
import { expenseNativeEffects as workflowExpenseEffects } from "@erpx/workflow-server/public/expense-native-effects";
import { createExpenseAiAllowed, createExpenseAiSource, createExpenseAiClaim, type AiClaim, type ExpenseAiActor } from "@erpx/people-payroll-server/application/expense-ai-source";
import { iamMutationGuards } from "@erpx/identity-access-server/public/iam-store";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {nativePpGuard} from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {PP_GUARD_EXPENSE_AI_EXISTS} from './pp-read-tail-r69-native';
import {approvalView} from '@erpx/workflow-server/public/approval-planning';
import { expenseRoleUsers } from "@erpx/people-payroll-server/adapters/expense-routing";
import { sha256 } from "@erpx/platform-runtime-server/public/crypto";
import {
  attachmentsV2Readable,
  attachmentsV2ReadOnly,
} from "@erpx/files-server/public/attachments/feature";
export type { AiClaim, EvidenceDocument, EvidencePage } from "@erpx/people-payroll-server/application/expense-ai-source";
export function nativeExpenseAiClaim(db: SqlDatabase) {
  return createExpenseAiClaim({
    error: violation => new ApiError(violation.status, violation.code, violation.message),
    claim: async (companyId, id) => (await nativePeoplePayrollReadAll<AiClaim>(PEOPLE_PAYROLL_RD_EXPENSE_AI_CLAIM,[id,companyId],db)).results[0],
  });
}
export async function aiClaim(db: SqlDatabase, companyId: string, id: string) {
  await checkPurchasedCapability(db,await peoplePackageEnforcementMode(),{companyId,capability:"people.expenses",purpose:"history"});
  return nativeExpenseAiClaim(db)(companyId, id);
}
export function nativeExpenseAiAllowed(db: SqlDatabase) {
  return createExpenseAiAllowed({
    async currentActor(actor) {
      const authorizationKey = crypto.randomUUID();
      try { await db.batch([...iamMutationGuards(db, actor, authorizationKey), workflowExpenseEffects(db).clearAssertions({commandId:authorizationKey})]); } catch { return false; }
      return Boolean((await nativePeoplePayrollReadAll<Record<string,unknown>>(PEOPLE_PAYROLL_RD_EXPENSE_AI_ACTOR,[actor.companyId,actor.assignmentId,actor.userId,actor.role,actor.authority?.assignmentVersion ?? null,actor.authority?.assignmentVersion ?? null,Date.now(),Date.now()],db)).results[0]);
    },
    async canDecide(actor, claim) { return (await approvalView(db, "expense", claim.id, actor)).canDecide; },
    async draftPayment(actor, claim, paymentId) { return Boolean((await nativePeoplePayrollReadAll<Record<string,unknown>>(PEOPLE_PAYROLL_RD_EXPENSE_AI_DRAFT_PAYMENT,[paymentId,claim.id,actor.companyId],db)).results[0]); },
    async approvedPeople(actor, claim) { return (await nativePeoplePayrollReadAll<{ approver_user_id: string }>(PEOPLE_PAYROLL_RD_EXPENSE_AI_APPROVERS,[claim.id,actor.companyId,claim.id],db)).results.map(row => row.approver_user_id); },
    treasury: claim => expenseRoleUsers(db, claim, "treasury"),
  });
}
export async function expenseAiAllowed(db: SqlDatabase, actor: ExpenseAiActor, claim: AiClaim, paymentId: string | null,purpose:CapabilityPurpose="new-work") {
  const mode=await peoplePackageEnforcementMode();if(mode!=="disabled"){const access=await readPurchasedAccess(db,mode,{companyId:actor.companyId,capability:"people.expenses"});if(!(purpose==="new-work"?access.newWork:purpose==="settle-existing"?access.settleExisting:access.history))return false;}
  return nativeExpenseAiAllowed(db)(actor, claim, paymentId);
}
function expenseEvidenceSql() {
  const lifecycle = attachmentsV2Readable()
    ? `AND a.source_state='available' AND EXISTS(
         SELECT 1 FROM (${filesProjectionSources.attachment_links}) l JOIN (${filesProjectionSources.attachment_sets}) s ON s.id=l.set_id
         WHERE l.attachment_id=a.id AND l.state${attachmentsV2ReadOnly() ? "='bound'" : " IN ('draft','bound')"}
           AND s.company_id=? AND s.target_type=a.owner_type AND s.target_id=a.owner_id
       )`
    : "";
  return `SELECT erpx_json_array_agg(jsonb_build_object('id',a.id,'name',a.original_name,'type',a.media_type,'purpose',a.owner_type,'key',a.object_key,'checksum',a.checksum_sha256,'bytes',a.bytes,
 'pageCount',(SELECT page_count FROM (${filesProjectionSources.attachment_documents}) attachment_documents WHERE attachment_id=a.id AND original_checksum=a.checksum_sha256),
 'pages',erpx_json((SELECT erpx_json_array_agg(jsonb_build_object('page',page_number,'key',object_key,'checksum',checksum_sha256,'bytes',bytes)) FROM (SELECT * FROM (${filesProjectionSources.attachment_derivatives}) attachment_derivatives WHERE attachment_id=a.id AND original_checksum=a.checksum_sha256 ORDER BY page_number)))
 )) manifest FROM (SELECT * FROM (${filesProjectionSources.attachments}) a WHERE revoked_at IS NULL AND ((owner_type='expense_claim' AND owner_id=?) OR (owner_type='expense_payment' AND owner_id=?)) ${lifecycle} ORDER BY id) a`;
}
export async function expenseAiSource(
  db: SqlDatabase,
  companyId: string,
  id: string,
  paymentId: string | null = null,
) {
  let evidenceSql = "", evidenceArgs: (string | null)[] = [];
  const { raw, ...source } = await createExpenseAiSource({
    error: violation => new ApiError(violation.status, violation.code, violation.message),
    claim: (companyId, id) => aiClaim(db, companyId, id),
    manifest(companyId, id, paymentId) {
      evidenceSql = expenseEvidenceSql(); evidenceArgs = [id, paymentId, ...(attachmentsV2Readable() ? [companyId] : [])];
      return { async read() { return (await db.prepare(evidenceSql).bind(...evidenceArgs).first<{ manifest: string }>())!.manifest; } };
    },
    payment: async (companyId, id, paymentId) => (await nativePeoplePayrollReadAll<Record<string, string | number | null>>(PEOPLE_PAYROLL_RD_EXPENSE_AI_PAYMENT,[paymentId,id,companyId],db)).results[0],
    digest: sha256,
  })(companyId, id, paymentId);
  const { claim, payment } = source;
  return {
    ...source,
    guards: (key: string) => [
      nativePpGuard(PP_GUARD_EXPENSE_AI_EXISTS, key, "ai-claim-source", [id, companyId, claim.workflow_stage, claim.version]),
      ...(payment
        ? [
            assertion(
              db,
              key,
              "ai-payment-source",
              ppRd21IdVersionStatusGuard('expense_payment_drafts', 'draft'),
              [paymentId, Number(payment.version)],
            ),
          ]
        : []),
      assertion(db, key, "ai-evidence-source", `(${evidenceSql})=?`, [
        ...evidenceArgs,
        raw,
      ]),
    ],
  };
}
