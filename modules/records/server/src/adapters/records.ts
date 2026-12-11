import {withExpenseWorkspaceRecordRead} from '@erpx/people-payroll-server/public/record-purchases';
import {requireWorkWorkspaceRecordRead} from "@erpx/operations-server/public/record-purchases";
import {benefitSourceReadScope,requireBenefitWorkspaceRecordRead} from "@erpx/benefits-server/public/record-purchases";
import {workforceSourceReadScope,requireWorkforceWorkspaceRecordRead} from "@erpx/people-payroll-server/public/workforce-record-purchases";
import {followupSourceReadScope,requireFollowupWorkspaceRecordRead} from "@erpx/sales-server/public/followup-purchases";
import {crmSourceReadScope,requireCRMWorkspaceRecordRead} from "@erpx/crm-server/public/record-purchases";
import {marketingSourceReadScope,requireMarketingWorkspaceRecordRead} from "@erpx/marketing-server/public/record-purchases";
import {legalSourceReadScope,requireLegalWorkspaceRecordRead} from "@erpx/legal-server/public/record-purchases";
import {talentPackageEnforcementMode,readPurchasedAccesses,checkPurchasedCapability,manufacturingPackageEnforcementMode,readPurchasedAccess} from "@erpx/commercial-server/public/purchase-command-boundary";
import {nativeManufacturingReadFirst,MANUFACTURING_RD_NATIVE_PRODUCTION_PROBE,MANUFACTURING_RD_PURCHASE_WORKSPACE_RECORD} from "@erpx/manufacturing-server/adapters/native-manufacturing-read";
import {requireManufacturingPurchasedRead,type ManufacturingPurchaseTarget} from "@erpx/manufacturing-server/adapters/purchases";
import {landedCostSourceReadScope,requireLandedCostWorkspaceRecordRead} from "@erpx/inventory-server/public/landed-cost-record-purchases";
import {assetSourceReadScope,requireAssetWorkspaceRecordRead} from "@erpx/assets-server/public/record-purchases";
import {learningSourceReadScope,requireLearningWorkspaceRecordRead} from "@erpx/learning-server/public/record-purchases";
import {qualitySourceReadScope,requireQualityWorkspaceRecordRead} from "@erpx/quality-server/public/record-purchases";
import {projectSourceReadScope,requireProjectWorkspaceRecordRead} from "@erpx/projects-server/public/record-purchases";
import {transferSourceReadScope,requireTransferWorkspaceRecordRead} from "@erpx/inventory-server/public/transfer-record-purchases";
import {procurementSourceReadScope,requireProcurementWorkspaceRecordRead} from "@erpx/procurement-server/public/record-purchases";
import {countSourceReadScope,requireCountWorkspaceRecordRead} from "@erpx/inventory-server/public/count-record-purchases";
import {peopleSourceReadScope,requirePeopleWorkspaceRecordRead,payrollSourceReadScope,requirePayrollWorkspaceRecordRead} from "@erpx/people-payroll-server/public/record-purchases";
import {commerceSourceReadScope,requireCommerceWorkspaceRecordRead} from "@erpx/commerce-server/public/record-purchases";
import {requireFinanceWorkspaceHistory,financeWorkspaceSearchScope} from "@erpx/finance-server/public/document-purchases";
import { RecordsIdentityAccessOwnedFacts } from '@erpx/identity-access-server/public/records-records-owned-facts';
function scopeSql(actor: Pick<WorkContext, 'companyId' | 'branchId' | 'departmentId'>) {
    if (actor.departmentId)
        return { sql: "company_id=? AND department_id=?", args: [actor.companyId, actor.departmentId] };
    if (actor.branchId)
        return { sql: "company_id=? AND branch_id=?", args: [actor.companyId, actor.branchId] };
    return { sql: "company_id=?", args: [actor.companyId] };
}
import { hasModuleAccess } from "@erpx/platform-catalogue/module-access";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
const talentCaps = ["recruit.positions", "recruit.candidates", "recruit.applications", "recruit.offers"] as const;
/** Mode-preserving Records-surface Talent scope: disabled/shadow answers stay
 * caller-side (shadow keeps the purchased-access telemetry read); enforced
 * delegates the fragment to the Rust plan route. Mirrors the retired
 * Talent records-surface scope exactly. */
async function talentScope(database: SqlDatabase, actor: WorkContext) {
    const mode = await talentPackageEnforcementMode();
    if (mode !== "enforced") { if (mode === "shadow") await readPurchasedAccesses(database, mode, actor.companyId, talentCaps); return { where: "TRUE", args: [] as (string | number | null)[] }; }
    const permitted = hasModuleAccess(actor.modules, "talent") && hasPermission(actor, "records.read") && hasPermission(actor, "records.review");
    return nativeRecordsTalentSourceFragment(permitted ? RECORDS_FRAG_TALENT_SOURCE_RECORDS : RECORDS_FRAG_TALENT_SOURCE_RECORDS_UNPERMITTED, [actor.companyId, actor.branchId, actor.departmentId, actor.assignmentId, actor.userId, actor.role, actor.assignmentId, actor.userId, actor.role], actor.companyId);
}
/** In-file Talent point-read require: mode gating and the history purchase
 * check stay caller-side via the commercial boundary; both point reads
 * delegate to the Rust plan route. Mirrors the retired Talent require. */
async function requireTalentWorkspaceRecordRead(database: SqlDatabase, actor: WorkContext, moduleId: string, id: string) {
    const mode = await talentPackageEnforcementMode();
    if (mode === "disabled" || moduleId !== "talent") return;
    const native = await nativeRecordsReadFirst<{ capability: string; company_id: string }>(RECORDS_RD_TALENT_WORKSPACE_RECORD_SOURCE, [id], actor.companyId, database);
    if (!native) return;
    const permitted = hasModuleAccess(actor.modules, "talent") && hasPermission(actor, "records.read") && hasPermission(actor, "records.review");
    if (!await nativeRecordsReadFirst(permitted ? RECORDS_RD_TALENT_WORKSPACE_RECORD_READ : RECORDS_RD_TALENT_WORKSPACE_RECORD_READ_UNPERMITTED, [id, actor.companyId, actor.branchId, actor.departmentId, actor.assignmentId, actor.userId, actor.role, actor.assignmentId, actor.userId, actor.role], actor.companyId, database)) throw new NativeApiError(404, "TALENT_SOURCE_NOT_FOUND", "The actual Recruitment source is unavailable in this workspace.");
    await checkPurchasedCapability(database, mode, { companyId: actor.companyId, capability: native.capability, purpose: "history" });
}
/** Mode-preserving Records-surface Manufacturing scope: disabled/shadow answers stay
 * caller-side (shadow keeps the purchased-access telemetry read); enforced
 * delegates the fragment to the Rust plan route. Mirrors the retired
 * Manufacturing records-surface scope exactly (8 enforced binds). */
async function manufacturingScope(database: SqlDatabase, actor: WorkContext) {
    const mode = await manufacturingPackageEnforcementMode();
    if (mode !== "enforced") { if (mode === "shadow") await readPurchasedAccess(database, mode, { companyId: actor.companyId, capability: "manufacturing.execution" }); return { where: "TRUE", args: [] as (string | number | null)[] }; }
    return nativeRecordsManufacturingSourceFragment(RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS, [actor.departmentId, actor.branchId, actor.branchId, actor.assignmentId, actor.userId, actor.role, actor.assignmentId, JSON.stringify(actor.modules)], actor.companyId);
}
/** In-file Manufacturing point-read require: mode gating stays caller-side
 * via the commercial boundary; both point reads delegate to the Manufacturing
 * native RD plans. Mirrors the retired Manufacturing require exactly. */
async function requireManufacturingWorkspaceRecordRead(database: SqlDatabase, actor: WorkContext, _moduleId: string, id: string) {
    if (await manufacturingPackageEnforcementMode() === "disabled") return;
    const row = await nativeManufacturingReadFirst<{ kind: ManufacturingPurchaseTarget["kind"]; module_id: "planning" | "manufacturing" }>(MANUFACTURING_RD_PURCHASE_WORKSPACE_RECORD, { id, companyId: actor.companyId }, database);
    if (row) await requireManufacturingPurchasedRead(database, actor, { target: { kind: row.kind, id }, module: row.module_id });
    else if (await nativeManufacturingReadFirst(MANUFACTURING_RD_NATIVE_PRODUCTION_PROBE, { id }, database)) throw new NativeApiError(404, "PRODUCTION_SOURCE_NOT_FOUND", "The original production source is unavailable in this workspace.");
}
/** Records-surface Field partition scope: the fragment delegates to the
 * Rust plan route (partition wrapper around the owner-fixed scope probe,
 * no binds), exactly as the retired Field `serviceSourceReadScope`
 * rendered it. Database and surface stay ignored by the retained
 * semantics; the plan route resolves the holding from the company. */
async function fieldServiceSourceReadScope(_database: SqlDatabase, actor: WorkContext, _surface: "records") {
    void _database; void _surface;
    return nativeRecordsFieldServiceSourceFragment(RECORDS_FRAG_FIELD_SERVICE_SOURCE_RECORDS, [], actor.companyId);
}
/** In-file Field point-read require: a `field_service` module fails closed
 * without executing the probe (retained short-circuit); any other module
 * executes the fixed workspace-record probe once through the Rust plan
 * route and fails closed on a cross-module match. Mirrors the retired
 * Field `requireServiceWorkspaceRecordRead` exactly. */
async function requireFieldServiceWorkspaceRecordRead(database: SqlDatabase, actor: WorkContext, moduleId: string, id: string) {
    if (moduleId === "field_service")
        throw new NativeApiError(503, "FIELD_RECORD_SOURCE_NATIVE_UNIT_REQUIRED", "This Field document requires the native Records transaction.");
    if (await nativeRecordsReadFirst(RECORDS_RD_FIELD_WORKSPACE_RECORD_PROBE, [id], actor.companyId, database))
        throw new NativeApiError(503, "FIELD_RECORD_SOURCE_NATIVE_UNIT_REQUIRED", "This Field document requires the native Records transaction.");
}
import type { RecordScopeSelection } from "@erpx/records-server/domain/records";
import { readListPage } from "@erpx/work-projection-server/public/list-page";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import "server-only";
import { runtimeEnv } from "../../../../../platform/runtime/server/src/public/runtime";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources as nativeHoldingResources } from '../../../../../platform/runtime/server/src/public/runtime';
import { policyRead as nativePolicyRead, policyNow as nativePolicyNow } from '@erpx/identity-access-server/public/iam-read-snapshot';
import { ApiError as NativeApiError } from '@erpx/platform-runtime-server/public/http';
import { createNativeRecordContextClient, nativeRecordContextConfiguration, nativeRecordContextFailure } from '../public/native-record-context';
import { projectionColumnHeadSql } from './read-tail-r32-sql';
import { type RecordRow } from '@erpx/records-server/domain/records';
import { createRecordsApplication, type RecordsRepository } from '@erpx/records-server/application/records';
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { RecordsIdentityAccessFacts } from '@erpx/identity-access-server/public/records-records-facts';
import { nativeRecordsFragmentReadAll, nativeRecordsReadFirst, nativeRecordsTalentSourceFragment, nativeRecordsManufacturingSourceFragment, nativeRecordsFieldServiceSourceFragment, RECORDS_FRAG_TALENT_SOURCE_RECORDS, RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS, RECORDS_FRAG_FIELD_SERVICE_SOURCE_RECORDS, RECORDS_RD_FIELD_WORKSPACE_RECORD_PROBE, RECORDS_FRAG_TALENT_SOURCE_RECORDS_UNPERMITTED, RECORDS_RD_TALENT_WORKSPACE_RECORD_SOURCE, RECORDS_RD_TALENT_WORKSPACE_RECORD_READ, RECORDS_RD_TALENT_WORKSPACE_RECORD_READ_UNPERMITTED, RECORDS_RD_WORKSPACE_LIST_BRANCH, RECORDS_RD_WORKSPACE_LIST_COMPANY, RECORDS_RD_WORKSPACE_LIST_DEPARTMENT, RECORDS_RD_WORKSPACE_RECORD_BRANCH, RECORDS_RD_WORKSPACE_RECORD_COMPANY, RECORDS_RD_WORKSPACE_RECORD_DEPARTMENT, RECORDS_RD_WORKSPACE_SEARCH_CLOCK_BRANCH, RECORDS_RD_WORKSPACE_SEARCH_CLOCK_COMPANY, RECORDS_RD_WORKSPACE_SEARCH_CLOCK_DEPARTMENT, RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_BRANCH, RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_COMPANY, RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_DEPARTMENT } from './native-records-read';
export type { RecordField } from '@erpx/records-server/domain/records';
export type { WorkspaceRecord } from '@erpx/records-server/domain/records';
// Shared owner-local workspace-record projection for list/get/page reads. The
// spaced read head now renders through the r32 renderer; the columns argument
// carries the original newline/indent so all three callers keep byte-identical SQL.
const recordRowColumns = 'module_id,id,section_id,title,description,status,fields_json,version,created_by,updated_at';
export const recordRowSelectSql = (suffix: string) =>
    projectionColumnHeadSql(`${recordRowColumns}\n   `, 'workspace_records', suffix);
export const recordRowPageSql = (suffix: string) =>
    projectionColumnHeadSql(`${recordRowColumns},updated_at::text page_key`, 'workspace_records', suffix);
function application(provided?: SqlDatabase,actor?:WorkContext) {
    let database = provided!;
    let control: SqlDatabase;
    const repository: RecordsRepository = { async readListRecordsResult(moduleId: string, sectionId: string, args: string[], selection: RecordScopeSelection) {
            return withExpenseWorkspaceRecordRead(database,actor,async database=>{
            if(moduleId==="finance"&&actor)await requireFinanceWorkspaceHistory(database,actor);
            const basePeople=actor?await peopleSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},commerce=actor?await commerceSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},payroll=actor?await payrollSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},count=actor?await countSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},procurement=actor?await procurementSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},transfer=actor?await transferSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},projects=actor?await projectSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},quality=actor?await qualitySourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},learning=actor?await learningSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},assets=actor?await assetSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},landedCost=actor?await landedCostSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},manufacturing=actor?await manufacturingScope(database,actor):{where:"TRUE",args:[]},talent=actor?await talentScope(database,actor):{where:"TRUE",args:[]},legal=actor?await legalSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},crm=actor?await crmSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},marketing=actor?await marketingSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},followups=actor?await followupSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},workforce=actor?await workforceSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},benefits=actor?await benefitSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},fieldService=actor?await fieldServiceSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]};
            const frags=[commerce,payroll,basePeople,count,procurement,transfer,projects,quality,learning,assets,landedCost,manufacturing,talent,legal,crm,marketing,followups,workforce,benefits,fieldService],fragment=frags.map(f=>f.where).join(' AND ');
            const kind=selection.departmentId?RECORDS_RD_WORKSPACE_LIST_DEPARTMENT:selection.branchId?RECORDS_RD_WORKSPACE_LIST_BRANCH:RECORDS_RD_WORKSPACE_LIST_COMPANY;return nativeRecordsFragmentReadAll<RecordRow>(kind,[moduleId,sectionId,...args,...frags.flatMap(f=>f.args)],fragment,selection.companyId,database);

            });
        },
        async readGetRecordRow(moduleId: string, id: string, args: string[], selection: RecordScopeSelection) {
            if(moduleId==="finance"&&actor)await requireFinanceWorkspaceHistory(database,actor);
            if(actor){await requireCommerceWorkspaceRecordRead(database,actor,moduleId,id);await requirePayrollWorkspaceRecordRead(database,actor,moduleId,id);await requirePeopleWorkspaceRecordRead(database,actor,moduleId,id);await requireCountWorkspaceRecordRead(database,actor,moduleId,id);await requireProcurementWorkspaceRecordRead(database,actor,moduleId,id);await requireTransferWorkspaceRecordRead(database,actor,moduleId,id);await requireProjectWorkspaceRecordRead(database,actor,moduleId,id);await requireQualityWorkspaceRecordRead(database,actor,moduleId,id);await requireLearningWorkspaceRecordRead(database,actor,moduleId,id);await requireAssetWorkspaceRecordRead(database,actor,moduleId,id);await requireLandedCostWorkspaceRecordRead(database,actor,moduleId,id);await requireManufacturingWorkspaceRecordRead(database,actor,moduleId,id);await requireTalentWorkspaceRecordRead(database,actor,moduleId,id);await requireLegalWorkspaceRecordRead(database,actor,moduleId,id);await requireCRMWorkspaceRecordRead(database,actor,moduleId,id);await requireMarketingWorkspaceRecordRead(database,actor,moduleId,id);await requireFollowupWorkspaceRecordRead(database,actor,moduleId,id);await requireWorkforceWorkspaceRecordRead(database,actor,moduleId,id);await requireBenefitWorkspaceRecordRead(database,actor,moduleId,id);await requireFieldServiceWorkspaceRecordRead(database,actor,moduleId,id);await requireWorkWorkspaceRecordRead(database,actor,moduleId,id);}
            const kind=selection.departmentId?RECORDS_RD_WORKSPACE_RECORD_DEPARTMENT:selection.branchId?RECORDS_RD_WORKSPACE_RECORD_BRANCH:RECORDS_RD_WORKSPACE_RECORD_COMPANY;
            return nativeRecordsReadFirst<RecordRow>(kind,[moduleId,id,...args],selection.companyId,database);
        },
        /** Retired: the context read family executes in the native Rust reader. */
        readRecordContextEdgesbacklinksmentionssuggestionshistory() { throw new NativeApiError(503,'NATIVE_RECORDS_UNAVAILABLE','The native Records context reader is unavailable.'); },
        /** Retired: the context read family executes in the native Rust reader. */
        readRecordContextEdgesbacklinksmentionssuggestionshistory2() { throw new NativeApiError(503,'NATIVE_RECORDS_UNAVAILABLE','The native Records context reader is unavailable.'); },
        /** Retired: the context read family executes in the native Rust reader. */
        readRecordContextEdgesbacklinksmentionssuggestionshistory3() { throw new NativeApiError(503,'NATIVE_RECORDS_UNAVAILABLE','The native Records context reader is unavailable.'); },
        /** Retired: the context read family executes in the native Rust reader. */
        readRecordContextEdgesbacklinksmentionssuggestionshistory4() { throw new NativeApiError(503,'NATIVE_RECORDS_UNAVAILABLE','The native Records context reader is unavailable.'); },
        /** Retired: the context read family executes in the native Rust reader. */
        readRecordContextEdgesbacklinksmentionssuggestionshistory5() { throw new NativeApiError(503,'NATIVE_RECORDS_UNAVAILABLE','The native Records context reader is unavailable.'); },
        async readSearchReferencesResult(args: string[], modules: string[], term: string, term2: string, selection: RecordScopeSelection, placeholders: string) {
            return withExpenseWorkspaceRecordRead(database,actor,async database=>{
            const basePeople=actor?await peopleSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},purchase=actor?await financeWorkspaceSearchScope(database,actor):{clock:"",where:"TRUE",args:[]},commerce=actor?await commerceSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},payroll=actor?await payrollSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},count=actor?await countSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},procurement=actor?await procurementSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},transfer=actor?await transferSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},projects=actor?await projectSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},quality=actor?await qualitySourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},learning=actor?await learningSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},assets=actor?await assetSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},landedCost=actor?await landedCostSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},manufacturing=actor?await manufacturingScope(database,actor):{where:"TRUE",args:[]},talent=actor?await talentScope(database,actor):{where:"TRUE",args:[]},legal=actor?await legalSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},crm=actor?await crmSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},marketing=actor?await marketingSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},followups=actor?await followupSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},workforce=actor?await workforceSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},benefits=actor?await benefitSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]},fieldService=actor?await fieldServiceSourceReadScope(database,actor,"records"):{where:"TRUE",args:[]};
            const frags=[purchase,commerce,payroll,basePeople,count,procurement,transfer,projects,quality,learning,assets,landedCost,manufacturing,talent,legal,crm,marketing,followups,workforce,benefits,fieldService],fragment=frags.map(f=>f.where).join(' AND ');
            const kind=actor?(selection.departmentId?RECORDS_RD_WORKSPACE_SEARCH_CLOCK_DEPARTMENT:selection.branchId?RECORDS_RD_WORKSPACE_SEARCH_CLOCK_BRANCH:RECORDS_RD_WORKSPACE_SEARCH_CLOCK_COMPANY):(selection.departmentId?RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_DEPARTMENT:selection.branchId?RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_BRANCH:RECORDS_RD_WORKSPACE_SEARCH_NOCLOCK_COMPANY);return nativeRecordsFragmentReadAll(kind,[...args,...frags.flatMap(f=>f.args),...modules,term,term2],fragment,selection.companyId,database,modules.length);

            });
        },
        readSearchReferencesPeople(...args) { return RecordsIdentityAccessOwnedFacts(control).readSearchReferencesPeople(...args); },
        readSearchReferencesAssignment(...args) { return RecordsIdentityAccessFacts(database).readSearchReferencesAssignment(...args); },
    };
    return createRecordsApplication<SqlStatement>({ repository, clock: { now: Date.now }, prepare: async (holding) => {
            if (!provided)
                database = (await nativeHoldingResources(holding)).write;
        }, production: process.env.NODE_ENV === 'production', batch: (effects: SqlStatement[]) => database.batch(effects), policyRead: (key, read) => nativePolicyRead(database, key, read), policyNow: nativePolicyNow, prepareControl: async () => { control = (await runtimeEnv()).CONTROL_DB; }, pageRecords: async (actor, moduleId, sectionId, query) => {
            return withExpenseWorkspaceRecordRead(database,actor,async database=>{
            if(moduleId==="finance")await requireFinanceWorkspaceHistory(database,actor);
            const scope = scopeSql(actor),basePeople=await peopleSourceReadScope(database,actor,"records"),commerce=await commerceSourceReadScope(database,actor,"records"),payroll=await payrollSourceReadScope(database,actor,"records"),count=await countSourceReadScope(database,actor,"records"),procurement=await procurementSourceReadScope(database,actor,"records"),transfer=await transferSourceReadScope(database,actor,"records"),projects=await projectSourceReadScope(database,actor,"records"),quality=await qualitySourceReadScope(database,actor,"records"),learning=await learningSourceReadScope(database,actor,"records"),assets=await assetSourceReadScope(database,actor,"records"),landedCost=await landedCostSourceReadScope(database,actor,"records"),manufacturing=await manufacturingScope(database,actor),talent=await talentScope(database,actor),legal=await legalSourceReadScope(database,actor,"records"),crm=await crmSourceReadScope(database,actor,"records"),marketing=await marketingSourceReadScope(database,actor,"records"),followups=await followupSourceReadScope(database,actor,"records"),workforce=await workforceSourceReadScope(database,actor,"records"),benefits=await benefitSourceReadScope(database,actor,"records"),fieldService=await fieldServiceSourceReadScope(database,actor,"records");
            return readListPage<RecordRow & {
                page_key: string;
            }>(database, { sql: recordRowPageSql(` WHERE archived_at IS NULL AND module_id=? AND section_id=? AND ${scope.sql} AND ${commerce.where} AND ${payroll.where} AND ${basePeople.where} AND ${count.where} AND ${procurement.where} AND ${transfer.where} AND ${projects.where} AND ${quality.where} AND ${learning.where} AND ${assets.where} AND ${landedCost.where} AND ${manufacturing.where} AND ${talent.where} AND ${legal.where} AND ${crm.where} AND ${marketing.where} AND ${followups.where} AND ${workforce.where} AND ${benefits.where} AND ${fieldService.where} AND strpos(lower(title||' '||COALESCE(description,'')),lower(?))>0`), args: [moduleId, sectionId, ...scope.args,...commerce.args,...payroll.args,...basePeople.args,...count.args,...procurement.args,...transfer.args,...projects.args,...quality.args,...learning.args,...assets.args,...landedCost.args,...manufacturing.args,...talent.args,...legal.args,...crm.args,...marketing.args,...followups.args,...workforce.args,...benefits.args,...fieldService.args, query.q ?? ''], cursor: query.cursor, descending: true, scope: [actor.companyId, actor.userId, scope, moduleId, sectionId, query.q ?? ''] });

            });
        }, readListPage: (...args) => fromNative(() => readListPage(database, ...args)), requirePermission: (actor, permission) => fromNativeSync(() => requirePermission(actor, permission)) });
}
async function fromNative<Result>(run: () => Promise<Result> | Result): Promise<Result> {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof NativeApiError)
            throw new BusinessRuleError(error.status, error.code, error.message);
        throw error;
    }
}
async function invoke<Result>(run: () => Promise<Result>) {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof BusinessRuleError)
            throw new NativeApiError(error.status, error.code, error.message);
        throw error;
    }
}
export async function listRecords(actor: WorkContext, moduleId: string, sectionId: string) { return invoke(() => application(undefined,actor).listRecords(actor, moduleId, sectionId)); }
export async function getRecord(actor: WorkContext, moduleId: string, id: string, provided?: SqlDatabase) { return invoke(() => application(provided,actor).getRecord(actor, moduleId, id)); }
/** Native context for a Records-owned workspace record. Never falls back to TS SQL. */
export async function recordContext(actor: WorkContext, moduleId: string, id: string) {
    if (!actor.authority || !actor.iam)
        throw new NativeApiError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before retrying.');
    const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
    if (raw === undefined)
        throw new NativeApiError(503, 'NATIVE_RECORD_CONTEXT_UNAVAILABLE', 'The native Records reader is unavailable.');
    try {
        const client = createNativeRecordContextClient(nativeRecordContextConfiguration(raw));
        const { headers: requestHeaders } = await import('next/headers');
        const scope = actor.scope;
        return await client.context(await requestHeaders(), {
            userId: actor.userId,
            holdingId: actor.holdingId,
            holdingSlug: actor.holdingSlug,
            companyId: actor.companyId,
            branchId: actor.branchId,
            departmentId: actor.departmentId,
            branchSlug: scope.kind === 'branch' || scope.kind === 'department' ? (scope.branchSlug ?? null) : null,
            departmentSlug: scope.kind === 'department' ? scope.departmentSlug : null,
            assignmentId: actor.assignmentId,
            role: actor.role,
            assignmentScope: actor.assignmentScope,
            modules: actor.modules,
            authority: actor.authority,
            iam: { permissions: actor.iam.permissions },
        }, { holdingSlug: actor.holdingSlug, moduleId, recordId: id });
    }
    catch (error) {
        const mapped = nativeRecordContextFailure(error);
        if (!mapped)
            throw error;
        throw new NativeApiError(mapped.status, mapped.code, mapped.message);
    }
}
export async function searchReferences(actor: WorkContext, query: string) { return invoke(() => application(undefined,actor).searchReferences(actor, query)); }
export async function recordsPage(actor: WorkContext, moduleId: string, sectionId: string, query: {
    q?: string;
    cursor?: string;
}) { return invoke(() => application(undefined,actor).recordsPage(actor, moduleId, sectionId, query)); }
function fromNativeSync<Result>(run: () => Result) {
    try {
        return run();
    }
    catch (error) {
        if (error instanceof NativeApiError)
            throw new BusinessRuleError(error.status, error.code, error.message);
        throw error;
    }
}
