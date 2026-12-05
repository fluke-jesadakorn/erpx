import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import { supportAssignmentAccessSql } from '../../../modules/support/server/src/adapters/eligibility-projection-sources';

const srcRoot = resolve(__dirname, '../../../modules/support/server/src');
const src = (p: string) => readFileSync(resolve(srcRoot, p), 'utf8');
const incidents = src('adapters/support-incidents.ts');
const registry = src('adapters/native_support_read_sql.rs');
const bridge = src('adapters/native-support-read.ts');

const scope = 't.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)';
const access = supportAssignmentAccessSql('t', '  ', `  AND iam_role_allows(g.role,g.company_id,'support.read') AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=t.branch_id OR g.scope_kind='department' AND g.scope_node_id=t.department_id)`);

/** Exact retired TypeScript workspace literals from HEAD. */
const beforeIncidents = `SELECT t.* FROM support_incidents t WHERE ${scope} AND ${access} ORDER BY t.updated_at DESC,t.id LIMIT 200`;
const beforeTickets = `SELECT t.id,t.title,t.version,t.status FROM support_tickets t WHERE ${scope} AND t.source_kind='sales_order' ORDER BY t.updated_at DESC,t.id LIMIT 200`;

function rustLiteral(name: string): string {
    const match = registry.match(new RegExp(`const SQL_${name}: &str =\\s*("(?:[^"\\\\]|\\\\.)*");`));
    if (!match) throw new Error(`missing SQL_${name}`);
    return JSON.parse(match[1]!) as string;
}

describe('Support read-tail r21 workspace list family', () => {
    test('both workspace list reads are native and byte-identical', () => {
        expect(rustLiteral('INCIDENT_WORKSPACE')).toBe(beforeIncidents);
        expect(rustLiteral('SALES_TICKET_WORKSPACE')).toBe(beforeTickets);
        expect(registry).toContain('pub const RD_INCIDENT_WORKSPACE: &str = "support_rd_incident_workspace";');
        expect(registry).toContain('pub const RD_SALES_TICKET_WORKSPACE: &str = "support_rd_sales_ticket_workspace";');
        expect(registry).toContain('(RD_INCIDENT_WORKSPACE, SQL_INCIDENT_WORKSPACE, 8usize)');
        expect(registry).toContain('RD_SALES_TICKET_WORKSPACE,\n                SQL_SALES_TICKET_WORKSPACE,\n                5usize,');
    });

    test('the bridge carries fixed arity and the callers keep the exact bind order', () => {
        expect(bridge).toContain("SUPPORT_RD_INCIDENT_WORKSPACE = 'support_rd_incident_workspace'");
        expect(bridge).toContain("SUPPORT_RD_SALES_TICKET_WORKSPACE = 'support_rd_sales_ticket_workspace'");
        expect(bridge).toContain('[SUPPORT_RD_INCIDENT_WORKSPACE]: 8');
        expect(bridge).toContain('[SUPPORT_RD_SALES_TICKET_WORKSPACE]: 5');
        expect(incidents).toContain('nativeSupportReadAll<Row>(SUPPORT_RD_INCIDENT_WORKSPACE, [...args(a), ...supportIncidentReadPredicate(a).bindings], write)');
        expect(incidents).toContain('nativeSupportReadAll<Row>(SUPPORT_RD_SALES_TICKET_WORKSPACE, args(a), write)');
        expect(incidents).not.toContain('scopedWorkspaceListSql');
        expect(incidents).not.toContain('readTailR43ColumnsFromSql');
        expect(incidents).not.toMatch(/SELECT t\.\* FROM support_incidents|SELECT t\.id,t\.title/);
    });

    test('keeps the earlier helpers and the lock/purchase/native kinds intact', () => {
        expect(src('adapters/service-access.ts')).toContain('const serviceTeamSetSql = (table: string, fields: string, order: string) =>');
        expect(src('adapters/service-access.ts')).toContain('SUPPORT_RD_SERVICE_SCOPE_DEPARTMENT');
        expect(src('adapters/eligibility-projection-sources.ts')).toContain('export const supportAssignmentAccessSql = (alias: string, pad: string, tail: string) =>');
        expect(src('adapters/ticket-portal.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_DECISION_REPLAY');
        expect(src('adapters/ticket-portal-sources.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_VALID_BINDINGS');
        expect(incidents).toContain('await runtime.requirePurchase("support.incidents")');
        expect(incidents).toContain('await runtime.purchase("support.incidents")');
        expect(incidents).toContain('SUPPORT_RD_INCIDENT_TICKET_LINKS');
        expect(incidents).toContain("nativeSupportEventHistory<Row>(a, 'incident', id)");
        expect(incidents).not.toContain('SUPPORT_RD_INCIDENT_EVENT_HISTORY');
        expect(incidents).toContain('SUPPORT_RD_INCIDENT_TICKET_CANDIDATES');
        expect(incidents).not.toMatch(/LOCK TABLE|FOR SHARE/);
    });

    test('retirement:ts-statements stays strictly below the r21 BEFORE=58 baseline', () => {
        let total = 0;
        const walk = (dir: string) => {
            for (const entry of readdirSync(dir, { withFileTypes: true })) {
                const path = resolve(dir, entry.name);
                if (entry.isDirectory()) walk(path);
                else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
            }
        };
        walk(srcRoot);
        expect(total).toBe(18);
        expect(total).toBeLessThan(58);
    });
});
