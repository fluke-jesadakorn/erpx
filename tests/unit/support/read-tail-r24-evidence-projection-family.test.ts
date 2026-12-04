import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

const { reads } = vi.hoisted(() => ({ reads: [] as { kind: string; values: readonly unknown[] }[] }));

vi.mock('server-only', () => ({}));
vi.mock('@erpx/support-server/adapters/command-runtime', () => ({
    nativeSupportRuntime: () => ({ purchase: async () => ({ history: true }), requirePurchase: async () => ({ history: true }) }),
}));
vi.mock('@erpx/support-server/adapters/ticket-source-read-policy', () => ({
    supportTicketSourceIdSets: async () => ({ posSale: ['pos-1'], asset: ['asset-1'], pmsRecord: ['pms-1'] }),
}));
vi.mock('@erpx/support-server/adapters/native-support-read', async (importOriginal) => {
    const original = await importOriginal<typeof import('../../../modules/support/server/src/adapters/native-support-read')>();
    return {
        ...original,
        nativeSupportReadAll: async (kind: string, values: readonly unknown[]) => {
            reads.push({ kind, values });
            return { results: [], success: true, meta: { changes: 0, duration: 0 } };
        },
    };
});

import { executiveMainEvidenceSources } from '../../../modules/support/server/src/adapters/executive-main-evidence-sources';
import { supportTicketReadPredicate } from '../../../modules/support/server/src/adapters/support-ticket-read';
import { supportIncidentReadPredicate } from '../../../modules/support/server/src/adapters/support-incident-read';

const srcRoot = resolve(__dirname, '../../../modules/support/server/src');
const src = (p: string) => readFileSync(resolve(srcRoot, p), 'utf8');
const evidence = src('adapters/executive-main-evidence-sources.ts');
const registry = src('adapters/native_support_read_sql.rs');
const rustLiteral = (name: string): string => {
    const match = registry.match(new RegExp(`const SQL_${name}: &str =\\s*("(?:[^"\\\\]|\\\\.)*");`));
    if (!match) throw new Error(`missing SQL_${name}`);
    return JSON.parse(match[1]!) as string;
};
const actor = {
    companyId: 'company', branchId: 'branch', departmentId: 'department',
    assignmentId: 'assignment', role: 'support.read', userId: 'user',
} as never;
const input = (metric: 'active-support-incidents' | 'open-support-tickets' | 'overdue-support-sla') =>
    ({ filters: { from: '0', to: '1', currency: 'THB' }, query: 'q', limit: 3, metric });
const scope = ['company', 'branch', 'branch', 'department', 'department'];
const source = [JSON.stringify(['pos-1']), JSON.stringify(['asset-1']), JSON.stringify(['pms-1'])];
const db = { prepare: () => { throw new Error('no TypeScript SQL execution'); } } as never;

describe('Support read-tail r24 evidence projection family', () => {
    test('authors no TypeScript evidence SQL', () => {
        expect(evidence).not.toContain('evidenceSelect');
        expect(evidence).not.toContain('readTailR43ColumnsFromSql');
        expect(evidence).not.toContain('supportTicketStatePredicate');
        expect(evidence).toContain('nativeSupportReadAll');
    });

    test('incident search selects the native kind with NULL-safe query and cursor binds', async () => {
        reads.length = 0;
        const sources = executiveMainEvidenceSources(db);
        await sources.factsSearchSupportIncidentEvidence({ updatedAt: 9, id: 'i1' }, input('active-support-incidents') as never, actor);
        expect(reads).toEqual([{
            kind: 'support_rd_exec_incident_evidence_search',
            values: [...scope, 'assignment', 'user', 'support.read', 'q', 'q', 9, 9, 9, 'i1', 4],
        }]);
        reads.length = 0;
        await sources.factsSearchSupportIncidentEvidence(null, { ...input('active-support-incidents'), query: '' } as never, actor);
        expect(reads[0]!.values).toEqual([...scope, 'assignment', 'user', 'support.read', null, null, null, null, null, null, 4]);
    });

    test('ticket search selects one closed kind per overdue variant', async () => {
        reads.length = 0;
        const sources = executiveMainEvidenceSources(db);
        await sources.factsSearchSupportTicketEvidence(input('open-support-tickets') as never, { updatedAt: 9, id: 't1' }, false, actor);
        await sources.factsSearchSupportTicketEvidence(input('overdue-support-sla') as never, null, true, actor);
        expect(reads.map(read => read.kind)).toEqual([
            'support_rd_exec_ticket_evidence_search_open',
            'support_rd_exec_ticket_evidence_search_overdue',
        ]);
        expect(reads[0]!.values).toEqual([
            ...scope, 'assignment', 'user', 'support.read', ...source, 'q', 'q', 9, 9, 9, 't1', 4,
        ]);
        expect(reads[1]!.values).toEqual([
            ...scope, 'assignment', 'user', 'support.read', ...source, 'q', 'q', null, null, null, null, 4,
        ]);
    });

    test('ticket by-id selects the native read kind and preserves bind order', async () => {
        reads.length = 0;
        const sources = executiveMainEvidenceSources(db);
        await sources.factsReadSupportTicketEvidence(false, 'open-support-tickets', 'ticket-1', actor);
        await sources.factsReadSupportTicketEvidence(true, 'overdue-support-sla', 'ticket-1', actor);
        expect(reads.map(read => read.kind)).toEqual([
            'support_rd_exec_ticket_evidence_read_open',
            'support_rd_exec_ticket_evidence_read_overdue',
        ]);
        for (const read of reads) {
            expect(read.values).toEqual([
                'ticket-1', ...scope, 'assignment', 'user', 'support.read', ...source,
            ]);
        }
    });

    test('the native registry carries the byte-identical policies and parameterized tails', () => {
        const ticketPolicy = supportTicketReadPredicate(actor).sql;
        const incidentPolicy = supportIncidentReadPredicate(actor).sql;
        const sourcePolicy = rustLiteral('SOURCE_READ_POLICY_T');
        expect(rustLiteral('EXEC_INCIDENT_EVIDENCE_SEARCH')).toContain(incidentPolicy);
        for (const name of ['EXEC_TICKET_EVIDENCE_SEARCH_OPEN', 'EXEC_TICKET_EVIDENCE_SEARCH_OVERDUE', 'EXEC_TICKET_EVIDENCE_READ_OPEN', 'EXEC_TICKET_EVIDENCE_READ_OVERDUE']) {
            expect(rustLiteral(name), name).toContain(ticketPolicy);
            expect(rustLiteral(name), name).toContain(sourcePolicy);
        }
        expect(rustLiteral('EXEC_TICKET_EVIDENCE_SEARCH_OPEN')).toContain("(?::text IS NULL OR position(lower(?) in lower(concat_ws(' ',t.id,t.title,t.status,t.due_date)))>0)");
        expect(rustLiteral('EXEC_TICKET_EVIDENCE_SEARCH_OVERDUE')).toContain("t.sla_clock_json->>'state'='running' AND CASE");
        expect(rustLiteral('EXEC_INCIDENT_EVIDENCE_SEARCH')).toContain("(?::bigint IS NULL OR (t.updated_at<? OR (t.updated_at=? AND t.id>?)))");

        const ticketColumns = (overdue: boolean) =>
            `t.id,t.title,t.status,t.due_date,t.updated_at,t.version${overdue ? ",t.sla_clock_json->>'state' sla_state,t.sla_clock_json->>'dueAt' sla_due_at" : ''}`;
        const state = (overdue: boolean) => `t.status NOT IN ('closed','cancelled')${overdue ? ` AND t.sla_clock_json->>'state'='running' AND CASE
    WHEN t.sla_clock_json->>'dueAt' ~ '^[0-9]+$'
      THEN (t.sla_clock_json->>'dueAt')::numeric < floor(extract(epoch FROM clock_timestamp())*1000)::numeric
    ELSE FALSE END` : ''}`;
        const readSql = (overdue: boolean) =>
            `SELECT ${ticketColumns(overdue)}\n    FROM support_tickets t WHERE t.id=? AND t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?) AND ${ticketPolicy} AND ${sourcePolicy} AND ${state(overdue)} LIMIT 1`;
        expect(rustLiteral('EXEC_TICKET_EVIDENCE_READ_OPEN')).toBe(readSql(false));
        expect(rustLiteral('EXEC_TICKET_EVIDENCE_READ_OVERDUE')).toBe(readSql(true));
    });

    test('keeps locks, purchases and prior dedupe families intact', () => {
        expect(src('adapters/service-access.ts')).not.toContain('activeAssignmentSql');
        expect(src('adapters/ticket-portal.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_DECISION_REPLAY');
        expect(src('adapters/ticket-portal-sources.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_VALID_BINDINGS');
        expect(src('adapters/support-incidents.ts')).toContain('const scopedWorkspaceListSql = (columns: string, table: string, extra: string) =>');
        expect(src('adapters/ticket-guard-sources.ts')).toContain('export const ticketGuardExistsSql = (predicate: string) =>');
        expect(src('adapters/support-ticket-read.ts')).not.toContain('ticketEligibilitySelect');
        expect(src('adapters/support-evidence.ts')).toContain('nativeSupportGuard');
        expect(src('adapters/ticket-portal-unit.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_UNIT_LOCKS');
        expect(registry).toContain('LOCK TABLE support_tickets,support_ticket_events,support_ticket_portal_bindings');
    });

    test('retirement:ts-statements is 18 with the retained r43/r45 renderers', () => {
        let total = 0;
        for (const rel of readdirSync(srcRoot, { recursive: true })) {
            if (!String(rel).endsWith('.ts')) continue;
            total += readFileSync(resolve(srcRoot, String(rel)), 'utf8').match(/SELECT /g)?.length ?? 0;
        }
        expect(total).toBe(18);
        expect(total).toBeLessThan(55);
    });
});
