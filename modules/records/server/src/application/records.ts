import { findModule } from "@erpx/platform-catalogue/module-registry";
import type { RecordScopeSelection } from "@erpx/records-server/domain/records";
import { hasModuleAccess } from "@erpx/platform-catalogue/module-access";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { readListPage } from "@erpx/work-projection-server/public/list-page";
import { type RecordField, type WorkspaceRecord, type RecordRow } from '@erpx/records-server/domain/records';
import { BusinessRuleError, type Clock } from '@erpx/platform-shared-server/index';
type Tail<Value extends unknown[]> = Value extends [
    unknown,
    ...infer Rest
] ? Rest : never;
type PortResult<Value, Effect> = Value extends Promise<infer Result> ? Promise<PortResult<Result, Effect>> : Value extends {
    bind(...args: never[]): unknown;
    run(): unknown;
} ? Effect : Value extends (...args: infer Args) => infer Result ? (...args: Args) => PortResult<Result, Effect> : Value extends readonly unknown[] ? {
    [Index in keyof Value]: PortResult<Value[Index], Effect>;
} : Value extends object ? {
    [Key in keyof Value]: PortResult<Value[Key], Effect>;
} : Value;
export interface RecordsRepository {
    readListRecordsResult(moduleId: string, sectionId: string, args: string[], scope: RecordScopeSelection): Promise<{
        results: (RecordRow)[];
    }>;
    readGetRecordRow(moduleId: string, id: string, args: string[], scope: RecordScopeSelection): Promise<RecordRow | null>;
    readRecordContextEdgesbacklinksmentionssuggestionshistory(moduleId: string, id: string): Promise<{
        results: ({
            target_module: string;
            target_id: string;
            kind: string;
            ordinal: number;
        })[];
    }>;
    readRecordContextEdgesbacklinksmentionssuggestionshistory2(moduleId: string, id: string): Promise<{
        results: ({
            host_module: string;
            host_id: string;
            kind: string;
        })[];
    }>;
    readRecordContextEdgesbacklinksmentionssuggestionshistory3(moduleId: string, id: string): Promise<{
        results: (Record<string, unknown>)[];
    }>;
    readRecordContextEdgesbacklinksmentionssuggestionshistory4(moduleId: string, id: string): Promise<{
        results: (Record<string, unknown>)[];
    }>;
    readRecordContextEdgesbacklinksmentionssuggestionshistory5(moduleId: string, id: string): Promise<{
        results: (Record<string, unknown>)[];
    }>;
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
export interface RecordsPorts<Effect> {
    repository: RecordsRepository;
    clock: Clock;
    prepare(holdingId: string): Promise<void>;
    production: boolean;
    batch(effects: Effect[]): Promise<unknown>;
    policyRead<Result>(key: string, read: () => Promise<Result>): Promise<Result>;
    policyNow(): number;
    prepareControl(): Promise<void>;
    pageRecords(actor: WorkContext, moduleId: string, sectionId: string, query: {
        q?: string;
        cursor?: string;
    }): ReturnType<typeof readListPage<RecordRow & {
        page_key: string;
    }>>;
    readListPage(...args: Tail<Parameters<typeof readListPage>>): PortResult<ReturnType<typeof readListPage>, Effect>;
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
    async function listRecords(actor: WorkContext, moduleId: string, sectionId: string) {
        assertModule(actor, moduleId);
        await ports.prepare(actor.holdingId);
        const scope = selectedScope(actor);
        const result = await r.readListRecordsResult(moduleId, sectionId, scope.args, scope);
        return result.results.map(mapRecord);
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
    async function recordContext(actor: WorkContext, moduleId: string, id: string) {
        const record = await getRecord(actor, moduleId, id);
        await ports.prepare(actor.holdingId);
        const [edges, backlinks, mentions, suggestions, history] = await Promise.all([
            r.readRecordContextEdgesbacklinksmentionssuggestionshistory(moduleId, id),
            r.readRecordContextEdgesbacklinksmentionssuggestionshistory2(moduleId, id),
            r.readRecordContextEdgesbacklinksmentionssuggestionshistory3(moduleId, id),
            r.readRecordContextEdgesbacklinksmentionssuggestionshistory4(moduleId, id),
            r.readRecordContextEdgesbacklinksmentionssuggestionshistory5(moduleId, id),
        ]);
        const references = await Promise.all(edges.results.map(async (edge) => {
            try {
                const target = await getRecord(actor, edge.target_module, edge.target_id);
                return { ...edge, title: target.title, version: target.version, access: "available" };
            }
            catch {
                return { ...edge, title: "Unavailable record", version: 0, access: "denied" };
            }
        }));
        const visibleBacklinks = (await Promise.all(backlinks.results.map(async (edge) => {
            try {
                const host = await getRecord(actor, edge.host_module, edge.host_id);
                return { ...edge, title: host.title, version: host.version };
            }
            catch {
                return null;
            }
        }))).filter(Boolean);
        return { record, references, backlinks: visibleBacklinks, mentions: mentions.results, suggestions: suggestions.results, history: history.results };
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
    async function recordsPage(actor: WorkContext, moduleId: string, sectionId: string, query: {
        q?: string;
        cursor?: string;
    }) {
        assertModule(actor, moduleId);
        await ports.prepare(actor.holdingId);
        const page = await ports.pageRecords(actor, moduleId, sectionId, query);
        return { ...page, items: page.items.map(mapRecord) };
    }
    return { listRecords, getRecord, recordContext, searchReferences, recordsPage };
}
