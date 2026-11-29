import { idCompanyStatusVersionGuard } from './finance-read-tail-r20-sql';
import {withFinanceConfigurationCommand,withFinancePurchasedRead} from "@erpx/finance-server/adapters/purchase-boundary";
import { FINANCE_ADVISORY_XACT_LOCK_SQL } from "./advisory-lock-dedupe-sql";
import { createTaxIdentities } from '@erpx/finance-server/application/tax-identities';
import type { TaxProjection } from '@erpx/finance-server/domain/tax-identities';
import { taxSignatureMetadata, taxSignatureGuard, taxSignatureWorkspace } from '@erpx/files-server/public/finance-tax-signatures';
import "server-only";
import { createHash } from "node:crypto";
import { z } from "zod";
import { thaiFinanceTaxPack } from "@erpx/finance-ui/lib/thai-finance-tax-pack";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import { nativeFinanceCommit } from "../../../ui/src/adapters/server/native-finance-owner-envelope";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { attachmentContent } from "@erpx/files-server/public/attachments/service";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
export { taxIdentitySchema, taxIdentityDecisionSchema, type TaxIdentity } from '@erpx/finance-server/domain/tax-identities';
import { taxIdentitySchema, taxIdentityDecisionSchema, type TaxIdentity } from '@erpx/finance-server/domain/tax-identities';
import { nativeFinanceReadAll, nativeFinanceReadFirst, FINANCE_RD_TAX_IDENTITY_ACTIVE_PARTY, FINANCE_RD_TAX_IDENTITY_PREDECESSOR, FINANCE_RD_TAX_IDENTITY_ROW, FINANCE_RD_TAX_IDENTITY_REVIEWED, FINANCE_RD_TAX_IDENTITY_LIST, FINANCE_RD_TAX_IDENTITY_PARTY_LIST } from './native-finance-read';
export function requireCompanyTaxAuthority(actor: WorkContext, permission: "finance.read" | "finance.write" | "finance.approve" | "finance.pay") { return identityService().requireCompanyTaxAuthority(actor, permission); }
export function taxSourceDigest(value: unknown) { return createHash("sha256").update(JSON.stringify(value)).digest("hex"); }
export async function prepareTaxIdentity(actor: WorkContext, input: z.input<typeof taxIdentitySchema>, commandId: string, existingId?: string) { return withFinanceConfigurationCommand(actor,{key:commandId,operation:existingId?"finance.tax-identity.edit":"finance.tax-identity.prepare",purpose:existingId?"settle-existing":"new-work"},tx=>identityService(tx).prepareTaxIdentity(actor,input,commandId,existingId)); }
export async function decideTaxIdentity(actor: WorkContext, id: string, input: z.input<typeof taxIdentityDecisionSchema>, commandId: string) { return withFinanceConfigurationCommand(actor,{key:commandId,operation:`finance.tax-identity.${input.action}`,purpose:"settle-existing",signatureRecordId:id},tx=>identityService(tx).decideTaxIdentity(actor,id,input,commandId)); }
export async function reviewedTaxIdentity(db: SqlDatabase, actor: WorkContext, id: string, partyId: string | null, date: string) { return identityService(db).reviewedTaxIdentity(actor, id, partyId, date); }
export function taxIdentityGuards(db: SqlDatabase, actor: WorkContext, commandId: string, identities: TaxIdentity[], prefix = "tax-identity") {
    return identities.map((identity, index) => assertion(db, commandId, `${prefix}-${index}`, "EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='approved' AND version=? AND rule_pack_version=?)", [identity.id, actor.companyId, identity.version, thaiFinanceTaxPack.version]));
}
export async function currentTaxSignerGuards(db: SqlDatabase, actor: WorkContext, payer: TaxIdentity, commandId: string) { await identityService(db).currentTaxSigner(actor, payer); return taxSignatureGuard(db, actor, payer.signature_link_id!, payer.id, payer.signature_sha256!, commandId, 'current-tax-signer'); }
export async function taxIdentityWorkspace(actor: WorkContext) { return withFinancePurchasedRead(actor,db=>identityService(db).taxIdentityWorkspace(actor),"finance.accounting",true); }
function identityService(provided?: SqlDatabase) {
    let pending: Promise<SqlDatabase> | undefined = provided ? Promise.resolve(provided) : undefined;
    const db = (actor: WorkContext) => pending ??= holdingResources(actor.holdingId).then(r => r.write);
    return createTaxIdentities({ error: (...args) => new ApiError(...args), authorize: requirePermission, ready: async (actor) => { await db(actor); }, now: Date.now, replay: async (actor, key, operation, id, input) => replayCommand(await db(actor), actor, key, operation, id, input), activeParty: async (actor, id) => !!await nativeFinanceReadFirst(FINANCE_RD_TAX_IDENTITY_ACTIVE_PARTY, [id, actor.companyId], await db(actor)), predecessor: async (actor, id, partyId) => !!await nativeFinanceReadFirst(FINANCE_RD_TAX_IDENTITY_PREDECESSOR, [id, actor.companyId, partyId], await db(actor)), identity: async (actor, id) => nativeFinanceReadFirst<TaxIdentity>(FINANCE_RD_TAX_IDENTITY_ROW, [id, actor.companyId], await db(actor)), signatureMetadata: async (actor, id, linkId) => taxSignatureMetadata(await db(actor), actor, id, linkId), signatureContent: async (actor, linkId) => { const { files } = await holdingResources(actor.holdingId), content = await attachmentContent(await db(actor), files, actor, linkId, 'original'), bytes = Buffer.from(await content.object.arrayBuffer()); return { sha256: createHash('sha256').update(bytes).digest('hex'), base64: bytes.toString('base64') }; }, reviewedIdentity: async (actor, id, partyId, date) => nativeFinanceReadFirst<TaxIdentity>(FINANCE_RD_TAX_IDENTITY_REVIEWED, [id, actor.companyId, partyId, date, date, thaiFinanceTaxPack.version], await db(actor)), currentSignerHash: async (actor, linkId) => { const { files } = await holdingResources(actor.holdingId), content = await attachmentContent(await db(actor), files, actor, linkId, 'original'); return createHash('sha256').update(Buffer.from(await content.object.arrayBuffer())).digest('hex'); }, identities: async (actor) => (await nativeFinanceReadAll<TaxProjection>(FINANCE_RD_TAX_IDENTITY_LIST, [actor.companyId], await db(actor))).results, parties: async (actor) => (await nativeFinanceReadAll<TaxProjection>(FINANCE_RD_TAX_IDENTITY_PARTY_LIST, [actor.companyId], await db(actor))).results, signatures: async (actor) => taxSignatureWorkspace(await db(actor), actor), commitPreparation: async ({ actor, input, commandId, existingId, id, operation, now }) => {
            const write = await db(actor), values = [input.partyId, input.legalName, input.taxId, input.address, input.branchCode, input.entityKind, input.vatRegistered, input.vatRegistrationEvidence, input.effectiveFrom, input.effectiveTo, input.previousIdentityId, input.signerName, input.signerAuthority, input.rulePackVersion, input.evidenceRef];
            const version = existingId ? (input.expectedVersion ?? 0) + 1 : 1;
            return nativeFinanceCommit(write, actor, commandId, operation, input, id, version, { id, status: "draft", version }, existingId ? 'collab_finance_tax_identity_update' : 'collab_finance_tax_identity_insert', existingId ? [...values, now, id] : [id, actor.companyId, ...values, actor.userId, now, now], [
                ...(existingId ? [assertion(write, commandId, "draft", "EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='draft' AND version=? AND created_by=?)", [id, actor.companyId, input.expectedVersion ?? 0, actor.userId])] : []),
                ...(input.partyId ? [assertion(write, commandId, "party", "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND status='active' AND person_id IS NULL)", [input.partyId, actor.companyId])] : []),
            ]);
        }, commitDecision: async ({ actor, id, input, commandId, row, operation, signature, status, now }) => {
            const write = await db(actor), guards = signature ? taxSignatureGuard(write, actor, signature.linkId, id, signature.sha256, commandId, 'signature') : [];
            const supersede = input.action === "approve" && Boolean(row.previous_identity_id);
            const decision = [status, actor.userId, input.reason, now, signature?.linkId ?? null, signature?.sha256 ?? null, signature?.mediaType ?? null, signature?.dataUri ?? null, now, id];
            return nativeFinanceCommit(write, actor, commandId, operation, input, id, input.expectedVersion + 1, { id, status, version: input.expectedVersion + 1, signatureSha256: signature?.sha256 ?? null }, supersede ? 'collab_finance_tax_identity_approve' : 'collab_finance_tax_identity_decide', supersede ? [now, row.previous_identity_id, ...decision] : decision, [
                write.prepare(FINANCE_ADVISORY_XACT_LOCK_SQL).bind(`finance-taxpayer:${actor.companyId}`),
                assertion(write, commandId, "identity", idCompanyStatusVersionGuard("finance_tax_identities", "draft"), [id, actor.companyId, input.expectedVersion]), ...guards,
                ...(input.action === "approve" ? [
                    ...(row.previous_identity_id ? [assertion(write, commandId, "previous", "EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='approved' AND party_id IS NOT DISTINCT FROM ?::text)", [row.previous_identity_id, actor.companyId, row.party_id])] : []),
                    assertion(write, commandId, "one-current", "NOT EXISTS(SELECT 1 FROM finance_tax_identities WHERE company_id=? AND party_id IS NOT DISTINCT FROM ?::text AND status='approved')", [actor.companyId, row.party_id]),
                ] : []),
            ]);
        } });
}
