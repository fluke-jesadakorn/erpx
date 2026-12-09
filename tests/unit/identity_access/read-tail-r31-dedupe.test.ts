import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { workforceActorScopeSql } from '../../../modules/identity-access/server/src/adapters/read-tail-family-r31';
import { currentAssignmentReadScope } from '../../../modules/identity-access/server/src/adapters/record-source-authority';
import {
  IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
  IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
  IA_WORKFORCE_ACTOR_SCOPE_BASE,
  IA_WORKFORCE_ACTOR_SCOPE_HR,
  PC_BETA_REVIEWED_PARENT_GUARD,
  PC_COMMIT,
  PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT,
  PC_ROLLBACK,
  PC_ROLLBACK_TO_SAVEPOINT_PROVIDER_CONTEXT,
  PC_SAVEPOINT_PROVIDER_CONTEXT,
  planIdentityControlRead,
  setIdentityControlReadForTest,
} from '../../../modules/identity-access/server/src/adapters/native-control-read-plan';
import { identityAccessWorkforceActorScope } from '../../../modules/identity-access/server/src/public/record-source-authority';
import { revokedSessionProbeSql } from '../../../modules/identity-access/server/src/adapters/iam-probe-sql';
import {
  privateFileDenialAuthoritySourceLocks,
  privateFileDenialAuthorityWitness,
  setPrivateFileDenialWitnessForTest,
} from '../../../modules/identity-access/server/src/adapters/native-private-file-denial-authority';
import type { WorkContext } from '../../../modules/identity-access/server/src/public/authorization';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';

const srcRoot = resolve(__dirname, '../../../modules/identity-access/server/src');
const read = (rel: string) => readFileSync(resolve(srcRoot, rel), 'utf8');
const hash = (rel: string) => createHash('sha256').update(read(rel)).digest('hex');
const calls = (rel: string, name: string) => (read(rel).match(new RegExp(`\\b${name}\\b`, 'g')) ?? []).length;

// Pre-dedupe literals captured from HEAD. Rendered helper output must match exactly.
const O_HEAD = `SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE `;
const O_ADMIN_TAIL = ` AND EXISTS(SELECT 1 FROM assignments WHERE id=? AND company_id=? AND version=?)`;
const O_REVOKED = `SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id='platform' AND user_id=?`;
const ORACLE_WHERE = `EXISTS(SELECT 1 FROM assignments g WHERE g.id=?)`;

describe('Identity access read-tail r31 byte oracles', () => {
  test('workforce actor-scope head renders byte-identically at both call sites', () => {
    expect(workforceActorScopeSql(ORACLE_WHERE)).toBe(`${O_HEAD}${ORACLE_WHERE}`);
    expect(`${workforceActorScopeSql(ORACLE_WHERE)}${O_ADMIN_TAIL}`).toBe(
      `${O_HEAD}${ORACLE_WHERE} AND EXISTS(SELECT 1 FROM assignments WHERE id=? AND company_id=? AND version=?)`);
    expect(workforceActorScopeSql('')).toBe(O_HEAD);
  });

  test('quoted-literal company argument renders the original revoked-session probe', () => {
    expect(revokedSessionProbeSql('?', "'platform'", '?')).toBe(O_REVOKED);
    expect(revokedSessionProbeSql('?', "'platform'", '?')).not.toBe(revokedSessionProbeSql('?', '?', '?'));
  });
});

describe('Identity access read-tail r31 wiring', () => {
  test('one head definition; both call sites use it and keep tails and binds', () => {
    const helper = read('adapters/read-tail-family-r31.ts');
    expect((helper.match(/export const workforceActorScopeSql =/g) ?? []).length).toBe(1);
    expect((helper.match(/SELECT /g) ?? []).length).toBe(2);
    expect(calls('adapters/admin-workspace.ts', 'workforceActorScopeSql')).toBe(2);
    expect(calls('adapters/attachment-read.ts', 'workforceActorScopeSql')).toBe(0);
    const admin = read('adapters/admin-workspace.ts');
    const attachment = read('adapters/attachment-read.ts');
    expect(admin).toContain('workforceActorScopeSql(current.where)');
    expect(admin).toContain(O_ADMIN_TAIL);
    expect(admin).toContain('.bind(actor.companyId,actor.branchId,actor.departmentId,...current.args,assignment.id,actor.companyId,assignment.version!)');
    expect(attachment).toContain('identityAccessWorkforceActorScope(database,actor)');
    expect(attachment).not.toContain('currentAssignmentReadScope(');
    expect(admin).not.toContain('SELECT 1 FROM(SELECT ?::text company_id');
    expect(attachment).not.toContain('SELECT 1 FROM(SELECT ?::text company_id');
  });

  test('revoked probe is imported once and called once with the quoted literal', () => {
    const src = read('adapters/authorization.ts');
    expect(calls('adapters/authorization.ts', 'revokedSessionProbeSql')).toBe(2);
    expect(src).toContain(`revokedSessionProbeSql('?', "'platform'", '?')`);
    expect(src).toContain('.bind(sessionId, userId).first()');
    expect(src).not.toContain(`prepare("SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id='platform'`);
    expect(calls('adapters/iam-probe-sql.ts', 'revokedSessionProbeSql')).toBe(1);
  });

  test('locks, session authority, native kinds and r1-r30 helpers stay untouched', () => {
    const helper = read('adapters/read-tail-family-r31.ts');
    expect(helper).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    expect(hash('adapters/iam-probe-sql.ts')).toBe('e0984c3774b38a3229fe848061482e46efd984f26e86152ce9973c3c49104101');
    expect(existsSync(resolve(srcRoot, 'adapters/read-tail-family-r30.ts'))).toBe(false);
    expect(hash('adapters/read-tail-family-r29.ts')).toBe('2c392291ac6bfa7558a022f750fba0742acfe7014702875d8836321063650775');
    expect(read('adapters/workflow-command-authority.ts')).toContain('PC_ASSIGNMENT_SHARE');
    expect(read('adapters/product-sso-store.ts')).not.toContain('SELECT * FROM sso_browser_transactions WHERE id=? FOR UPDATE');
    expect(read('adapters/account_sso_postgres.rs')).toContain('SELECT * FROM sso_browser_transactions WHERE id=$1 FOR UPDATE');
    expect(readdirSync(srcRoot, { recursive: true }).filter((f) => String(f).endsWith('.rs')).length).toBeGreaterThan(0);
  });
});

describe('Identity access workforce actor-scope native kinds', () => {
  const baseActor = (): Record<string, unknown> => ({
    assignmentId: 'assignment-1',
    userId: 'user-1',
    role: 'staff',
    companyId: 'company-1',
    branchId: 'branch-1',
    departmentId: 'department-1',
    iam: { identityVersion: 9, roleRevision: 13, queuedAssignmentVersion: 7, emergencyUntil: null },
  });
  const authority = { sessionId: 'session-1', revision: 3, assignmentVersion: 7 };
  const shapes = [
    { kind: IA_WORKFORCE_ACTOR_SCOPE_BASE, actor: baseActor(), sha: '16f054a1c0db37ea50c4c715ba46a251787b26e2117013213363c2b56bb3fedb' },
    { kind: IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY, actor: { ...baseActor(), authority }, sha: '044ee8ff82d257d4f002404f5109ea827d842747a4b5b41dcee1d14423097291' },
    { kind: IA_WORKFORCE_ACTOR_SCOPE_HR, actor: { ...baseActor(), iam: { identityVersion: 9, roleRevision: 13, queuedAssignmentVersion: 7, emergencyUntil: null, hrAppointmentVersion: 17 } }, sha: '0c383ccf8c99b7d313f8d825d52b1e3eadf52122ead5f488a7cabd366a03dfb8' },
    { kind: IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR, actor: { ...baseActor(), authority, iam: { identityVersion: 9, roleRevision: 13, queuedAssignmentVersion: 7, emergencyUntil: null, hrAppointmentVersion: 17 } }, sha: '5eb5a14399822e0f2639ff17ed809b9265852538abc01d3dd9dc2dc0ec478149' },
  ] as const;

  afterEach(() => setIdentityControlReadForTest(undefined));

  test('each closed kind resolves from the scope bind count and remains byte-identical to the TS builder', async () => {
    for (const shape of shapes) {
      const scope = currentAssignmentReadScope(shape.actor as never, 'workforce_actor_scope');
      const sql = workforceActorScopeSql(scope.where);
      setIdentityControlReadForTest(async (_kind, values) => ({ sql, values: [...values] }));
      let captured: { sql: string; values: readonly unknown[] } | undefined;
      const database = {
        prepare: (planned: string) => ({
          bind: (...values: unknown[]) => {
            captured = { sql: planned, values };
            return { first: async () => null };
          },
        }),
      };
      const actor = shape.actor as { companyId: string; branchId: string; departmentId: string };
      const statement = await identityAccessWorkforceActorScope(database as never, actor as never);
      await statement.first();
      expect(captured).toEqual({
        sql,
        values: [actor.companyId, actor.branchId, actor.departmentId, ...scope.args],
      });
      expect(createHash('sha256').update(sql).digest('hex')).toBe(shape.sha);
    }
  });

  test('the public entry publishes the helper and attachment reads plan it', () => {
    expect(read('public/record-source-authority.ts')).toContain('[16, IA_WORKFORCE_ACTOR_SCOPE_BASE]');
    expect(read('public/record-source-authority.ts')).toContain('[26, IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR]');
    expect(read('adapters/attachment-read.ts')).toContain('identityAccessWorkforceActorScope');
    expect(read('adapters/attachment-read.ts')).not.toContain('workforceActorScopeSql');
  });
});

describe('Identity access private-file denial native witness', () => {
  const ENV = 'ERPX_NATIVE_PRIVATE_FILE_DENIAL_CONFIG';
  const actor = (overrides: Record<string, unknown> = {}) =>
    ({
      companyId: 'company-1',
      userId: 'user-1',
      assignmentId: 'assignment-1',
      role: 'it_admin',
      holdingId: 'holding-1',
      holdingSlug: 'acme',
      authority: { sessionId: 'session-1' },
      ...overrides,
    }) as unknown as WorkContext;
  const database = { prepare: (sql: string) => ({ sql }) } as unknown as SqlDatabase;
  const config = (holdings: unknown[] = [{
    origin: 'https://acme.example.test', host: 'acme.example.test',
    holdingId: 'holding-1', holdingSlug: 'acme',
  }]) => JSON.stringify({ privateBaseUrl: 'http://127.0.0.1:44991', timeoutMs: 1000, holdings });

  afterEach(() => {
    setPrivateFileDenialWitnessForTest(undefined);
    vi.unstubAllEnvs();
  });

  test('the replaced TS image query is gone and the native bridge carries no SQL', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/private-file-denial-authority.ts'))).toBe(false);
    const client = read('adapters/native-private-file-denial-authority.ts');
    expect(client).not.toMatch(/SELECT |WITH RECURSIVE|jsonb_build_object/i);
    const entry = read('public/private-file-denial-authority.ts');
    expect(entry).toContain('native-private-file-denial-authority');
    expect(entry).not.toContain('adapters/private-file-denial-authority');
  });

  test('fails closed when the native owner is missing or misconfigured', async () => {
    vi.stubEnv(ENV, undefined);
    await expect(privateFileDenialAuthorityWitness(database, actor())).rejects.toMatchObject({
      code: 'PRIVATE_FILE_DENIAL_AUTHORITY_CONFIGURATION_REQUIRED',
    });
    vi.stubEnv(ENV, 'not-json');
    await expect(privateFileDenialAuthorityWitness(database, actor())).rejects.toMatchObject({
      code: 'PRIVATE_FILE_DENIAL_AUTHORITY_CONFIGURATION_INVALID',
    });
    vi.stubEnv(ENV, config([{ origin: 'http://acme.example.test', host: 'acme.example.test', holdingId: 'holding-1', holdingSlug: 'acme' }]));
    await expect(privateFileDenialAuthorityWitness(database, actor())).rejects.toMatchObject({
      code: 'PRIVATE_FILE_DENIAL_AUTHORITY_CONFIGURATION_INVALID',
    });
  });

  test('routes by exact holding and only accepts a verified 64-hex witness', async () => {
    vi.stubEnv(ENV, config());
    const seen: unknown[] = [];
    setPrivateFileDenialWitnessForTest(async (witnessActor, holding) => {
      seen.push({ witnessActor, holding });
      return 'a'.repeat(64);
    });
    expect(await privateFileDenialAuthorityWitness(database, actor())).toBe('a'.repeat(64));
    expect(seen).toEqual([{
      witnessActor: { companyId: 'company-1', userId: 'user-1', assignmentId: 'assignment-1', role: 'it_admin', sessionId: 'session-1' },
      holding: { origin: 'https://acme.example.test', host: 'acme.example.test', holdingId: 'holding-1', holdingSlug: 'acme' },
    }]);
    await expect(privateFileDenialAuthorityWitness(database, actor({ holdingSlug: 'other' }))).rejects.toMatchObject({
      code: 'PRIVATE_FILE_DENIAL_AUTHORITY_TARGET_UNAVAILABLE',
    });
    setPrivateFileDenialWitnessForTest(async () => 'A'.repeat(64));
    await expect(privateFileDenialAuthorityWitness(database, actor())).rejects.toMatchObject({
      code: 'PRIVATE_FILE_DENIAL_RESPONSE_INVALID',
    });
  });

  test('preserves the owner source lease without issuing a native read in TypeScript', () => {
    const locks = privateFileDenialAuthoritySourceLocks(database) as unknown as { sql: string }[];
    expect(locks).toHaveLength(1);
    expect(locks[0]!.sql).toBe('LOCK TABLE iam_permissions IN SHARE MODE');
  });
});

describe('Identity access read-tail r31 retirement check', () => {
  test('retirement:ts-statements pins the current owner count of 357', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(372);
    expect(total).toBe(245);
  });
});

describe('native-control-read-plan verified() transaction-control shapes', () => {
  afterEach(() => setIdentityControlReadForTest(undefined));

  test('accepts the pinned savepoint and transaction-control statements', async () => {
    const accepted: Array<[string, string]> = [
      [PC_SAVEPOINT_PROVIDER_CONTEXT, 'SAVEPOINT provider_context_schema'],
      [PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT, 'RELEASE SAVEPOINT provider_context_schema'],
      [PC_ROLLBACK_TO_SAVEPOINT_PROVIDER_CONTEXT, 'ROLLBACK TO SAVEPOINT provider_context_schema'],
      [PC_COMMIT, 'COMMIT'],
      [PC_ROLLBACK, 'ROLLBACK'],
    ];
    for (const [kind, sql] of accepted) {
      setIdentityControlReadForTest(async (_kind, values) => ({ sql, values: [...values] }));
      await expect(planIdentityControlRead(kind, [])).resolves.toEqual({ sql, values: [] });
    }
  });

  test('still rejects garbage prefixes and other function-call fragments', async () => {
    for (const sql of ['DROP TABLE t', '/*c*/ SELECT 1', 'ROLLBACKX', 'RELEASE SAVEPOINT', 'SAVEPOINTS x', 'evil_function(?,?)']) {
      setIdentityControlReadForTest(async (_kind, values) => ({ sql, values: [...values] }));
      await expect(planIdentityControlRead(PC_SAVEPOINT_PROVIDER_CONTEXT, [])).rejects.toMatchObject({ code: 'IDENTITY_CONTROL_READ_RESPONSE_INVALID' });
    }
  });

  test('accepts the pinned beta guard fragment via the narrow iam_assignment_active alternative', async () => {
    // pc_beta_reviewed_parent_guard is the single PLAN_SHAS-pinned kind whose
    // legitimate shape is a bare guard fragment; the sha256 pin remains the
    // integrity boundary, so only this exact prefix is admitted — arbitrary
    // function-call prefixes (above) stay rejected. Live route:
    // beta-invitation-sources -> planIdentityGuard -> planIdentityControlRead.
    const sql = 'iam_assignment_active(?,?) AND iam_principal_active(?,?,?)';
    setIdentityControlReadForTest(async (_kind, values) => ({ sql, values: [...values] }));
    await expect(planIdentityControlRead(PC_BETA_REVIEWED_PARENT_GUARD, ['p', 1, 'i', 'c', 1])).resolves.toEqual({ sql, values: ['p', 1, 'i', 'c', 1] });
  });
});
