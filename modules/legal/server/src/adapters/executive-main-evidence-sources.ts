import {legalMetricReadScope} from "@erpx/legal-server/adapters/metric-purchases";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { visibility as legalVisibility } from "@erpx/legal-server/public/legal/access";
import { LegalEvidenceRow, LegalHoldEvidenceRow } from '@erpx/platform-runtime-server/public/executive/evidence-contract';
import { legalExecutiveObligationSpineHead, legalExecutiveHoldSpineHead } from './legal-read-tail-r46-sources';
import contract from './executive-main-evidence-sources.json' with { type: 'json' };
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import { engineeringVerificationPredicate, engineeringVerificationContext } from "@erpx/platform-administration-server/public/engineering-verification";
import { nativeLegalReadAll, nativeLegalReadFirst, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_QC, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_OPEN, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_ENF, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_MGR, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_OPEN, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_ENF, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_MGR, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_QC, LEGAL_RD_EVIDENCE_HOLD_POINT_N_OPEN, LEGAL_RD_EVIDENCE_HOLD_POINT_N_ENF, LEGAL_RD_EVIDENCE_HOLD_POINT_N_MGR, LEGAL_RD_EVIDENCE_HOLD_POINT_R_OPEN, LEGAL_RD_EVIDENCE_HOLD_POINT_R_ENF, LEGAL_RD_EVIDENCE_HOLD_POINT_R_MGR, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_ENF_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_MGR_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_ENF_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_MGR_PROD, LEGAL_RD_EVIDENCE_HOLD_POINT_N_ENF_PROD, LEGAL_RD_EVIDENCE_HOLD_POINT_N_MGR_PROD, LEGAL_RD_EVIDENCE_HOLD_POINT_R_ENF_PROD, LEGAL_RD_EVIDENCE_HOLD_POINT_R_MGR_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD_QC, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_ENG, LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_ENG, LEGAL_RD_EVIDENCE_HOLD_POINT_N_ENG, LEGAL_RD_EVIDENCE_HOLD_POINT_R_ENG, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG_QC, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG_Q, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG_C, LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG_QC, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG_Q, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG_C, LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG_QC } from './native-legal-read';
/** Native-owned evidence projections shared by the search and point reads.
 * Frozen shapes dispatch to the native Legal read contract; every other
 * shape keeps the retained TypeScript statement below verbatim. */
const evidenceObligationSelect = legalExecutiveObligationSpineHead(
    contract.obligationProjection, '        ');
const evidenceHoldSelect = legalExecutiveHoldSpineHead(
    contract.holdProjection, '        ');
function activeSchedulePredicate() {
    return `i.kind IN ('contract','obligation','license','ip','matter')
    AND i.state NOT IN ('archived','closed','cancelled','terminated','expired','completed')
    AND s.state NOT IN ('completed','waived','cancelled','closed','acknowledged','accepted','billed')`;
}
const SEARCH_KINDS = {
    obligation: {
        n: {
            open: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_QC },
            enf: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_QC },
            mgr: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_QC },
            enfProd: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_PROD_QC },
            mgrProd: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_PROD_QC },
            eng: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENG_QC },
        },
        r: {
            open: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_QC },
            enf: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_QC },
            mgr: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_QC },
            enfProd: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_PROD_QC },
            mgrProd: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_PROD_QC },
            eng: { plain: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG, q: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG_Q, c: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG_C, qc: LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENG_QC },
        },
    },
    hold: {
        n: {
            open: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_QC },
            enf: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_QC },
            mgr: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_QC },
            enfProd: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_PROD_QC },
            mgrProd: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_PROD_QC },
            eng: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENG_QC },
        },
        r: {
            open: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_QC },
            enf: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_QC },
            mgr: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_QC },
            enfProd: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_PROD_QC },
            mgrProd: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_PROD_QC },
            eng: { plain: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG, q: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG_Q, c: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG_C, qc: LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENG_QC },
        },
    },
} as const;
const POINT_KINDS = {
    obligation: {
        n: { open: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_OPEN, enf: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_ENF, mgr: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_MGR, enfProd: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_ENF_PROD, mgrProd: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_MGR_PROD, eng: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_ENG },
        r: { open: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_OPEN, enf: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_ENF, mgr: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_MGR, enfProd: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_ENF_PROD, mgrProd: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_MGR_PROD, eng: LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_ENG },
    },
    hold: {
        n: { open: LEGAL_RD_EVIDENCE_HOLD_POINT_N_OPEN, enf: LEGAL_RD_EVIDENCE_HOLD_POINT_N_ENF, mgr: LEGAL_RD_EVIDENCE_HOLD_POINT_N_MGR, enfProd: LEGAL_RD_EVIDENCE_HOLD_POINT_N_ENF_PROD, mgrProd: LEGAL_RD_EVIDENCE_HOLD_POINT_N_MGR_PROD, eng: LEGAL_RD_EVIDENCE_HOLD_POINT_N_ENG },
        r: { open: LEGAL_RD_EVIDENCE_HOLD_POINT_R_OPEN, enf: LEGAL_RD_EVIDENCE_HOLD_POINT_R_ENF, mgr: LEGAL_RD_EVIDENCE_HOLD_POINT_R_MGR, enfProd: LEGAL_RD_EVIDENCE_HOLD_POINT_R_ENF_PROD, mgrProd: LEGAL_RD_EVIDENCE_HOLD_POINT_R_MGR_PROD, eng: LEGAL_RD_EVIDENCE_HOLD_POINT_R_ENG },
    },
} as const;
// Exact gated dispatch (Legal precedent: kinds freeze the non-production
// scheduled render). Any other purchase/scheduled shape keeps the retained
// TypeScript builders below verbatim.
function evidencePurchaseMode(actor: WorkContext, purchase: { where: string }) {
    if (purchase.where === 'TRUE') return 'open';
    if (scheduledFeaturePredicate('i.company_id', 'legal') !== 'TRUE') return null;
    const manager = !actor.branchId && !actor.departmentId && hasPermission(actor, 'legal.manage');
    if (manager && purchase.where.endsWith("OR i.kind IN ('rule','template'))")) return 'mgr';
    if (!manager && purchase.where.endsWith('AND TRUE')) return 'enf';
    return null;
}
// Production FALSE-segment gate, mirroring integrationsKind exactly.
function evidenceProdMode(actor: WorkContext, purchase: { where: string }) {
    if (process.env.NODE_ENV !== 'production' || engineeringVerificationPredicate('engineering_subject.company_id') !== 'FALSE') return null;
    const scheduled = scheduledFeaturePredicate('i.company_id', 'legal');
    if (!scheduled.startsWith('EXISTS(') || !scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'")) return null;
    const manager = !actor.branchId && !actor.departmentId && hasPermission(actor, 'legal.manage');
    if (manager && purchase.where.endsWith(`(${scheduled} OR i.kind IN ('rule','template'))`)) return 'mgrProd';
    if (!manager && purchase.where.endsWith(`AND ${scheduled}`)) return 'enfProd';
    return null;
}
// Engineering-context gate, mirroring integrations eng dispatch exactly.
function evidenceEngMode(actor: WorkContext, purchase: { where: string }) {
    const engContext = engineeringVerificationContext();
    if (!engContext) return null;
    const scheduled = scheduledFeaturePredicate('i.company_id', 'legal');
    if (!scheduled.includes('engineering_verification_contexts')) return null;
    const manager = !actor.branchId && !actor.departmentId && hasPermission(actor, 'legal.manage');
    if (manager && purchase.where.endsWith(`(${scheduled} OR i.kind IN ('rule','template'))`)) return { dim: 'mgr' as const, scheduled };
    if (!manager && purchase.where.endsWith(`AND ${scheduled}`)) return { dim: 'enf' as const, scheduled };
    return null;
}
export function executiveMainEvidenceSources(db: SqlDatabase) {
    return { async factsSearchLegalEvidence(actor: WorkContext, isObligation: boolean, cursor: {
            id: string;
        } | null, input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "active-legal-obligations" | "active-legal-holds";
            cursor?: string | undefined;
        }): Promise<{
            rows: LegalEvidenceRow[] | LegalHoldEvidenceRow[];
        }> {
            const visibility = legalVisibility(actor),purchase=await legalMetricReadScope(db,actor,isObligation?"active-legal-obligations":"active-legal-holds");
            const conditions = [visibility.sql,purchase.where, isObligation
                    ? activeSchedulePredicate()
                    : "h.state IN ('active','release_requested')"];
            const values: unknown[] = [...visibility.values];
            if (input.query) {
                conditions.push(isObligation
                    ? "(position(lower(?) in lower(s.title||' '||s.category||' '||i.title))>0)"
                    : "(position(lower(?) in lower(i.title||' '||i.kind||' '||h.state))>0)");
                values.push(input.query);
            }
            if (cursor) {
                conditions.push(`${isObligation ? "s" : "h"}.id>?`);
                values.push(cursor.id);
            }
            const mode = evidencePurchaseMode(actor, purchase);
            const prodMode = mode ? null : evidenceProdMode(actor, purchase);
            const eng = mode || prodMode ? null : evidenceEngMode(actor, purchase);
            const kind = mode ? SEARCH_KINDS[isObligation ? 'obligation' : 'hold'][actor.role === 'legal_requester' ? 'r' : 'n'][mode][input.query ? (cursor ? 'qc' : 'q') : (cursor ? 'c' : 'plain')] : prodMode && isObligation ? SEARCH_KINDS.obligation[actor.role === 'legal_requester' ? 'r' : 'n'][prodMode][input.query ? (cursor ? 'qc' : 'q') : (cursor ? 'c' : 'plain')] : prodMode && !isObligation ? SEARCH_KINDS.hold[actor.role === 'legal_requester' ? 'r' : 'n'][prodMode][input.query ? (cursor ? 'qc' : 'q') : (cursor ? 'c' : 'plain')] : eng ? SEARCH_KINDS[isObligation ? 'obligation' : 'hold'][actor.role === 'legal_requester' ? 'r' : 'n'].eng[input.query ? (cursor ? 'qc' : 'q') : (cursor ? 'c' : 'plain')] : null;
            const nativeValues = [...values, input.limit + 1, ...(eng ? [eng.dim, eng.scheduled] : [])] as (string | number | null)[];
            if (kind && isObligation) return { rows: (await nativeLegalReadAll<LegalEvidenceRow>(kind, nativeValues, db)).results };
            if (kind) return { rows: (await nativeLegalReadAll<LegalHoldEvidenceRow>(kind, nativeValues, db)).results };
            const rows = isObligation
                ? (await db.prepare(`${evidenceObligationSelect}${conditions.join(" AND ")} ORDER BY s.id LIMIT ?`).bind(...values, input.limit + 1).all<LegalEvidenceRow>()).results
                : (await db.prepare(`${evidenceHoldSelect}${conditions.join(" AND ")} ORDER BY h.id LIMIT ?`).bind(...values, input.limit + 1).all<LegalHoldEvidenceRow>()).results;
            return { rows };
        }, async factsReadLegalEvidence(actor: WorkContext, isObligation: boolean, recordId: string): Promise<{
            row: LegalEvidenceRow | LegalHoldEvidenceRow | null;
        }> {
            const visibility = legalVisibility(actor),purchase=await legalMetricReadScope(db,actor,isObligation?"active-legal-obligations":"active-legal-holds");
            const mode = evidencePurchaseMode(actor, purchase) ?? evidenceProdMode(actor, purchase);
            const eng = mode ? null : evidenceEngMode(actor, purchase);
            const kind = mode ? POINT_KINDS[isObligation ? 'obligation' : 'hold'][actor.role === 'legal_requester' ? 'r' : 'n'][mode] : eng ? POINT_KINDS[isObligation ? 'obligation' : 'hold'][actor.role === 'legal_requester' ? 'r' : 'n'].eng : null;
            const nativeValues = [recordId, ...visibility.values, ...(eng ? [eng.dim, eng.scheduled] : [])] as (string | number | null)[];
            if (kind && isObligation) return { row: await nativeLegalReadFirst<LegalEvidenceRow>(kind, nativeValues, db) };
            if (kind) return { row: await nativeLegalReadFirst<LegalHoldEvidenceRow>(kind, nativeValues, db) };
            const row = isObligation
                ? await db.prepare(`${evidenceObligationSelect}s.id=? AND ${visibility.sql} AND ${purchase.where} AND ${activeSchedulePredicate()}`)
                    .bind(recordId, ...visibility.values).first<LegalEvidenceRow>()
                : await db.prepare(`${evidenceHoldSelect}h.id=? AND ${visibility.sql} AND ${purchase.where} AND h.state IN ('active','release_requested')`)
                    .bind(recordId, ...visibility.values).first<LegalHoldEvidenceRow>();
            return { row };
        } };
}
