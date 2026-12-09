import {nativeFinanceReadFirst,nativeFinanceFragmentReadFirst,FINANCE_RD_ASSIGNMENT_VERSION,FINANCE_RD_LEGAL_SETUP_ENTRY,FINANCE_RD_LEGAL_SETUP_ENTRY_PROD,FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_BUILT,FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_ENG} from './native-finance-read';
import { engineeringVerificationPredicate } from "@erpx/platform-administration-server/public/engineering-verification";
import { FINANCE_SCOPE_BIND_SQL } from './finance-read-tail-r44-sql';
import "server-only";
import {materializedClockCteSql} from './finance-read-tail-r19-sql';
import { readPurchasedAccesses } from "@erpx/commercial-server/public/purchase-command-boundary";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { assignmentReadSql } from "@erpx/identity-access-server/public/record-source-authority";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { financeReferenceCapabilities, financePurchaseControls, requireFinanceCurrentAuthority } from "@erpx/finance-server/adapters/purchase-boundary";
import { taxIdentityWorkspace } from "@erpx/finance-server/adapters/finance-tax-identities";
import { withholdingWorkspace } from "@erpx/finance-server/adapters/finance-withholding";
import { withholdingMonthlyWorkspace } from "@erpx/finance-server/adapters/finance-withholding-remittance";
import {packageClockSql,purchasedCapabilityPredicate} from "@erpx/commercial-server/public/purchased-capability-sql";
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {FinanceProductPresentationOptions} from "@erpx/finance-server/adapters/record-presentation";
import type {FinancePurchaseControls} from "@erpx/finance-server/domain/purchase-controls";

type LegalSetupScope = Pick<WorkContext, "holdingId" | "companyId" | "branchId" | "departmentId" | "userId" | "assignmentId" | "role"> & { assignmentVersion: number };

/** The included foundation exposes legal setup, never the full Finance product.
 * The normal role service still owns selection, release and session checks. */
export async function financeProductLegalSetupEntry(scope: LegalSetupScope) {
  if (scope.branchId || scope.departmentId || !Number.isSafeInteger(scope.assignmentVersion) || scope.assignmentVersion<1) return null;
  const database = (await holdingResources(scope.holdingId)).write;
  const access = await readPurchasedAccesses(database, "enforced", scope.companyId, financeReferenceCapabilities());
  const permitted = Object.entries(access).filter(([,value])=>value.history);if(!permitted.length)return null;
  const scheduled=scheduledFeaturePredicate("legal_setup_scope.company_id","finance");
  const fragments=permitted.map(([capability])=>purchasedCapabilityPredicate("legal_setup_scope.company_id",capability,"history","legal_setup_clock.now_ms"));
  // Prod arms admit only the exact scheduled shapes frozen or
  // planner-reconstructed by the fragment channel: unbuilt (FALSE accepted
  // in both CASE branches), built (release-<64hex> stamp literal, strictly
  // rebuilt by the planner from the artifact version), and
  // engineering-context (strictly rebuilt from parsed run/fingerprint/
  // manifest/identity fields). Any other production render (nonstandard
  // artifact stamp or renderer drift) keeps the retained fallback below.
  const production=process.env.NODE_ENV==="production",engineering=production?engineeringVerificationPredicate("engineering_subject.company_id"):"FALSE";
  const kind=scheduled==="TRUE"?FINANCE_RD_LEGAL_SETUP_ENTRY
    :production&&engineering==="FALSE"&&scheduled.startsWith("EXISTS(")&&scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=legal_setup_scope.company_id AND f.module_id='finance'")&&scheduled.endsWith("AND FALSE)) END))")?FINANCE_RD_LEGAL_SETUP_ENTRY_PROD
    :production&&engineering==="FALSE"&&scheduled.startsWith("EXISTS(")&&scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=legal_setup_scope.company_id AND f.module_id='finance'")&&scheduled.endsWith("END))")&&/release\.software_version='release-[0-9a-f]{64}'/.test(scheduled)?FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_BUILT
    :production&&engineering!=="FALSE"&&scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=engineering_subject.company_id AND f.module_id='finance'")?FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_ENG:null;
  const current=kind?await nativeFinanceFragmentReadFirst<Record<string,unknown>>(kind,fragments,[scope.companyId,scope.branchId,scope.departmentId,scope.assignmentId,scope.userId,scope.role,scope.assignmentId,scope.assignmentVersion],database,kind===FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_BUILT||kind===FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_ENG?scheduled:undefined)
    :await database.prepare(`${materializedClockCteSql('legal_setup_clock', packageClockSql)}
    SELECT 1 FROM (${FINANCE_SCOPE_BIND_SQL}) legal_setup_scope CROSS JOIN legal_setup_clock
    WHERE ${assignmentReadSql("legal_setup_scope", "finance.read")} AND EXISTS(SELECT 1 FROM assignments WHERE id=? AND version=?)
    AND ${scheduled}
    AND (${fragments.join(" OR ")})`)
    .bind(scope.companyId,scope.branchId,scope.departmentId,scope.assignmentId,scope.userId,scope.role,scope.assignmentId,scope.assignmentVersion).first();
  return current ? { revision: permitted[0][1].revision } : null;
}

async function strictLegalSetupScope(actor:WorkContext,captured?:LegalSetupScope):Promise<LegalSetupScope>{
 const database=(await holdingResources(actor.holdingId)).write;await requireFinanceCurrentAuthority(database,actor,`finance-legal-product:${crypto.randomUUID()}`);
 const version=captured?.assignmentVersion??actor.authority?.assignmentVersion??actor.iam?.queuedAssignmentVersion??await nativeFinanceReadFirst<number>(FINANCE_RD_ASSIGNMENT_VERSION,[actor.assignmentId,actor.userId,actor.companyId,actor.role],database);
 const scope=captured??{...actor,assignmentVersion:version??0};if(!await financeProductLegalSetupEntry(scope))throw new ApiError(403,"PACKAGE_REQUIRED","An authorized accounting product or included foundation is required for Company legal setup.");return scope;
}

/** This page must remain usable by included posting foundations. Do not read
 * supplier withholding, bank or monthly tax data merely to show legal setup. */
export async function financeLegalSetupWorkspace(actor: WorkContext,options:FinanceProductPresentationOptions={}) {
  const configurationCapabilities = financeReferenceCapabilities();
  const strictScope=options.strictProduct?await strictLegalSetupScope(actor):null;
  const strictPurchases:FinancePurchaseControls|undefined=strictScope?Object.fromEntries(Object.entries(await readPurchasedAccesses((await holdingResources(actor.holdingId)).write,"enforced",actor.companyId,[...new Set([...configurationCapabilities,"finance.tax"])])).map(([capability,value])=>[capability,{newWork:value.newWork,settleExisting:value.settleExisting,history:value.history,revision:value.revision}])):undefined;
  const [identities, purchases] = await Promise.all([
    taxIdentityWorkspace(actor),
    strictPurchases??financePurchaseControls(actor, [...new Set([...configurationCapabilities, "finance.tax"])]),
  ]);
  const sourceOnly = purchases !== undefined && !purchases["finance.accounting"].history;
  const tax = !purchases || purchases["finance.tax"].history
    ? await Promise.all([withholdingWorkspace(actor), withholdingMonthlyWorkspace(actor)]).then(([withholding, monthly]) => ({ withholding, monthly }))
    : null;
  // Omit an unavailable GL control from the included-only provider. It should
  // describe legal setup, rather than advise the user to purchase general GL.
  const identityPurchases = sourceOnly && purchases
    ? Object.fromEntries(Object.entries(purchases).filter(([capability]) => capability !== "finance.accounting"))
    : purchases;
  if(strictScope)await strictLegalSetupScope(actor,strictScope);
  return { identities, tax, sourceOnly, purchases: identityPurchases, configurationCapabilities };
}
