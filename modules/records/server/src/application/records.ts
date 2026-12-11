import { findModule } from "@erpx/platform-catalogue/module-registry";
import type { RecordScopeSelection } from "@erpx/records-server/domain/records";
import { hasModuleAccess } from "@erpx/platform-catalogue/module-access";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { type RecordField, type WorkspaceRecord, type RecordRow } from '@erpx/records-server/domain/records';
import { BusinessRuleError, type Clock } from '@erpx/platform-shared-server/index';
export interface RecordsRepository {
    readGetRecordRow(moduleId: string, id: string, args: string[], scope: RecordScopeSelection): Promise<RecordRow | null>;
    readSearchReferencesResult(args: string[], modules: string[], term: string, term2: string, scope: RecordScopeSelection, placeholders: string): Promise<{
        results: (Record<string, unknown>)[];
    }>;
    readSearchReferencesPeople(value: string): Promise<{
        results: ({
            user_id: string;
            display_name: string;
        })[];
    }>;
    readSearchReferencesAssignment(user_id: string, now: number, now2: number): Promise<Record<string, unknown> | null>;
}
interface RecordsPorts<Effect> {
    repository: RecordsRepository;
    clock: Clock;
    prepare(holdingId: string): Promise<void>;
    production: boolean;
    batch(effects: Effect[]): Promise<unknown>;
    policyRead<Result>(key: string, read: () => Promise<Result>): Promise<Result>;
    policyNow(): number;
    prepareControl(): Promise<void>;
    requirePermission(actor: WorkContext, permission: string): WorkContext;
}
export function createRecordsApplication<Effect>(ports: RecordsPorts<Effect>) {
    const r = ports.repository;
    function assertModule(actor: WorkContext, moduleId: string) {
        if (!findModule(moduleId))
            throw new BusinessRuleError(404, "NOT_FOUND", "Module not found.");
        ports.requirePermission(actor, "records.read");
        if (!hasModuleAccess(actor.modules, moduleId))
            throw new BusinessRuleError(403, "MODULE_FORBIDDEN", "Change to a role with access to this module.");
    }
    function selectedScope(actor: WorkContext) { return { companyId: actor.companyId, branchId: actor.branchId, departmentId: actor.departmentId, args: actor.departmentId ? [actor.companyId, actor.departmentId] : actor.branchId ? [actor.companyId, actor.branchId] : [actor.companyId] }; }
    function mapRecord(row: RecordRow): WorkspaceRecord {
        return { moduleId: row.module_id, id: row.id, sectionId: row.section_id, title: row.title,
            description: row.description, status: row.status, fields: JSON.parse(row.fields_json) as RecordField[],
            version: row.version, createdBy: row.created_by, updatedAt: row.updated_at };
    }
    async function getRecord(actor: WorkContext, moduleId: string, id: string) {
        assertModule(actor, moduleId);
        await ports.prepare(actor.holdingId);
        const scope = selectedScope(actor);
        const row = await r.readGetRecordRow(moduleId, id, scope.args, scope);
        if (!row)
            throw new BusinessRuleError(404, "NOT_FOUND", "Record not found in this workspace.");
        return mapRecord(row);
    }
    async function searchReferences(actor: WorkContext, query: string) {
        await ports.prepare(actor.holdingId);
        const scope = selectedScope(actor);
        const modules = actor.modules.filter((id) => findModule(id));
        if (!modules.length)
            return [];
        const placeholders = modules.map(() => "?").join(",");
        const term = `%${query.replace(/^@/, "")}%`;
        const result = await r.readSearchReferencesResult(scope.args, modules, term, term, scope, placeholders);
        await ports.prepareControl();
        const needle = query.replace(/^@(?:user\/)?/, "").toLowerCase();
        const people = await r.readSearchReferencesPeople(`%${needle}%`);
        const eligiblePeople = [];
        for (const person of people.results) {
            const assignment = await r.readSearchReferencesAssignment(person.user_id, ports.clock.now(), ports.clock.now());
            if (assignment)
                eligiblePeople.push({ kind: "person", target_id: person.user_id, label: person.display_name });
        }
        return [...result.results.map(item => ({ kind: "record", ...item })), ...eligiblePeople].slice(0, 12);
    }
    return { getRecord, searchReferences };
}
