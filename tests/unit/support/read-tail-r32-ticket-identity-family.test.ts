import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import { supportRecipientEligibility } from '../../../modules/support/server/src/adapters/support-recipient';
import { supportAssignmentAccessSql } from '../../../modules/support/server/src/adapters/eligibility-projection-sources';

const srcRoot = resolve(__dirname, '../../../modules/support/server/src');
const src = (f: string) => readFileSync(resolve(srcRoot, f), 'utf8');
const registry = src('adapters/native_support_read_sql.rs');
const evidence = src('adapters/support-evidence.ts');

/** Exact retired TypeScript ticket-identity guard renderer. */
const ticketGuard = (predicate: string) =>
    `EXISTS(SELECT 1 FROM support_tickets t WHERE t.id=? AND ${predicate})`;
const access = supportAssignmentAccessSql('t', '   ', `   AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=t.branch_id OR g.scope_kind='department' AND g.scope_node_id=t.department_id)
   AND (iam_role_allows(g.role,g.company_id,'support.read') OR t.source_kind<>'sales_order' AND t.created_by=g.user_id AND iam_role_allows(g.role,g.company_id,'records.read'))`);

function guardCondition(name: string): string {
    const match = registry.match(new RegExp(`const GUARD_${name}: NativeSupportGuard = NativeSupportGuard \\{\\s*kind: [^,]+,\\s*condition: ("(?:[^"\\\\]|\\\\.)*"),`));
    if (!match) throw new Error(`missing GUARD_${name}`);
    return JSON.parse(match[1]!) as string;
}

function selectCount() {
    let total = 0;
    const walk = (dir: string) => {
        for (const entry of readdirSync(dir, { withFileTypes: true })) {
            const path = resolve(dir, entry.name);
            if (entry.isDirectory()) walk(path);
            else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
        }
    };
    walk(srcRoot);
    return total;
}

describe('Support read-tail r32 ticket-identity parameterized family', () => {
    test('one canonical ticket-identity guard lives in the native registry', () => {
        expect(existsSync(resolve(srcRoot, 'adapters/ticket-guard-sources.ts'))).toBe(false);
        expect(registry).toContain('EXISTS(SELECT 1 FROM support_tickets t WHERE t.id=? AND t.version=? AND t.company_id=?');
    });

    test('guard and evidence eligibility match the retired literals byte-for-byte', () => {
        const eligible = supportRecipientEligibility();
        const predicate = `t.company_id=? AND t.version=? AND t.status IN ('open','in_progress','waiting_customer') AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)`;
        expect(guardCondition('TICKET_VERSION_ACCESS')).toBe(ticketGuard(`t.version=? AND t.company_id=? AND ${access}`));
        expect(guardCondition('EVIDENCE_MANAGER')).toBe(ticketGuard(`${predicate} AND ${eligible.replaceAll('t.owner_id', '?::text')}`));
        expect(guardCondition('EVIDENCE_OWNER')).toBe(ticketGuard(`${predicate} AND ${eligible} AND t.owner_id=?`));
    });

    test('callers compose the family with no private SELECT copy', () => {
        expect(evidence).toContain('SUPPORT_RD_EVIDENCE_ELIGIBILITY');
        expect(evidence).not.toContain('ticketByIdSql');
        expect(evidence).not.toContain('ticketGuardExistsSql');
        expect(evidence).not.toContain('SELECT 1 AS ok FROM support_tickets');
        expect(evidence.match(/nativeSupportReadFirst\(SUPPORT_RD_EVIDENCE_ELIGIBILITY/g) ?? []).toHaveLength(1);
        expect(src('adapters/support-ticket-read.ts')).toContain('nativeSupportGuard(SUPPORT_GD_TICKET_VERSION_ACCESS');
    });

    test('locks and native read kinds stay native', () => {
        expect(evidence).not.toMatch(/LOCK TABLE|pg_advisory_xact_lock/);
        expect(evidence).toContain('nativeSupportReadRuntime');
        expect(evidence).toContain('SUPPORT_RD_EVIDENCE_ITEMS');
        expect(src('adapters/ticket-portal-unit.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_COMPANY_LOCK');
        expect(registry).toContain('const SQL_TICKET_PORTAL_SOURCE_LOCKS: &str = "LOCK TABLE support_tickets,support_ticket_events');
        expect(src('adapters/native-support-read.ts')).toContain("SUPPORT_RD_SLA_ALERTS = 'support_rd_sla_alerts'");
        expect(src('adapters/native-support-read.ts')).toContain("SUPPORT_RD_TICKET_RECIPIENTS = 'support_rd_ticket_recipients'");
    });

    test('retirement:ts-statements is strictly below the r32 BEFORE=46 baseline', () => {
        expect(selectCount()).toBe(18);
        expect(selectCount()).toBeLessThan(44);
    });
});
