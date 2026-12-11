import "server-only";
import { createHash, randomUUID } from "node:crypto";
import { samePerson } from "@erpx/identity-access-ui/lib/iam";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { talentPackageEnforcementMode } from "@erpx/commercial-server/public/purchase-command-boundary";
import { capabilityRevisionSource } from "@erpx/commercial-server/public/capability-decision";
import type { CompanyPackageGrant, CompanyPackageHistoryRight } from "@erpx/commercial-server/domain/packages";
import { nativeTalentReadAll, nativeTalentReadFirst } from "./native-talent-read";
import { requireTalentCurrentAuthority } from "./purchases";
import { talentCandidatePrivacyProductSourceEntry } from "./product-entry";
import type { TalentProductPresentationOptions } from "@erpx/talent-server/domain/product-entry";

const permissions = ["legal.hold", "legal.hold.release", "legal.destroy", "people.manage"] as const;
type GrantRow = { company_id: string; package_id: string; package_version: number; state: CompanyPackageGrant["state"]; starts_at: number; ends_at: number | null; version: number; reason: string; evidence: string };
type HistoryRow = { company_id: string; package_id: string; package_version: number; source_grant_version: number; source_event_id: string; retained_at: number };
type PurchaseVerdict = { new_work: boolean; settle_existing: boolean; history: boolean; grants: GrantRow[] | string; history_rights: HistoryRow[] | string };

/** Native successor of the retired purchase read behind
 * `candidatePrivacyWorkspace`. The `talent_rd_privacy_purchase` owner
 * plan carries the three `recruit.candidates` purpose verdicts over the
 * Company grants/history facts; the presentation revision stays the
 * retained hash of those same facts. Enforcement-mode semantics stay
 * here, exactly as the metric gate keeps them: disabled presents no
 * purchase, shadow admits every purpose, enforced refuses on history. */
async function privacyPurchase(database: SqlDatabase, companyId: string) {
  const row = await nativeTalentReadFirst<PurchaseVerdict>("talent_rd_privacy_purchase", [companyId], database);
  const grants = (typeof row?.grants === "string" ? JSON.parse(row.grants) : row?.grants ?? []) as GrantRow[];
  const rights = (typeof row?.history_rights === "string" ? JSON.parse(row.history_rights) : row?.history_rights ?? []) as HistoryRow[];
  const revision = createHash("sha256").update(capabilityRevisionSource(companyId,
    grants.map((grant): CompanyPackageGrant => ({ companyId: grant.company_id, packageId: grant.package_id, packageVersion: Number(grant.package_version), state: grant.state, startsAt: Number(grant.starts_at), endsAt: grant.ends_at === null ? null : Number(grant.ends_at), version: Number(grant.version), reason: grant.reason, evidence: grant.evidence })),
    Date.now(),
    rights.map((right): CompanyPackageHistoryRight => ({ companyId: right.company_id, packageId: right.package_id, packageVersion: Number(right.package_version), sourceGrantVersion: Number(right.source_grant_version), sourceEventId: right.source_event_id, retainedAt: Number(right.retained_at) })),
  )).digest("hex");
  return { newWork: !!row?.new_work, settleExisting: !!row?.settle_existing, history: !!row?.history, revision };
}

/** Privacy reviewers receive the preservation/withdrawal state and immutable
 * action metadata, never recruiting contacts, consent or interview material.
 * Gate order mirrors the retired composition: Company scope and session
 * permission first; strict product then witnesses current authority for
 * that permission, the enforced purchase and the purchased source entry;
 * non-strict non-disabled modes witness authority and refuse on enforced
 * history before the workspace row is read. */
export async function candidatePrivacyWorkspace(actor: WorkContext, id: string, options: TalentProductPresentationOptions = {}) {
  if (actor.branchId || actor.departmentId) throw new ApiError(403, "COMPANY_HR_SCOPE_REQUIRED", "Use a Company HR or Legal assignment for candidate privacy.");
  const permission = permissions.find(value => hasPermission(actor, value));
  if (!permission) throw new ApiError(403, "CANDIDATE_PRIVACY_FORBIDDEN", "A Company HR or Legal privacy permission is required.");
  const database = (await holdingResources(actor.holdingId)).write, mode = await talentPackageEnforcementMode(), strict = !!options.strictProduct;
  let verdict: Awaited<ReturnType<typeof privacyPurchase>> | undefined;
  if (strict) {
    await requireTalentCurrentAuthority(database, actor, [permission], `talent-read:${randomUUID()}`);
    verdict = await privacyPurchase(database, actor.companyId);
    if (!verdict.history) throw new ApiError(403, "PACKAGE_REQUIRED", "This package does not permit the requested work.");
    const version = actor.authority?.assignmentVersion ?? actor.iam?.queuedAssignmentVersion ?? (await nativeTalentReadFirst<{ version: number }>("talent_rd_assignment_version", [actor.assignmentId, actor.userId, actor.companyId, actor.role], database))?.version;
    const scope = { companyId: actor.companyId, branchId: actor.branchId, departmentId: actor.departmentId, userId: actor.userId, assignmentId: actor.assignmentId, assignmentVersion: version ?? 0, role: actor.role };
    if (!await talentCandidatePrivacyProductSourceEntry(database, scope, id)) throw new ApiError(404, "CANDIDATE_NOT_FOUND", "The current purchased source is unavailable in this Company.");
  } else if (mode !== "disabled") {
    await requireTalentCurrentAuthority(database, actor, [permission], `talent-read:${randomUUID()}`);
    verdict = await privacyPurchase(database, actor.companyId);
    if (mode === "enforced" && !verdict.history) throw new ApiError(403, "PACKAGE_REQUIRED", "This package does not permit the requested work.");
  }
  const row = await nativeTalentReadFirst<{ id: string; status: string; version: number; retention_until: string; privacy_hold: boolean; privacy_requested_by: string | null; can_hold: boolean; can_release: boolean; can_erase: boolean; can_withdraw: boolean }>('talent_rd_candidate_privacy_workspace', [actor.companyId, ...permissions.flatMap(() => [actor.assignmentId, actor.userId, actor.role]), id], database);
  if (!row) throw new ApiError(404, "CANDIDATE_NOT_FOUND", "Candidate privacy source not found.");
  if (!row.can_hold && !row.can_release && !row.can_erase && !row.can_withdraw) throw new ApiError(403, "CANDIDATE_PRIVACY_FORBIDDEN", "Choose a current Company privacy work role.");
  const history = await nativeTalentReadAll<{ id: string; action: string; candidate_version: number; created_at: number }>('talent_rd_privacy_history', [id, actor.companyId], database);
  const purchase = strict || mode === "enforced" ? verdict : mode === "shadow" && verdict ? { newWork: true, settleExisting: true, history: true, revision: verdict.revision } : undefined;
  return { candidate: { id: row.id, status: row.status, version: row.version, retentionUntil: row.retention_until, privacyHold: row.privacy_hold }, actions: { hold: row.can_hold && !row.privacy_hold && row.status !== "erased", release: row.can_release && row.privacy_hold && row.status !== "erased", withdraw: row.can_withdraw && row.status === "active", erase: row.can_erase && row.status === "withdrawn" && !row.privacy_hold && !samePerson(actor, row.privacy_requested_by) }, history, purchase };
}
