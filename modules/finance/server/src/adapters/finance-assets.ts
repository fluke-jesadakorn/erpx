import { companyIdRowsSql } from './finance-read-tail-r56-sql';
import { versionStatusGuardSql } from './finance-read-tail-r52-sql';
import { financeReferenceListSql } from './finance-read-tail-r42-sql';
import { tableByIdSql } from './finance-read-tail-r49-sql';
import { ASSET_DEPRECIATIONS_SQL, ASSET_DRAFT_DISPOSAL_SQL } from './finance-read-tail-r39-sql';
import { APPROVED_SECONDARY_CHART_CORRELATED_GUARD } from './finance-read-tail-r41-sql';
import { idCompanyStatusVersionGuard } from './finance-read-tail-r20-sql';
import { withFinancePurchasedCommand, withFinancePurchasedRead } from "@erpx/finance-server/adapters/purchase-boundary";
import { APPROVED_SECONDARY_CHART_RULE_SQL } from './finance-read-tail-r15-sql';
import { DIMENSION_DEFINITIONS_SQL } from './finance-read-tail-r17-sql';
import { nativeFinanceAssets } from '@erpx/collaboration-server/adapters/native-finance-assets';
import { nativeFinanceReadAll, nativeFinanceReadFirst, nativeFinanceReadScalarFirst, FINANCE_RD_ASSET_ACCOUNT_ROWS, FINANCE_RD_ASSET_EVENT_LIST, FINANCE_RD_ASSET_DISPOSAL_LIST, FINANCE_RD_ASSET_REVIEWED_POLICY, FINANCE_RD_ASSET_DEPRECIATION_HISTORY, FINANCE_RD_ASSET_LATEST_DEPRECIATION, FINANCE_RD_ASSET_RETAINED_POLICY_HASH, FINANCE_RD_ASSET_DIMENSION_VALUES } from './native-finance-read';
import { financeOwnerDecisionEffects } from "@erpx/workflow-server/public/finance-owner-decision-effects";
import { financeTransaction } from "@erpx/finance-server/public/finance-transactions";
import { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {executeCommand,replayCommand} from "@erpx/workflow-server/public/commands";
import {nativeFinanceCommit} from "../../../ui/src/adapters/server/native-finance-owner-envelope";
import {snapshotMoney} from '@erpx/finance-server/public/company-money';
import { sha256 } from "@erpx/platform-runtime-server/public/crypto";
import {prepareJournal} from '@erpx/finance-server/public/journal-planning';
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import { createAssets } from "@erpx/finance-server/application/assets";
import { assetSchema, assetEditSchema, assetActivationSchema, assetDepreciationSchema, assetDecisionSchema, assetDisposalSchema, type Asset, type AssetRow, type Disposal } from "@erpx/finance-server/domain/assets";
export { assetSchema, assetEditSchema, assetActivationSchema, assetDepreciationSchema, assetDecisionSchema, assetDisposalSchema } from "@erpx/finance-server/domain/assets";
function assetGuards(write: SqlDatabase, actor: WorkContext, id: string, asset: Asset) {
    return [
        write.prepare("SELECT id FROM finance_assets WHERE id=? AND company_id=? FOR UPDATE").bind(asset.id, actor.companyId),
        assertion(write, id, "asset-version", versionStatusGuardSql('finance_assets', '?', ''), [asset.id, actor.companyId, asset.version, asset.status]),
    ];
}
async function event(write: SqlDatabase, actor: WorkContext, key: string, assetId: string, assetVersion: number, type: string, payload: unknown, createdAt: number) {
    return await nativeFinanceAssets(write, actor.companyId).eventInsert([`asset-event-${key}`, assetId, actor.companyId, type, assetVersion, key, JSON.stringify(payload), actor.userId, createdAt]);
}
export async function assetDetail(actor: WorkContext, id: string) { return withFinancePurchasedRead(actor,db=>nativeAssets(db).assetDetail(actor, id),"finance.accounting",false,["finance.asset-recognition","finance.asset-disposal"]); }
export async function assetPage(actor: WorkContext) { return withFinancePurchasedRead(actor,db=>nativeAssets(db).assetPage(actor),"finance.accounting",false,["finance.asset-recognition","finance.asset-disposal"]); }
export async function assetOptions(actor: WorkContext) { return withFinancePurchasedRead(actor,db=>nativeAssets(db).assetOptions(actor),"finance.accounting",false,["finance.asset-recognition","finance.asset-disposal"]); }
export async function createAsset(actor: WorkContext, input: z.infer<typeof assetSchema>, key: string) { return withFinancePurchasedCommand(actor,{key,operation:"finance.asset.create",purpose:"new-work", alternativeCapabilities:["finance.asset-recognition"]},tx=>nativeAssets(tx,Boolean(tx)).createAsset(actor, input, key)); }
export async function editAsset(actor: WorkContext, id: string, input: z.infer<typeof assetEditSchema>, key: string) { return withFinancePurchasedCommand(actor,{key,operation:"finance.asset.edit",purpose:"new-work", alternativeCapabilities:["finance.asset-recognition"]},tx=>nativeAssets(tx,Boolean(tx)).editAsset(actor, id, input, key)); }
export async function cancelDraftAsset(actor: WorkContext, id: string, input: z.infer<typeof assetDecisionSchema>, key: string) { return withFinancePurchasedCommand(actor,{key,operation:"finance.asset.cancel",purpose:"settle-existing", alternativeCapabilities:["finance.asset-recognition"]},tx=>nativeAssets(tx,Boolean(tx)).cancelDraftAsset(actor, id, input, key)); }
export async function activateAsset(actor: WorkContext, id: string, input: z.infer<typeof assetActivationSchema>, key: string) { return withFinancePurchasedCommand(actor,{key,operation:"finance.asset.activate",purpose:"settle-existing", alternativeCapabilities:["finance.asset-recognition"]},tx=>nativeAssets(tx,Boolean(tx)).activateAsset(actor, id, input, key)); }
export async function depreciateAsset(actor: WorkContext, id: string, input: z.infer<typeof assetDepreciationSchema>, key: string) { return withFinancePurchasedCommand(actor,{key,operation:"finance.asset.depreciate",purpose:"settle-existing"},tx=>nativeAssets(tx,Boolean(tx)).depreciateAsset(actor, id, input, key)); }
export async function prepareAssetDisposal(actor: WorkContext, id: string, input: z.infer<typeof assetDisposalSchema>, key: string) { return withFinancePurchasedCommand(actor,{key,operation:"finance.asset.disposal.prepare",purpose:"settle-existing", alternativeCapabilities:["finance.asset-disposal"]},tx=>nativeAssets(tx,Boolean(tx)).prepareAssetDisposal(actor, id, input, key)); }
export async function decideAssetDisposal(actor: WorkContext, id: string, action: "post" | "cancel", input: z.infer<typeof assetDecisionSchema>, key: string) { return withFinancePurchasedCommand(actor,{key,operation:`finance.asset.disposal.${action}`,purpose:"settle-existing", alternativeCapabilities:["finance.asset-disposal"]},tx=>nativeAssets(tx,Boolean(tx)).decideAssetDisposal(actor, id, action, input, key)); }
function nativeAssets(provided?:SqlDatabase, providedOwned=false) {
    let pending: Promise<SqlDatabase> | undefined, owned: SqlDatabase | undefined;
    const database = (actor: WorkContext) => owned ? Promise.resolve(owned) : provided ? Promise.resolve(provided) : pending ??= holdingResources(actor.holdingId).then(r => r.write);
    const journals = new Map<string, Awaited<ReturnType<typeof prepareJournal>>>(), moneyPlans = new Map<string, Awaited<ReturnType<typeof snapshotMoney>>>(), policies = new Map<string, Awaited<ReturnType<typeof import("@erpx/finance-server/public/finance-asset-policies")["prepareAssetPolicyDisposal"]>>>();
    let decisionSteps: SqlStatement[] = [];
    return createAssets({ error: (...args) => new ApiError(...args), permission: requirePermission, now: Date.now, id: () => crypto.randomUUID(), hash: sha256, ready: async (actor) => { await database(actor); }, transaction: async <Result>(actor: WorkContext, work: () => Promise<Result>) => providedOwned ? work() : financeTransaction(await database(actor), async (tx) => { owned = tx; try {
            return await work();
        }
        finally {
            owned = undefined;
        } }), replay: async (actor, key, op, id, input) => replayCommand(await database(actor), actor, key, op, id, input),
        asset: async (actor, id) => (await database(actor)).prepare(tableByIdSql('finance_assets')).bind(id, actor.companyId).first<Asset>(),
        accountRows: async (actor, ids) => (await nativeFinanceReadAll<{ id: string; chart_id: string; category: string }>(FINANCE_RD_ASSET_ACCOUNT_ROWS, [actor.companyId, ids.cost, ids.accumulated ?? null, ids.expense ?? null], await database(actor))).results,
        secondaryChart: async (actor, chart) => !!await (await database(actor)).prepare(APPROVED_SECONDARY_CHART_RULE_SQL).bind(actor.companyId, chart).first(),
        events: async (actor, id) => (await nativeFinanceReadAll<AssetRow>(FINANCE_RD_ASSET_EVENT_LIST, [id], await database(actor))).results,
        depreciations: async (actor, id) => (await (await database(actor)).prepare(ASSET_DEPRECIATIONS_SQL).bind(id).all()).results,
        disposals: async (actor, id) => (await nativeFinanceReadAll<AssetRow>(FINANCE_RD_ASSET_DISPOSAL_LIST, [id], await database(actor))).results,
        page: async (actor) => (await (await database(actor)).prepare(financeReferenceListSql('finance_assets','company_id=?','asset_number,id')).bind(actor.companyId).all()).results,
        options: async (actor) => { const write = await database(actor), [accounts, periods, dimensions, dimensionValues] = await Promise.all([write.prepare(`SELECT a.id,a.chart_id,a.code,a.name,a.category,a.status,a.currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND c.status='active' AND ${APPROVED_SECONDARY_CHART_CORRELATED_GUARD} ORDER BY a.code,a.id`).bind(actor.companyId).all(), write.prepare(companyIdRowsSql('id,name,start_date,end_date,state','finance_periods',' ORDER BY end_date DESC,id')).bind(actor.companyId).all(), write.prepare(DIMENSION_DEFINITIONS_SQL).bind(actor.companyId).all(), nativeFinanceReadAll(FINANCE_RD_ASSET_DIMENSION_VALUES, [actor.companyId], write)]); return { accounts: accounts.results as AssetRow[], periods: periods.results as AssetRow[], dimensions: dimensions.results as AssetRow[], dimensionValues: dimensionValues.results as AssetRow[] }; },
        reviewedPolicy: async (actor, id) => !!await nativeFinanceReadFirst(FINANCE_RD_ASSET_REVIEWED_POLICY, [id], await database(actor)),
        pendingDisposal: async (actor, id) => !!await (await database(actor)).prepare(ASSET_DRAFT_DISPOSAL_SQL).bind(id).first(),
        depreciationHistory: async (actor, id) => (await nativeFinanceReadAll<{ ordinal: number; amount_minor: number }>(FINANCE_RD_ASSET_DEPRECIATION_HISTORY, [id], await database(actor))).results,
        latestDepreciation: async (actor, id) => await nativeFinanceReadScalarFirst<string | null>(FINANCE_RD_ASSET_LATEST_DEPRECIATION, [id], await database(actor), 'date') ?? null,
        disposalAccounts: async (actor, chart, input) => (await (await database(actor)).prepare(companyIdRowsSql('id,category','finance_accounts'," AND chart_id=? AND status='active' AND id IN (?,?,?)")).bind(actor.companyId, chart, input.proceedsAccountId ?? null, input.gainAccountId, input.lossAccountId).all<{
            id: string;
            category: string;
        }>()).results,
        disposal: async (actor, id) => (await database(actor)).prepare(tableByIdSql('finance_asset_disposals')).bind(id, actor.companyId).first<Disposal>(),
        retainedPolicyHash: async (actor, id) => await nativeFinanceReadScalarFirst<string | null>(FINANCE_RD_ASSET_RETAINED_POLICY_HASH, [id], await database(actor), 'policy_source_hash') ?? null,
        preparePolicyDisposal: async (actor, assetId, input, key, status) => { const plan = await (await import("@erpx/finance-server/public/finance-asset-policies")).prepareAssetPolicyDisposal(await database(actor), actor, assetId, input, key, status); policies.set(input.id, plan); return { hash: plan.hash, dimensions: plan.dimensions, journalIds: plan.journalIds }; },
        prepareJournal: async (actor, input, key) => { const plan = await prepareJournal(await database(actor), actor, input, key, "posted"); journals.set(plan.result.id, plan); return { result: { id: plan.result.id } }; },
        prepareMoney: async (actor, input) => { moneyPlans.set(input.amountKind, await snapshotMoney(await database(actor), actor, input)); },
        prepareDecision: async (actor, id, key, asset, disposal) => { const write = await database(actor); decisionSteps = [...assetGuards(write, actor, key, asset), write.prepare("SELECT id FROM finance_asset_disposals WHERE id=? FOR UPDATE").bind(id), assertion(write, key, "disposal-version", idCompanyStatusVersionGuard("finance_asset_disposals", "draft"), [id, actor.companyId, disposal.version])]; },
        commitCreate: async ({ actor, input, key, id, amount, now, result }) => {
            const write = await database(actor);
            const money = moneyPlans.get("cost")!;
            return executeCommand(write, actor, key, "finance.asset.create", input, id, 1, result, [
                await nativeFinanceAssets(write, actor.companyId).assetInsert([id, actor.companyId, input.assetNumber, input.name, input.accountId, input.depreciationAccountId ?? null, input.depreciationExpenseAccountId ?? null, input.currency, amount.cost, amount.residual, input.usefulLifeMonths, input.inServiceDate, actor.userId, now, now]),
                money.statement, await event(write, actor, key, id, 1, "created", input, now),
            ]);
        },
        commitEdit: async ({ actor, input, key, id, asset, amount, next, now, result }) => {
            const write = await database(actor);
            const money = moneyPlans.get("cost")!;
            return executeCommand(write, actor, key, "finance.asset.edit", input, id, next, result, [...assetGuards(write, actor, key, asset),
                await nativeFinanceAssets(write, actor.companyId).assetUpdate([input.assetNumber, input.name, input.accountId, input.depreciationAccountId ?? null, input.depreciationExpenseAccountId ?? null, input.currency, amount.cost, amount.residual, input.usefulLifeMonths, input.inServiceDate, next, now, id]),
                money.statement, await event(write, actor, key, id, next, "edited", input, now),
            ]);
        },
        commitCancel: async ({ actor, input, key, id, asset, now, result }) => {
            const write = await database(actor);
            return nativeFinanceCommit(write, actor, key, "finance.asset.cancel", input, id, result.version, result, 'collab_asset_cancel', [result.version, now, id, `asset-event-${key}`, id, actor.companyId, "cancelled", result.version, key, JSON.stringify(input), actor.userId, now], assetGuards(write, actor, key, asset));
        },
        commitActivate: async ({ actor, input, key, id, asset, next, now, result, journalId, decisionId, decisionHash }) => {
            const write = await database(actor);
            const journal = journals.get(journalId)!;
            return executeCommand(write, actor, key, "finance.asset.activate", input, id, next, result, [...assetGuards(write, actor, key, asset), ...journal.steps, await nativeFinanceAssets(write, actor.companyId).assetActivate([journal.result.id, actor.userId, next, now, id]), await event(write, actor, key, id, next, "activated", { ...input, journalId: journal.result.id }, now), financeOwnerDecisionEffects(write).appendReviewedDecision({id:decisionId,commandId:key,recordId:id,action:"activate",actorId:actor.userId,assignmentId:actor.assignmentId,reviewedVersion:asset.version,inputDigest:decisionHash,createdAt:now})]);
        },
        commitDepreciation: async ({ actor, input, key, id, asset, next, index, amount, target, now, result, journalId }) => {
            const write = await database(actor);
            const journal = journals.get(journalId)!, money = moneyPlans.get("depreciation")!;
            return executeCommand(write, actor, key, "finance.asset.depreciate", input, id, next, result, [...assetGuards(write, actor, key, asset), assertion(write, key, "asset-policy-owner", "NOT EXISTS(SELECT 1 FROM finance_asset_policy_editions WHERE asset_id=? AND status IN ('active','superseded'))", [id]), assertion(write, key, "asset-disposal", "NOT EXISTS(SELECT 1 FROM finance_asset_disposals WHERE asset_id=? AND status='draft')", [id]), ...journal.steps, money.statement, await nativeFinanceAssets(write, actor.companyId).depreciationInsert([`asset-depreciation-${key}`, id, actor.companyId, input.entryDate.slice(0, 7), index + 1, input.periodId, input.entryDate, amount, journal.result.id, next, key, now]), await nativeFinanceAssets(write, actor.companyId).depreciationUpdate([Number(target), next, now, id]), await event(write, actor, key, id, next, "depreciated", { ...input, amountMinor: amount, journalId: journal.result.id }, now)]);
        },
        commitPrepareDisposal: async ({ actor, input, key, id, asset, disposalId, amount, now, result, policy }) => {
            const write = await database(actor);
            return nativeFinanceCommit(write, actor, key, "finance.asset.disposal.prepare", input, disposalId, 1, result, 'collab_asset_disposal_prepare', [disposalId, id, actor.companyId, asset.version, input.periodId, input.entryDate, amount, input.proceedsAccountId ?? null, input.gainAccountId, input.lossAccountId, input.evidenceRef, actor.userId, now, now, policy.hash, `asset-event-${key}`, id, actor.companyId, "disposal_prepared", asset.version, key, JSON.stringify({ ...input, disposalId }), actor.userId, now], assetGuards(write, actor, key, asset));
        },
        commitDisposal: async ({ actor, id, action, input, key, operation, disposal, asset, journalId, secondaryJournalIds, now, result, decisionId, decisionHash }) => {
            const write = await database(actor), steps = decisionSteps;
            if (action === "post") {
                const journal = journals.get(journalId!)!, policy = policies.get(id)!, money = moneyPlans.get("proceeds")!;
                steps.push(...journal.steps, ...policy.steps, money.statement, await nativeFinanceAssets(write, actor.companyId).disposalRetire([now, asset.id]));
            }
            steps.push(await nativeFinanceAssets(write, actor.companyId).disposalDecision([result.status, journalId, actor.userId, result.version, now, id]), await event(write, actor, key, asset.id, result.assetVersion, action === "post" ? "disposed" : "disposal_cancelled", { ...input, disposalId: id, journalId, secondaryJournalIds }, now), financeOwnerDecisionEffects(write).appendReviewedDecision({id:decisionId,commandId:key,recordId:id,action:action,actorId:actor.userId,assignmentId:actor.assignmentId,reviewedVersion:disposal.version,inputDigest:decisionHash,createdAt:now}));
            return executeCommand(write, actor, key, operation, input, id, result.version, result, steps);
        }
    });
}

import {withAssetsFinancialCommand} from '@erpx/finance-server/adapters/assets-financial-unit';
import {assetsFinancialCreateSchema,assetsFinancialEditSchema,assetsFinancialRecognitionSchema,assetsFinancialDecisionSchema,assetsFinancialDisposalSchema,assetsFinancialResultSchema} from '@erpx/finance-server/domain/assets-financial-workflow';
/** Closed Assets continuation, using the original application in this exact
 * owned Holding transaction. There is no public database/policy selector. */
export async function createAssetsFinancialAsset(actor:WorkContext,raw:unknown,key:string){const input=assetsFinancialCreateSchema.parse(raw);return withAssetsFinancialCommand(actor,{key,operation:'finance.asset.create',assetId:`asset-${key}`},async tx=>assetsFinancialResultSchema.parse(await nativeAssets(tx,true).createAsset(actor,input,key)));}
export async function editAssetsFinancialAsset(actor:WorkContext,id:string,raw:unknown,key:string){const input=assetsFinancialEditSchema.parse(raw);return withAssetsFinancialCommand(actor,{key,operation:'finance.asset.edit',assetId:id},async tx=>assetsFinancialResultSchema.parse(await nativeAssets(tx,true).editAsset(actor,id,input,key)));}
export async function cancelAssetsFinancialAsset(actor:WorkContext,id:string,raw:unknown,key:string){const input=assetsFinancialDecisionSchema.parse(raw);return withAssetsFinancialCommand(actor,{key,operation:'finance.asset.cancel',assetId:id},async tx=>assetsFinancialResultSchema.parse(await nativeAssets(tx,true).cancelDraftAsset(actor,id,input,key)));}
export async function recognizeAssetsFinancialAsset(actor:WorkContext,id:string,raw:unknown,key:string){const input=assetsFinancialRecognitionSchema.parse(raw);return withAssetsFinancialCommand(actor,{key,operation:'finance.asset.activate',assetId:id},async tx=>assetsFinancialResultSchema.parse(await nativeAssets(tx,true).activateAsset(actor,id,input,key)));}
export async function prepareAssetsFinancialDisposal(actor:WorkContext,id:string,raw:unknown,key:string){const input=assetsFinancialDisposalSchema.parse(raw);return withAssetsFinancialCommand(actor,{key,operation:'finance.asset.disposal.prepare',assetId:id},async tx=>assetsFinancialResultSchema.parse(await nativeAssets(tx,true).prepareAssetDisposal(actor,id,input,key)));}
export async function decideAssetsFinancialDisposal(actor:WorkContext,id:string,action:'post'|'cancel',raw:unknown,key:string){const input=assetsFinancialDecisionSchema.parse(raw);return withAssetsFinancialCommand(actor,{key,operation:action==='post'?'finance.asset.disposal.post':'finance.asset.disposal.cancel',disposalId:id},async tx=>assetsFinancialResultSchema.parse(await nativeAssets(tx,true).decideAssetDisposal(actor,id,action,input,key)));}
/** Owner-local read composition only; raw rows never cross the named DTO. */
export async function readAssetsFinancialInTransaction(database:SqlDatabase,actor:WorkContext,id?:string){const app=nativeAssets(database,true),[assets,detail,options]=await Promise.all([id?Promise.resolve([]):app.assetPage(actor),id?app.assetDetail(actor,id):Promise.resolve(null),app.assetOptions(actor)]);return {assets,detail,options};}
