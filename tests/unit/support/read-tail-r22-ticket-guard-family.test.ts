import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import { supportAssignmentAccessSql } from '../../../modules/support/server/src/adapters/eligibility-projection-sources';

const srcRoot = resolve(__dirname, '../../../modules/support/server/src');
const src = (p: string) => readFileSync(resolve(srcRoot, p), 'utf8');
const ticketRead = src('adapters/support-ticket-read.ts');
const evidence = src('adapters/support-evidence.ts');
const registry = src('adapters/native_support_read_sql.rs');
const bridge = src('adapters/native-support-read.ts');

const access = supportAssignmentAccessSql('t', '   ', `   AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=t.branch_id OR g.scope_kind='department' AND g.scope_node_id=t.department_id)
   AND (iam_role_allows(g.role,g.company_id,'support.read') OR t.source_kind<>'sales_order' AND t.created_by=g.user_id AND iam_role_allows(g.role,g.company_id,'records.read'))`);

/** Exact pre-r22 ticket guard assertion from HEAD. */
const beforeTicket = `EXISTS(SELECT 1 FROM support_tickets t WHERE t.id=? AND t.version=? AND t.company_id=? AND ${access})`;

function guardCondition(name: string): string {
    const match = registry.match(new RegExp(`const GUARD_${name}: NativeSupportGuard = NativeSupportGuard \\{\\s*kind: [^,]+,\\s*condition: ("(?:[^"\\\\]|\\\\.)*"),`));
    if (!match) throw new Error(`missing GUARD_${name}`);
    return JSON.parse(match[1]!) as string;
}

describe('Support read-tail r22 ticket guard family', () => {
    test('the ticket guard is owner-planned and byte-identical', () => {
        expect(guardCondition('TICKET_VERSION_ACCESS')).toBe(beforeTicket);
        expect(registry).toContain('pub const GD_TICKET_VERSION_ACCESS: &str = "support_gd_ticket_version_access";');
        expect(registry).toContain('const GUARD_TICKET_VERSION_ACCESS: NativeSupportGuard = NativeSupportGuard {');
        expect(registry).toContain('bind_count: 6,');
        expect(bridge).toContain("SUPPORT_GD_TICKET_VERSION_ACCESS = 'support_gd_ticket_version_access'");
        expect(bridge).toContain('[SUPPORT_GD_TICKET_VERSION_ACCESS]: 6');
    });

    test('the caller hands the planned guard to the unchanged assertion writer', () => {
        expect(ticketRead).toContain('nativeSupportGuard(SUPPORT_GD_TICKET_VERSION_ACCESS, key, step, [id, version, a.companyId, ...access.bindings], db)');
        expect(ticketRead).not.toContain('ticketGuardExistsSql');
        expect(ticketRead).not.toContain('EXISTS(SELECT 1 FROM support_tickets t WHERE t.id=? AND t.version');
        expect(evidence).toContain('nativeSupportGuard(manager ? SUPPORT_GD_EVIDENCE_MANAGER : SUPPORT_GD_EVIDENCE_OWNER');
        expect(evidence).not.toContain('ticketGuardExistsSql');
        expect(existsSync(resolve(srcRoot, 'adapters/ticket-guard-sources.ts'))).toBe(false);
    });

    test('keeps the earlier helpers and the lock/purchase/native kinds intact', () => {
        expect(src('adapters/service-access.ts')).toContain('const serviceTeamSetSql = (table: string, fields: string, order: string) =>');
        expect(src('adapters/service-access.ts')).toContain('SUPPORT_RD_SERVICE_SCOPE_COMPANY');
        expect(src('adapters/eligibility-projection-sources.ts')).toContain('export const supportAssignmentAccessSql = (alias: string, pad: string, tail: string) =>');
        expect(src('adapters/ticket-portal.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_DECISION_REPLAY');
        expect(src('adapters/ticket-portal-sources.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_VALID_BINDINGS');
        expect(src('adapters/support-incidents.ts')).toContain('SUPPORT_RD_INCIDENT_WORKSPACE');
        expect(ticketRead).not.toContain('ticketEligibilitySelect');
        expect(evidence).toContain('SUPPORT_RD_EVIDENCE_ELIGIBILITY');
        expect(ticketRead).toContain('SELECT id FROM support_tickets WHERE id=? AND company_id=? FOR SHARE');
        expect(ticketRead).toContain('await runtime.requirePurchase("support.tickets")');
        expect(evidence).toContain('await runtime.requirePurchase("support.evidence")');
        expect(evidence).toContain('nativeSupportReadRuntime');
        expect(evidence).not.toMatch(/LOCK TABLE/);
    });

    test('retirement:ts-statements stays strictly below the r22 BEFORE=57 baseline', () => {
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
        expect(total).toBeLessThan(57);
    });
});
