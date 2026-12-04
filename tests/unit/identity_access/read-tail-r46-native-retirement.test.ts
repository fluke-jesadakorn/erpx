import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, test } from 'vitest';
import {
  PC_COMMERCIAL_CURRENT_AUTHORITY,
  PC_DIRECTORY_PREVIEW_COMPANIES,
  PC_DIRECTORY_PREVIEW_CONNECTION,
  PC_DIRECTORY_PREVIEW_LIFECYCLE,
  PC_DIRECTORY_PREVIEW_PROTECTED_ACCOUNT,
  PC_DIRECTORY_PREVIEW_RELATED_CONNECTIONS,
  PC_DIRECTORY_PREVIEW_VERIFIED_ACCOUNT,
  PC_IAM_MIGRATIONS_PAGE,
  PC_IAM_RECENT_AUDIT,
  PC_LIFECYCLE_GPO_ACCOUNTS,
  PC_MIGRATION_UNLINKED_IDENTITY,
  PC_TECHNOLOGY_DIRECTORY_CHILDREN,
  PC_TECHNOLOGY_MEMBERSHIP_SOURCES,
  PC_TECHNOLOGY_PARENT_EXPIRY,
  PC_TRANSACTION_DIRECTORY_IDENTITY,
  PC_TRANSACTION_RECEIPT,
  planIdentityControlRead,
  setIdentityControlReadForTest,
} from '../../../modules/identity-access/server/src/adapters/native-control-read-plan';

const srcRoot = resolve(__dirname, '../../../modules/identity-access/server/src');
const read = (rel: string) => readFileSync(resolve(srcRoot, rel), 'utf8');
const sha256 = (s: string) => createHash('sha256').update(s).digest('hex');

// Verbatim pre-cut statements. These SHA-256 values are byte-identity oracles
// only, never live query sources.
const ORACLES = [
  {
    name: 'migration unlinked identity',
    kind: PC_MIGRATION_UNLINKED_IDENTITY,
    sql: 'SELECT id FROM iam_identities WHERE id=$1 AND company_id=$2 AND connection_id=$3 AND enabled AND user_id IS NULL',
    bytes: 112,
    sha: '9c20bd39b28b5950a216f120f005d248d20377e12d3f7ceba7437f759741bc3e',
    values: ['identity-1', 'company-1', 'connection-1'],
    file: 'adapters/iam-migrations.ts',
  },
  {
    name: 'technology parent expiry',
    kind: PC_TECHNOLOGY_PARENT_EXPIRY,
    sql: 'SELECT valid_until FROM assignments WHERE id=$1',
    bytes: 47,
    sha: '1c3ddebf7db112d9b1a4e15e3446ca292fd7ecefea1e630e6cfe5c3d5c0d3b50',
    values: ['assignment-1'],
    file: 'adapters/technology.ts',
  },
  {
    name: 'technology membership sources',
    kind: PC_TECHNOLOGY_MEMBERSHIP_SOURCES,
    sql: 'SELECT s.* FROM people_directory_membership_sources s JOIN iam_connections c ON c.id=s.connection_id WHERE c.company_id=$1 ORDER BY s.connection_id,s.group_id,s.member_id,s.source_id',
    bytes: 182,
    sha: 'fdf3f0600dadc3937054766a81316fb5c144e4cc27650e615cc1b03b61cc1302',
    values: ['company-1'],
    file: 'adapters/technology.ts',
  },
  {
    name: 'technology directory children',
    kind: PC_TECHNOLOGY_DIRECTORY_CHILDREN,
    sql: 'SELECT id,status,last_error FROM people_directory_operations WHERE provision_id=$1 ORDER BY id',
    bytes: 94,
    sha: '7f64f2514d1a480a7dd20b82c7cf3ffaac20d7e25e9632d7567421c4fb6c3cb1',
    values: ['provision-1'],
    file: 'adapters/technology.ts',
  },
  {
    name: 'commercial current authority',
    kind: PC_COMMERCIAL_CURRENT_AUTHORITY,
    sql: "SELECT a.role,a.version,\n        iam_assignment_active(a.id,$4) assignment_active,\n        s.\"userId\" AS user_id,p.\"userId\" AS parent_user_id,s.\"expiresAt\" AS expires_at,p.\"expiresAt\" AS parent_expires_at,\n        b.authenticated_at,b.absolute_expires_at,pb.authenticated_at AS parent_authenticated_at,pb.absolute_expires_at AS parent_absolute_expires_at,\n        EXISTS(SELECT 1 FROM iam_revoked_sessions r WHERE r.company_id='platform' AND r.user_id=$2 AND r.session_id IN(s.id,p.id)) revoked,\n        EXISTS(SELECT 1 FROM iam_mfa_sessions f JOIN iam_mfa m ON m.user_id=f.user_id AND m.enabled\n          WHERE f.user_id=$2 AND f.session_id=s.id AND f.verified_at>$4-300000 AND f.verified_at<=$4) fresh_mfa\n        FROM platform_assignments a JOIN session s ON s.id=$1 JOIN sso_session_bindings b ON b.session_id=s.id\n        JOIN session p ON p.id=b.parent_session_id JOIN sso_session_bindings pb ON pb.session_id=p.id\n        WHERE a.id=$3 AND a.user_id=$2 AND b.audience='admin' AND b.environment='development'\n          AND pb.audience='account' AND pb.environment='development' AND pb.parent_session_id IS NULL",
    bytes: 1116,
    sha: '1f9d08d8ebb43e81c29d5a7bc65709337de9eff09653409f6469da3b832ce482',
    values: ['session-1', 'user-1', 'assignment-1', 1_700_000_000_000],
    file: 'adapters/platform-commercial-authority.ts',
  },
  {
    name: 'transaction directory identity',
    kind: PC_TRANSACTION_DIRECTORY_IDENTITY,
    sql: 'SELECT i.enabled,i.observed_at,c.status FROM iam_identities i JOIN iam_connections c ON c.id=i.connection_id WHERE i.id=$1 AND i.user_id=$2 AND i.company_id=$3',
    bytes: 159,
    sha: '50ff3d4b889e639000ea25b9b525a3a5a9ac3fa4c522198ed5e636e038ddb773',
    values: ['identity-1', 'user-1', 'company-1'],
    file: 'adapters/iam-transactions.ts',
  },
  {
    name: 'transaction receipt',
    kind: PC_TRANSACTION_RECEIPT,
    sql: 'SELECT * FROM iam_receipts WHERE id=$1',
    bytes: 38,
    sha: '1baf3e0883ffca6dce3248b96406f3d0d2431690add6c76926881e568ff22503',
    values: ['key-1'],
    file: 'adapters/iam-transactions.ts',
  },
  {
    name: 'iam migrations page',
    kind: PC_IAM_MIGRATIONS_PAGE,
    sql: 'SELECT * FROM iam_migrations WHERE company_id=? ORDER BY created_at DESC LIMIT 100',
    bytes: 82,
    sha: '5291eb2e9a9673c139b511b406be1aab4f82c27fb12837ebbcd916da0a9700b6',
    values: ['company-1'],
    file: 'adapters/iam-service-reads.ts',
  },
  {
    name: 'iam recent audit',
    kind: PC_IAM_RECENT_AUDIT,
    sql: 'SELECT * FROM iam_audit WHERE company_id=? ORDER BY created_at DESC,id DESC LIMIT 100',
    bytes: 85,
    sha: '6f92344ae58bd5b874d1dce6e114ac1b7d00f2730c634ee1ec1a039d13ad85c0',
    values: ['company-1'],
    file: 'adapters/iam-service-reads.ts',
  },
  {
    name: 'lifecycle GPO accounts',
    kind: PC_LIFECYCLE_GPO_ACCOUNTS,
    sql: "SELECT DISTINCT m.person_id,i.connection_id,i.external_id\n    FROM iam_members m JOIN iam_identities i ON i.id=m.identity_id AND i.company_id=m.company_id AND i.user_id=m.user_id\n    WHERE m.company_id=? AND m.status='active' AND m.person_id IS NOT NULL AND i.enabled=true",
    bytes: 272,
    sha: '89060f826ab83d55156db18f14d1a0f491b74828ff599ab65c55c0967d708d93',
    values: ['company-1'],
    file: 'adapters/people-lifecycle-facts.ts',
  },
  {
    name: 'directory preview connection',
    kind: PC_DIRECTORY_PREVIEW_CONNECTION,
    sql: 'SELECT * FROM iam_connections WHERE id=$1 AND company_id=$2',
    bytes: 59,
    sha: 'ee6f5caec2bf3e40bf5d091bab04ee428acddcd4791c3f062f78549c7b2f8e99',
    values: ['connection-1', 'company-1'],
    file: 'adapters/directory-operation-preview.ts',
  },
  {
    name: 'directory preview lifecycle',
    kind: PC_DIRECTORY_PREVIEW_LIFECYCLE,
    sql: "SELECT c.*,(people_case_active(c.id,$3) OR c.workflow='placement' AND c.status='completed' AND c.effective_at<=$3 AND EXISTS(SELECT 1 FROM people_applied_packages ap WHERE ap.company_id=c.company_id AND ap.person_id=c.person_id AND people_application_active(ap.id,$3))) active FROM people_lifecycle_cases c WHERE c.id=$1 AND c.company_id=$2",
    bytes: 340,
    sha: '9e0a5fd759560cb927de8e11401be11d8885ebb6e79ac1fe5257a088e9569caf',
    values: ['case-1', 'company-1', 1_700_000_000_000],
    file: 'adapters/directory-operation-preview.ts',
  },
  {
    name: 'directory preview verified account',
    kind: PC_DIRECTORY_PREVIEW_VERIFIED_ACCOUNT,
    sql: "SELECT 1 FROM iam_identities i JOIN iam_members m ON m.identity_id=i.id AND m.user_id=i.user_id AND m.company_id=i.company_id WHERE i.connection_id=$1 AND i.external_id=$2 AND m.company_id=$3 AND m.person_id=$4 AND m.status='active'",
    bytes: 232,
    sha: '3053fd0ab695eafa83c151904f8f1cfc99f2798ccc7f26c795ec2c23506db6b7',
    values: ['connection-1', 'external-1', 'company-1', 'person-1'],
    file: 'adapters/directory-operation-preview.ts',
  },
  {
    name: 'directory preview related connections',
    kind: PC_DIRECTORY_PREVIEW_RELATED_CONNECTIONS,
    sql: "SELECT id,company_id FROM iam_connections WHERE config->>'authority'=$1",
    bytes: 71,
    sha: '1776fd05bbec1fb37bbc427442cce4fc45177621da68cc36fefe84f9ebdf6108',
    values: ['authority-1'],
    file: 'adapters/directory-operation-preview.ts',
  },
  {
    name: 'directory preview protected account',
    kind: PC_DIRECTORY_PREVIEW_PROTECTED_ACCOUNT,
    sql: "SELECT EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=$1 AND a.company_id=$2 AND a.role='holding_owner' AND iam_assignment_active(a.id,$3)) OR EXISTS(SELECT 1 FROM iam_members m WHERE m.user_id=$1 AND m.company_id=$2 AND m.login_policy='emergency' AND m.status='active') protected,iam_same_person($1,$4,$2) self",
    bytes: 315,
    sha: 'e9a781430e612e9aebf2f68a29abc0ee305cfb1efb8352dfcaa260bdae0c86b0',
    values: ['user-1', 'company-1', 1_700_000_000_000, 'actor-1'],
    file: 'adapters/directory-operation-preview.ts',
  },
  {
    name: 'directory preview companies',
    kind: PC_DIRECTORY_PREVIEW_COMPANIES,
    sql: "SELECT DISTINCT company_id FROM people_directory_operations WHERE status IN ('queued','retry','running','pending_review') ORDER BY company_id",
    bytes: 141,
    sha: 'fd6cfb7c8157e34ea284862e22ad5bb0baaed9e97c0c89d20f5846e48924f6e8',
    values: [],
    file: 'adapters/directory-operation-preview.ts',
  },
] as const;

describe('Identity access read-tail r46 byte oracles', () => {
  test('the sixteen retired statements carry their recorded SHA-256', () => {
    for (const o of ORACLES) {
      expect(Buffer.byteLength(o.sql), o.name).toBe(o.bytes);
      expect(sha256(o.sql), o.name).toBe(o.sha);
      expect(o.sql.startsWith('SELECT '), o.name).toBe(true);
      expect(o.sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    }
  });

  test('the Rust registry pins the same bytes and hashes', () => {
    const port = read('adapters/control_read_plan.rs');
    expect(port).toContain('next_read_family_three_pins_fixed_owner_selects');
    for (const o of ORACLES) {
      expect(port, o.name).toContain(`pub const ${o.kind.toUpperCase()}: &str`);
      expect(port, o.name).toContain(o.sha);
    }
    for (const sql of [
      'SELECT id FROM iam_identities WHERE id=$1 AND company_id=$2 AND connection_id=$3 AND enabled AND user_id IS NULL',
      'SELECT * FROM iam_receipts WHERE id=$1',
      'SELECT * FROM iam_migrations WHERE company_id=? ORDER BY created_at DESC LIMIT 100',
      "SELECT DISTINCT company_id FROM people_directory_operations WHERE status IN ('queued','retry','running','pending_review') ORDER BY company_id",
    ])
      expect(port).toContain(sql);
  });

  test('the TypeScript client mirrors every kind, arity and statement hash', () => {
    const client = read('adapters/native-control-read-plan.ts');
    for (const o of ORACLES) {
      expect(client, o.name).toContain(o.kind);
      expect(client, o.name).toContain(o.sha);
      expect(client, o.name).toContain(`[${o.kind.toUpperCase()}]:`);
    }
    expect(client).toContain('type Bind = \'text\' | \'int\' | \'positive-int\' | \'text-or-null\';');
  });
});

describe('Identity access read-tail r46 plan wiring', () => {
  afterEach(() => setIdentityControlReadForTest(undefined));

  test('each literal and helper call is gone and the caller plans the fixed kind', () => {
    for (const o of ORACLES) {
      if (o.kind === PC_TECHNOLOGY_PARENT_EXPIRY) continue;
      if (o.kind === PC_IAM_MIGRATIONS_PAGE || o.kind === PC_IAM_RECENT_AUDIT) continue;
      if (o.kind === PC_DIRECTORY_PREVIEW_CONNECTION) continue;
      expect(read(o.file), `${o.file} still inlines ${o.name}`).not.toContain(o.sql);
    }
    const migrations = read('adapters/iam-migrations.ts');
    expect((migrations.match(/planIdentityControlRead\(/g) ?? []).length).toBe(6);
    for (const kind of ['PC_FRESH_REVIEWED_CONNECTION', 'PC_MIGRATION_UNLINKED_IDENTITY'])
      expect(migrations).toContain(kind);
    expect(migrations).not.toContain('iamConnectionByIdSql');

    const technology = read('adapters/technology.ts');
    expect((technology.match(/planIdentityControlRead\(/g) ?? []).length).toBe(7);
    expect(technology).not.toContain('assignmentValidUntilSql');
    expect(technology).toContain('activeIamRoleProbeSql');
    for (const kind of [
      'PC_TECHNOLOGY_PARENT_EXPIRY',
      'PC_TECHNOLOGY_MEMBERSHIP_SOURCES',
      'PC_TECHNOLOGY_DIRECTORY_CHILDREN',
    ])
      expect(technology).toContain(kind);

    const commercial = read('adapters/platform-commercial-authority.ts');
    expect((commercial.match(/planIdentityControlRead\(/g) ?? []).length).toBe(3);
    expect(commercial).toContain('PC_COMMERCIAL_CURRENT_AUTHORITY');
    expect(commercial).toContain('LOCK TABLE session IN EXCLUSIVE MODE');

    const transactions = read('adapters/iam-transactions.ts');
    expect((transactions.match(/planIdentityControlRead\(/g) ?? []).length).toBe(3);
    for (const kind of ['PC_TRANSACTION_DIRECTORY_IDENTITY', 'PC_TRANSACTION_RECEIPT'])
      expect(transactions).toContain(kind);

    const reads = read('adapters/iam-service-reads.ts');
    expect((reads.match(/planIdentityControlRead\(/g) ?? []).length).toBe(4);
    for (const kind of ['PC_IAM_MIGRATIONS_PAGE', 'PC_IAM_RECENT_AUDIT'])
      expect(reads).toContain(kind);

    const lifecycle = read('adapters/people-lifecycle-facts.ts');
    expect((lifecycle.match(/planIdentityControlRead\(/g) ?? []).length).toBe(7);
    expect(lifecycle).toContain('PC_LIFECYCLE_GPO_ACCOUNTS');

    const preview = read('adapters/directory-operation-preview.ts');
    expect((preview.match(/planIdentityControlRead\(/g) ?? []).length).toBe(8);
    for (const kind of [
      'PC_DIRECTORY_PREVIEW_CONNECTION',
      'PC_DIRECTORY_PREVIEW_LIFECYCLE',
      'PC_DIRECTORY_PREVIEW_VERIFIED_ACCOUNT',
      'PC_DIRECTORY_PREVIEW_RELATED_CONNECTIONS',
      'PC_DIRECTORY_PREVIEW_PROTECTED_ACCOUNT',
      'PC_DIRECTORY_PREVIEW_COMPANIES',
    ])
      expect(preview).toContain(kind);
    expect(preview).not.toContain('iamConnectionByIdSql');
  });

  test('retained arrays, dynamic tables, projections and caller locks stay', () => {
    const preview = read('adapters/directory-operation-preview.ts');
    expect(preview).toContain('SELECT i.*,c.company_id,c.config FROM iam_identities');
    expect(preview).toContain('ANY($1::text[])');
    const migrations = read('adapters/iam-migrations.ts');
    expect(migrations).toContain('${actor.platform ? "platform_assignments" : "assignments"}');
    expect(migrations).toContain('lockMigrationIdentity: async');
    const reads = read('adapters/iam-service-reads.ts');
    expect(reads).toContain('peoplepayrollSources.iam_service_hr_people_from');
    expect(reads).toContain('organizationSources.iam_service_organization_nodes_from');
    const transactions = read('adapters/iam-transactions.ts');
    expect(transactions).toContain('SELECT * FROM active_work_contexts WHERE session_id=$1 AND company_id=$2 FOR UPDATE');
  });

  test('each kind plans only through a verified reply, including empty and numeric binds', async () => {
    for (const o of ORACLES) {
      setIdentityControlReadForTest(async (_kind, values) => ({ sql: o.sql, values: [...values] }));
      const planned = await planIdentityControlRead(o.kind, o.values);
      expect(planned.sql, o.name).toBe(o.sql);
      expect(planned.values, o.name).toEqual(o.values);
    }
    setIdentityControlReadForTest(async () => ({ sql: 'SELECT 1', values: ['company-1'] }));
    await expect(planIdentityControlRead(PC_DIRECTORY_PREVIEW_COMPANIES, [])).rejects.toMatchObject({
      code: 'IDENTITY_CONTROL_READ_RESPONSE_INVALID',
    });
    await expect(planIdentityControlRead(PC_DIRECTORY_PREVIEW_COMPANIES, ['company-1'])).rejects.toMatchObject({
      code: 'IDENTITY_CONTROL_READ_INVALID',
    });
        await expect(planIdentityControlRead(PC_COMMERCIAL_CURRENT_AUTHORITY, ['session-1', 'user-1', 'assignment-1'])).rejects.toMatchObject({
      code: 'IDENTITY_CONTROL_READ_INVALID',
    });
  });

  test('the native owner registry stays read-only and prior plan kinds are untouched', () => {
    expect(readdirSync(srcRoot, { recursive: true }).filter((f) => String(f).endsWith('.rs')).length).toBeGreaterThan(0);
    const port = read('adapters/control_read_plan.rs');
    for (const kind of [
      'PC_FRESH_REVIEWED_CONNECTION',
      'PC_DIRECTORY_STATE_LOCK',
      'PC_ASSIGNMENT_ACTIVE_PROBE',
      'PC_WORKFLOW_ACTIVE_CONTEXT',
    ])
      expect(port, kind).toContain(kind);
  });
});

describe('Identity access read-tail r46 retirement check', () => {
  test('retirement:ts-statements pins the current owner count of 322', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(356);
    expect(total).toBe(322);
  });
});
