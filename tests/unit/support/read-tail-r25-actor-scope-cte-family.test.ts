import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));
const workforceCalls = vi.hoisted(() => [] as { database: unknown; actor: unknown }[]);
vi.mock('@erpx/identity-access-server/public/record-source-authority', () => ({
    identityAccessWorkforceActorScope: async (database: unknown, actor: unknown) => {
        workforceCalls.push({ database, actor });
        return { first: async () => true };
    },
}));
vi.mock('@erpx/commercial-server/public/purchase-command-boundary', () => ({
    checkPurchasedCapability: async () => true,
    purchaseCommandFailure: () => null,
}));
const moduleChecks = vi.hoisted(() => [] as { companyId: string; moduleId: string }[]);
vi.mock('@erpx/pms-server/public/feature-availability', () => ({
    assertProductionModuleEnabled: async (_db: unknown, companyId: string, moduleId: string) => {
        moduleChecks.push({ companyId, moduleId });
    },
}));

import { actorScopeCteSql } from '../../../modules/support/server/src/adapters/actor-scope-read-sql';
import { workforceActorScopeCurrent } from '../../../modules/support/server/src/adapters/workforce-actor-scope-read';
import { ticketPortalCapability } from '../../../modules/support/server/src/adapters/ticket-portal-unit';

const srcRoot = resolve(__dirname, '../../../modules/support/server/src');
const src = (p: string) => readFileSync(resolve(srcRoot, p), 'utf8');
const shared = src('adapters/actor-scope-read-sql.ts');
const portal = src('adapters/ticket-portal-unit.ts');
const workforce = src('adapters/workforce-actor-scope-read.ts');

/** Exact pre-dedupe (r25 BEFORE=54) actor-scope CTE text from HEAD. Only the CTE
 * fragment moved into the helper; outer projection, binds and WHERE are unchanged.
 * The workforce probe itself now delegates to identityAccessWorkforceActorScope,
 * whose IA_WORKFORCE_ACTOR_SCOPE_* kinds render this same statement natively
 * (19/25/23/29 binds); see identity_access read-tail-r31-dedupe pins. */
const beforeWorkforceCte = 'SELECT ?::text company_id,?::text branch_id,?::text department_id';

type Call = { sql: string; values: unknown[] };
function capture() {
    const calls: Call[] = [];
    const db = {
        prepare(sql: string) {
            const call: Call = { sql, values: [] };
            calls.push(call);
            return {
                bind(...values: unknown[]) { call.values = values; return this; },
                async first() { return true; },
            };
        },
    } as unknown as import('@erpx/platform-runtime-server/public/runtime/types').SqlDatabase;
    return { db, calls };
}

const actor = { companyId: 'company', branchId: 'branch', departmentId: 'department' } as never;

describe('Support read-tail r25 actor-scope CTE family', () => {
    test('one parameterized actor-scope CTE helper renders byte-identically', () => {
        expect(shared.match(/export const actorScopeCteSql\s*=/g) ?? []).toHaveLength(1);
        expect(actorScopeCteSql('')).toBe('SELECT ?::text company_id');
        expect(actorScopeCteSql(',?::text branch_id,?::text department_id')).toBe(beforeWorkforceCte);
    });

    test('the workforce call site routes through the helper with no inline CTE literal', () => {
        expect(portal.match(/actorScopeCteSql\(/g) ?? []).toHaveLength(0);
        expect(workforce.match(/actorScopeCteSql\(/g) ?? []).toHaveLength(0);
        expect(workforce).toContain("import {identityAccessWorkforceActorScope} from '@erpx/identity-access-server/public/record-source-authority';");
        expect(workforce).toContain('!!await (await identityAccessWorkforceActorScope(database,actor)).first()');
        expect(portal).not.toContain('scheduledFeaturePredicate');
        expect(workforce).not.toContain('(SELECT ?::text company_id,?::text branch_id');
        expect(workforce).not.toContain('SELECT 1 FROM(');
    });

    test('the portal feature probe uses the exported PMS module helper', async () => {
        const { db } = capture();
        moduleChecks.length = 0;
        await ticketPortalCapability(db, 'company', 'history');
        expect(moduleChecks).toEqual([{ companyId: 'company', moduleId: 'support' }]);
    });

    test('the workforce scope probe delegates to the native IA workforce scope helper unchanged', async () => {
        const { db, calls } = capture();
        workforceCalls.length = 0;
        expect(await workforceActorScopeCurrent(db, actor)).toBe(true);
        expect(workforceCalls).toEqual([{ database: db, actor }]);
        expect(calls).toHaveLength(0);
    });

    test('keeps locks, purchases, native readers and prior dedupe families intact', () => {
        expect(portal).toContain('SUPPORT_LOCK_TICKET_PORTAL_COMPANY');
        expect(portal).toContain('SUPPORT_LOCK_TICKET_PORTAL_UNIT');
        expect(src('adapters/native_support_read_sql.rs')).toContain('LOCK TABLE support_tickets,support_ticket_events IN SHARE ROW EXCLUSIVE MODE NOWAIT');
        expect(src('adapters/support-ticket-read.ts')).toContain('nativeSupportLock(SUPPORT_LOCK_TICKET_SOURCE_ROW');
        expect(workforce).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET/);
        expect(src('adapters/service-access.ts')).not.toContain('activeAssignmentSql');
        expect(src('adapters/ticket-portal.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_DECISION_REPLAY');
        expect(src('adapters/ticket-portal-sources.ts')).toContain('SUPPORT_RD_TICKET_PORTAL_VALID_BINDINGS');
        expect(src('adapters/support-incidents.ts')).toContain('SUPPORT_RD_INCIDENT_WORKSPACE');
        expect(src('adapters/native_support_read_sql.rs')).toContain('pub const GD_TICKET_VERSION_ACCESS');
        expect(src('adapters/support-ticket-read.ts')).not.toContain('ticketEligibilitySelect');
        expect(src('adapters/support-evidence.ts')).toContain('SUPPORT_RD_EVIDENCE_ELIGIBILITY');
        expect(src('adapters/executive-main-evidence-sources.ts')).toContain('SUPPORT_RD_EXEC_INCIDENT_EVIDENCE_SEARCH');
    });

    test('retirement:ts-statements stays strictly below the r25 BEFORE=54 baseline', () => {
        let total = 0;
        const walk = (dir: string) => {
            for (const entry of readdirSync(dir, { withFileTypes: true })) {
                const path = resolve(dir, entry.name);
                if (entry.isDirectory()) walk(path);
                else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT/g) ?? []).length;
            }
        };
        walk(srcRoot);
        // readTailR43ColumnsFromSql and readTailR45AssignmentExistsSql stay
        // retained under retire.support.read-tail-r43-r45-renderers (2 tokens).
        // The workforce probe's inline SELECT retired into the IA_WORKFORCE_*
        // native kinds via identityAccessWorkforceActorScope (10 -> 9).
        expect(total).toBe(9);
        expect(total).toBeLessThan(50);
    });
});
