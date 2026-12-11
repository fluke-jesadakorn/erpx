import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, beforeEach, describe, expect, it, test, vi } from 'vitest';

vi.mock('server-only', () => ({}));

const native = vi.hoisted(() => ({
  calls: [] as { kind: string; values: unknown[] }[],
  sql: 'SELECT 1 AS row',
  guardCalls: [] as { key: string; step: string; condition: string; values: unknown[] }[],
}));

vi.mock('../../../modules/records/server/src/public/native-record-context', async importOriginal => {
  const actual = await importOriginal<Record<string, unknown>>();
  return {
    ...actual,
    directHttp: async (_method: string, _url: URL, _headers: Headers, body: string | undefined) => {
      const parsed = JSON.parse(body ?? '{}') as { kind: string; values: unknown[] };
      native.calls.push(parsed);
      return Response.json({
        data: { statements: [{ sql: native.sql, values: parsed.values }] },
      });
    },
  };
});

vi.mock('@erpx/workflow-server/public/command-assertions', () => ({
  assertion: (_db: unknown, key: string, step: string, condition: string, values: unknown[]) => {
    native.guardCalls.push({ key, step, condition, values });
    return {
      withContext() { return this; },
      async run() { return { results: [], success: true, meta: { changes: 1, duration: 0 } }; },
      async first() { return null; },
      async all() { return { results: [], success: true, meta: { changes: 1, duration: 0 } }; },
      async raw() { return []; },
    };
  },
}));

import {
  nativeRecordsFragmentReadAll,
  nativeRecordsGuard,
  nativeRecordsManufacturingSourceFragment,
  nativeRecordsReadPlan,
  RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX,
  RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX_UNENFORCED,
  RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS,
  RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS_UNENFORCED,
  RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF,
  RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF_UNENFORCED,
  RECORDS_GUARD_EMPLOYEE_REQUEST_OWNER_VERSION,
  RECORDS_GUARD_EMPLOYEE_REQUEST_VERSION,
  RECORDS_GUARD_SOURCE_POLICY_PMS_RECORD,
  RECORDS_RD_COMMERCE_ENTRYPOINT_LINKED_REQUEST,
  RECORDS_RD_EMPLOYEE_REQUEST_CHILDREN,
  RECORDS_RD_EMPLOYEE_REQUEST_EVENTS,
  RECORDS_RD_EMPLOYEE_REQUEST_ROW,
  RECORDS_RD_FLOW_ROUTING_DEFINITIONS_REQUEST,
  RECORDS_RD_FLOW_ROUTING_WORKFLOW_REQUESTS,
  RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
  RECORDS_RD_SOURCE_POLICY_ASSIGNMENT_GRANT,
  RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_RECORD,
  RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_REQUEST,
  RECORDS_RD_WORKFLOW_DOCUMENT_RECORD,
  RECORDS_RD_WORKFLOW_DOCUMENT_REQUEST,
} from '../../../modules/records/server/src/adapters/native-records-read';
import { nativeEmployeeRequestReadRepository } from '../../../modules/records/server/src/adapters/employee-requests-read';
import { workflowDocument, workflowDocumentPage } from '../../../modules/records/server/src/adapters/workflow-document-sources';
import { createFlowRoutingSourceRepository } from '../../../modules/records/server/src/adapters/workflow-flow-routing-facts';
import { commerceEntrypointRecordFacts } from '../../../modules/records/server/src/adapters/commerce-entrypoint-facts';
import { attachmentServiceRecordsFacts } from '../../../modules/records/server/src/adapters/attachments-service-facts';
import { commerceOwnerRequestSourceReadLocks } from '../../../modules/records/server/src/adapters/commerce-owner-sources';
import {
  recordsCallerUnitPlan,
  recordsCallerUnitStatement,
  RECORDS_PLAN_ATTACHMENT_VERSION_STEP,
  RECORDS_PLAN_LEGAL_APPROVAL_SOURCE_LOCK,
  RECORDS_PLAN_LEGAL_REQUEST_SOURCE_LOCK,
} from '../../../modules/records/server/src/adapters/native-caller-unit';
import { requestVersionGuard } from '../../../modules/records/server/src/adapters/employee-requests';
import type { EmployeeRequest } from '../../../modules/records/server/src/domain/employee-requests';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';

const rust = readFileSync(
  resolve(__dirname, '../../../modules/records/server/src/adapters/native_records_read_sql.rs'),
  'utf8',
);
const sql = rust.match(
  /const SQL_LEGAL_REQUEST_SOURCE_IMAGE: &str = r#"(.*?)"#;/s,
)?.[1];
const config = JSON.stringify({
  privateBaseUrl: 'http://127.0.0.1:3197',
  timeoutMs: 1000,
  holdings: [
    {
      origin: 'https://ezze-dev.jesadakorn.com',
      holdingSlug: 'ezze',
      holdingId: 'h004',
      companyId: 'ezze-co',
    },
  ],
});

describe('native Records command-plan client', () => {
  test('the Rust source image keeps the retired bytes', () => {
    expect(sql).toBeDefined();
    expect(createHash('sha256').update(sql!).digest('hex')).toBe(
      '563da7850c2613ca153973a90f28dc92bd5473e87e1f07c55a7d6a0220fdeb98',
    );
    expect(sql!.match(/SELECT /g)).toHaveLength(6);
    expect(sql!.match(/\?/g)).toHaveLength(2);
  });

  test('sends only the allow-listed kind and values, then returns the planned statement', async () => {
    const requests: { method: string; url: URL; headers: Headers; body: string | undefined }[] = [];
    const plan = await nativeRecordsReadPlan(
      config,
      RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
      ['request', 'company'],
      'ezze-co',
      async (method, url, headers, body) => {
        requests.push({ method, url, headers, body });
        return Response.json({
          data: { statements: [{ sql: sql!, values: ['request', 'company'] }] },
        });
      },
    );
    expect(plan.sql).toBe(sql);
    expect(plan.values).toEqual(['request', 'company']);
    expect(requests).toHaveLength(1);
    expect(requests[0].method).toBe('POST');
    expect(requests[0].url.pathname).toBe('/api/v1/holdings/ezze/records/command-plan');
    expect(requests[0].headers.get('host')).toBe('ezze-dev.jesadakorn.com');
    expect(requests[0].headers.get('origin')).toBe('https://ezze-dev.jesadakorn.com');
    expect(JSON.parse(requests[0].body!)).toEqual({
      kind: RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
      values: ['request', 'company'],
    });
  });

  test('fragment plans carry the runtimePredicate and reject unsafe fragments', async () => {
    const bodies: string[] = [];
    const fragment = 'TRUE AND x=?';
    const assembled =
      'SELECT module_id,id FROM workspace_records WHERE company_id=? AND TRUE AND x=?';
    const plan = await nativeRecordsReadPlan(
      config,
      'records_rd_workspace_list_company',
      ['c1', 'm1', 's1', 'x1'],
      'ezze-co',
      async (_method, _url, _headers, body) => {
        bodies.push(body ?? '');
        return Response.json({
          data: { statements: [{ sql: assembled, values: ['c1', 'm1', 's1', 'x1'] }] },
        });
      },
      fragment,
    );
    expect(plan.sql).toBe(assembled);
    expect(JSON.parse(bodies[0])).toEqual({
      kind: 'records_rd_workspace_list_company',
      values: ['c1', 'm1', 's1', 'x1'],
      runtimePredicate: fragment,
    });
    // Search fragment kinds carry moduleCount; clocked plans start WITH.
    const clockSql =
      'WITH finance_search_clock AS MATERIALIZED(SELECT 1 now_ms) SELECT module_id,id FROM workspace_records WHERE company_id=? AND TRUE AND module_id IN (?,?) AND title ILIKE ?';
    const searchPlan = await nativeRecordsReadPlan(
      config,
      'records_rd_workspace_search_clock_company',
      ['ezze-co', 'sales', 'crm', '%q%'],
      'ezze-co',
      async (_method, _url, _headers, body) => {
        bodies.push(body ?? '');
        return Response.json({
          data: { statements: [{ sql: clockSql, values: ['ezze-co', 'sales', 'crm', '%q%'] }] },
        });
      },
      fragment,
      2,
    );
    expect(searchPlan.sql).toBe(clockSql);
    expect(JSON.parse(bodies[bodies.length - 1])).toEqual({
      kind: 'records_rd_workspace_search_clock_company',
      values: ['ezze-co', 'sales', 'crm', '%q%'],
      runtimePredicate: fragment,
      moduleCount: 2,
    });
    for (const badCount of [0, 129, 1.5]) {
      await expect(
        nativeRecordsReadPlan(
          config,
          'records_rd_workspace_search_clock_company',
          ['ezze-co'],
          'ezze-co',
          async () => Response.json({ data: { statements: [{ sql: clockSql, values: ['ezze-co'] }] } }),
          fragment,
          badCount,
        ),
      ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
    }
    // Retirement: without the native config the fragment read fails closed
    // before any statement is prepared (no TS SQL path remains).
    const previous = process.env.ERPX_NATIVE_RECORDS_CONFIG;
    delete process.env.ERPX_NATIVE_RECORDS_CONFIG;
    try {
      const prepare = vi.fn(() => { throw new Error('prepare must not be called'); });
      await expect(
        nativeRecordsFragmentReadAll(
          'records_rd_workspace_list_company',
          ['m', 's', 'c'],
          fragment,
          'ezze-co',
          { prepare } as never,
        ),
      ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
      expect(prepare).not.toHaveBeenCalled();
    } finally {
      if (previous === undefined) delete process.env.ERPX_NATIVE_RECORDS_CONFIG;
      else process.env.ERPX_NATIVE_RECORDS_CONFIG = previous;
    }
    for (const unsafe of ['', 'TRUE; SELECT 1', 'x -- y', 'x/*y', 'x*/y']) {
      await expect(
        nativeRecordsReadPlan(
          config,
          'records_rd_workspace_list_company',
          ['c1'],
          'ezze-co',
          async () => Response.json({ data: { statements: [{ sql: assembled, values: ['c1'] }] } }),
          unsafe,
        ),
      ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
    }
  });

  test('fails closed on an unknown company, mismatched binds or a non-read statement', async () => {
    const reply = (value: unknown) => async () => Response.json(value);
    await expect(
      nativeRecordsReadPlan(config, RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE, ['r', 'c'], 'other', reply({})),
    ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
    await expect(
      nativeRecordsReadPlan(
        config,
        RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
        ['r', 'c'],
        'ezze-co',
        reply({ data: { statements: [{ sql: sql!, values: ['r', 'c', 'extra'] }] } }),
      ),
    ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
    await expect(
      nativeRecordsReadPlan(
        config,
        RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,
        ['r', 'c'],
        'ezze-co',
        reply({ data: { statements: [{ sql: 'DELETE FROM employee_requests', values: ['r', 'c'] }] } }),
      ),
    ).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
  });
});
const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const readRust = read('modules/records/server/src/adapters/native_records_read_sql.rs');
const guardRust = read('modules/records/server/src/adapters/native_records_guard_sql.rs');
const callerUnitRust = read('modules/records/server/src/adapters/caller_unit_plans.rs');
const callerUnitPlans = JSON.parse(read('modules/records/server/src/adapters/records-caller-unit-plans.json'));
const sha = (sql: string) => createHash('sha256').update(sql).digest('hex');

const literal = (source: string, name: string) => {
  const raw = new RegExp(`const ${name}: &str = r#"(.*?)"#;`, 's').exec(source)?.[1];
  if (raw !== undefined) return raw;
  return new RegExp(`const ${name}: &str =\\s*\\n?\\s*"(.*?)";`, 's').exec(source)?.[1];
};

const sqlOracle = [
  ['SQL_EMPLOYEE_REQUEST_ROW', '674e1a56dee56828348221ec92c70be361f46d29144f2aad326153215b3cbc42'],
  ['SQL_EMPLOYEE_REQUEST_EVENTS', '3f17e32c7047e42c0dbee48d14a2581d4ba029dfd5a37f08f9618c845b983f0b'],
  ['SQL_EMPLOYEE_REQUEST_CHILDREN', 'fb582b0beb8167716a4bf81d7686ee664b72d33e4c62a7c480693d07be912f60'],
  ['SQL_WORKFLOW_DOCUMENT_REQUEST', '45037b595554987832a840899bd3b4756ed5f9d60d33193103be0f33348ce990'],
  ['SQL_WORKFLOW_DOCUMENT_RECORD', '4c0abadd31f9783d014f221fa5f1edb985c287158cfce5a3aa34cd7ba522e9ec'],
  ['SQL_WORKFLOW_DOCUMENT_PAGE_REQUEST', '6bcdee977dcd75cfcf537150da2f5259a6d61dfe84c1db50ad3ee06d27ee20d9'],
  ['SQL_WORKFLOW_DOCUMENT_PAGE_RECORD', '0fc876d261278001055b75dca14e716aa66f96ac69df40563b6debc74b64a888'],
  ['SQL_FLOW_ROUTING_WORKFLOW_REQUESTS', '6535189ab211a216e48fb5cdf173121ab716294780ba44d33d04fe73fec6dc84'],
  ['SQL_FLOW_ROUTING_DEFINITIONS_REQUEST', 'e0e433c3a1633101464928130d656cecdcb958b50ad1b7545825bad054bae325'],
  ['SQL_SOURCE_POLICY_ASSIGNMENT_GRANT', '562bd331031f06271097fcbfb43ad6c4749020a4be9216a823828c39e30bc3d7'],
  ['SQL_WORKSPACE_RECORD_COMPANY', '968f831451ec78cab464c0e713695d4d0f0019e2075a5ba4f108d29040d6a874'],
  ['SQL_WORKSPACE_RECORD_BRANCH', '4b20d343451f878c497d20f720345c7c8c5603d0d938747d5b61d03135486c4b'],
  ['SQL_WORKSPACE_RECORD_DEPARTMENT', 'ac31b9eefeb12ae72c40556d6d668f2ea308086cdb00d55e6cf8cf8115f9c32b'],
  ['SQL_COMMERCE_ENTRYPOINT_LINKED_REQUEST', '775ab114fdb19239af2513113af63504f310f658e54f128f92fea600f6bd6fb9'],
] as const;

const guardOracle = [
  ['SQL_GUARD_EMPLOYEE_REQUEST_VERSION', 'c6c6cc7e1b38f078a315c149ebec63c3841b7115104382a2d962e24c9464a74b'],
  ['SQL_GUARD_EMPLOYEE_REQUEST_OWNER_VERSION', 'f535586f2cb9c008beeaa10a9907968d235228f9262957c39efac354bacf99bd'],
  ['SQL_GUARD_SOURCE_POLICY_PMS_RECORD', '749189cd0c1641adf9b0f83b7bf18d5953861e6819df59db31b6deee1a379c8c'],
] as const;

const fakeDb = () => {
  const bound: { sql: string; values: unknown[] }[] = [];
  const db = {
    prepare(sql: string) {
      return {
        bind(...values: unknown[]) { bound.push({ sql, values }); return this; },
        async first() { return { row: 1 }; },
        async all() { return { results: [{ row: 1 }], success: true, meta: { changes: 0, duration: 0 } }; },
        async run() { return { results: [], success: true, meta: { changes: 1, duration: 0 } }; },
        async raw() { return []; },
      };
    },
    batch: async () => [],
    exec: async () => ({ count: 0, duration: 0 }),
  };
  return { db, bound };
};

const actor = {
  companyId: 'company', assignmentId: 'assignment', userId: 'user', role: 'holding_owner',
  branchId: null, departmentId: null, holdingId: 'holding', holdingSlug: 'acme',
} as WorkContext;

describe('Records native owner read expansion', () => {
  const original = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  beforeEach(() => {
    native.calls = [];
    native.guardCalls = [];
    native.sql = 'SELECT 1 AS row';
    process.env.ERPX_NATIVE_RECORDS_CONFIG = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44997',
      timeoutMs: 1000,
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'holding', companyId: 'company' }],
    });
  });
  afterEach(() => {
    if (original === undefined) delete process.env.ERPX_NATIVE_RECORDS_CONFIG;
    else process.env.ERPX_NATIVE_RECORDS_CONFIG = original;
    vi.restoreAllMocks();
  });

  it('pins every new owner literal to the retired bytes', () => {
    for (const [name, oracle] of sqlOracle) {
      const sql = literal(readRust, name);
      expect(sql, name).toBeDefined();
      expect(sha(sql!), name).toBe(oracle);
    }
    for (const [name, oracle] of guardOracle) {
      const sql = literal(guardRust, name);
      expect(sql, name).toBeDefined();
      expect(sha(sql!), name).toBe(oracle);
    }
  });

  it('plans employee-request rows, events and children with unchanged binds', async () => {
    const { db, bound } = fakeDb();
    const repository = nativeEmployeeRequestReadRepository(db as never);
    expect(await repository.readReadEmployeeRequestRow('request', 'company')).toEqual({ row: 1 });
    expect(await repository.readEmployeeRequestDetailEvents('request', 'company')).toMatchObject({ results: [{ row: 1 }] });
    expect(await repository.readEmployeeRequestDetailChildren('request', 'company')).toMatchObject({ results: [{ row: 1 }] });
    expect(native.calls.map(call => call.kind)).toEqual([
      RECORDS_RD_EMPLOYEE_REQUEST_ROW,
      RECORDS_RD_EMPLOYEE_REQUEST_EVENTS,
      RECORDS_RD_EMPLOYEE_REQUEST_CHILDREN,
    ]);
    expect(bound.map(entry => entry.values)).toEqual([
      ['request', 'company'],
      ['request', 'company'],
      ['request', 'company'],
    ]);
  });

  it('plans workflow documents and flow routing with unchanged binds', async () => {
    const { db } = fakeDb();
    expect(await workflowDocument(db as never, 'request', 'company', 'request-1')).toEqual({ row: 1 });
    expect(await workflowDocument(db as never, 'record', 'company', 'record-1')).toEqual({ row: 1 });
    expect(await workflowDocumentPage(db as never, 'request', 'company', 'after-1')).toMatchObject({ results: [{ row: 1 }] });
    expect(await workflowDocumentPage(db as never, 'record', 'company', 'after-2')).toMatchObject({ results: [{ row: 1 }] });
    const flow = createFlowRoutingSourceRepository(db as never);
    expect(await flow.readWorkflowRequests('company')).toMatchObject({ results: [{ row: 1 }] });
    expect(await flow.readDefinitionsRequest(7, 'company')).toEqual({ row: 1 });
    expect(native.calls).toEqual([
      { kind: RECORDS_RD_WORKFLOW_DOCUMENT_REQUEST, values: ['company', 'request-1'] },
      { kind: RECORDS_RD_WORKFLOW_DOCUMENT_RECORD, values: ['company', 'record-1'] },
      { kind: RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_REQUEST, values: ['company', 'after-1'] },
      { kind: RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_RECORD, values: ['company', 'after-2'] },
      { kind: RECORDS_RD_FLOW_ROUTING_WORKFLOW_REQUESTS, values: ['company'] },
      { kind: RECORDS_RD_FLOW_ROUTING_DEFINITIONS_REQUEST, values: [7, 'company'] },
    ]);
  });

  it('plans manufacturing source fragments with 8 enforced binds or 0 unenforced', async () => {
    const binds = ['dept-1', 'branch-1', 'branch-1', 'assignment-1', 'user-1', 'holding_owner', 'assignment-1', '["manufacturing"]'];
    const enforced: [string, string][] = [
      [RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS, '(NOT (EXISTS(SELECT 1 FROM (SELECT id FROM manufacturing_specifications UNION ALL '],
      [RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF, "(NOT (staff_notifications.record_type IN ('manufacturing_spec','manufacturing_order','production_run','planning_scenario','planning_recommendation') OR EXISTS(WITH "],
      [RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX, "(NOT (e.source_type IN ('manufacturing_spec','manufacturing_order','production_run','planning_scenario','planning_recommendation') OR EXISTS(WITH "],
    ];
    for (const [kind, head] of enforced) {
      native.sql = `${head}????????`;
      expect(await nativeRecordsManufacturingSourceFragment(kind, binds, 'company')).toEqual({ where: native.sql, args: binds });
    }
    for (const kind of [
      RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS_UNENFORCED,
      RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF_UNENFORCED,
      RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX_UNENFORCED,
    ]) {
      native.sql = 'TRUE';
      expect(await nativeRecordsManufacturingSourceFragment(kind, [], 'company')).toEqual({ where: 'TRUE', args: [] });
    }
    expect(native.calls.map(call => call.kind)).toEqual([...enforced.map(([kind]) => kind), RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS_UNENFORCED, RECORDS_FRAG_MANUFACTURING_SOURCE_STAFF_UNENFORCED, RECORDS_FRAG_MANUFACTURING_SOURCE_INBOX_UNENFORCED]);
    expect(native.calls.slice(0, 3).map(call => call.values)).toEqual([binds, binds, binds]);
    await expect(nativeRecordsManufacturingSourceFragment(RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS, [...binds.slice(0, 2), 'branch-2', ...binds.slice(3)], 'company')).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
    await expect(nativeRecordsManufacturingSourceFragment(RECORDS_FRAG_MANUFACTURING_SOURCE_RECORDS_UNENFORCED, binds, 'company')).rejects.toMatchObject({ status: 503, code: 'NATIVE_RECORDS_READ_UNAVAILABLE' });
  });

  it('plans the commerce entrypoint and workspace-record scope variants', async () => {
    const { db } = fakeDb();
    expect(await commerceEntrypointRecordFacts(db as never).linkedRequest('company', 'order-1')).toEqual({ row: 1 });
    expect(native.calls[0]).toEqual({
      kind: RECORDS_RD_COMMERCE_ENTRYPOINT_LINKED_REQUEST,
      values: ['company', 'order-1'],
    });
    const recordsSource = read('modules/records/server/src/adapters/records.ts');
    expect(recordsSource).toContain('RECORDS_RD_WORKSPACE_RECORD_COMPANY');
    expect(recordsSource).toContain('RECORDS_RD_WORKSPACE_RECORD_BRANCH');
    expect(recordsSource).toContain('RECORDS_RD_WORKSPACE_RECORD_DEPARTMENT');
  });

  it('plans caller-unit guards through the native assertion path', async () => {
    const { db } = fakeDb();
    const request = { id: 'request', company_id: 'company', version: 3, state: 'draft', evidence_version: 2 } as EmployeeRequest;
    await requestVersionGuard(db as never, 'command-key', request).run();
    expect(native.calls[0]?.kind).toBe(RECORDS_GUARD_EMPLOYEE_REQUEST_VERSION);
    expect(native.guardCalls[0]).toMatchObject({
      key: 'command-key',
      step: 'request-version',
      condition: native.sql,
      values: ['request', 'company', 3, 'draft', 2],
    });

    await attachmentServiceRecordsFacts(db as never).versionGuard('owner-key', 'employee_request', 'request', actor, 3, 0)!
      .run();
    expect(native.calls[1]?.kind).toBe(RECORDS_GUARD_EMPLOYEE_REQUEST_OWNER_VERSION);
    expect(native.guardCalls[1]).toMatchObject({
      values: ['request', 'company', 3],
    });
    expect(await nativeRecordsGuard(db as never, 'company', RECORDS_GUARD_EMPLOYEE_REQUEST_VERSION, 'k', 's', ['r', 'c', 1, 's', 1]).run())
      .toMatchObject({ success: true });
    expect(native.calls[2]?.kind).toBe(RECORDS_GUARD_EMPLOYEE_REQUEST_VERSION);
  });

  it('keeps the source-policy grant and read-side SQL out of TypeScript', () => {
    const policy = read('modules/records/server/src/adapters/source-record-policy.ts');
    expect(policy).toContain('RECORDS_RD_SOURCE_POLICY_ASSIGNMENT_GRANT');
    expect(policy).toContain('[a.assignmentId, a.companyId, a.userId, a.role, now, now]');
    expect(policy).toContain('RECORDS_GUARD_SOURCE_POLICY_PMS_RECORD');
    expect(policy).toContain('nativeRecordsGuard(database, a.companyId, RECORDS_GUARD_SOURCE_POLICY_PMS_RECORD, key, step, [source.id, a.companyId, source.version, a.userId, a.assignmentId])');
    expect(policy).not.toContain('projectionSourceGuardSql(pmsSourcesSql');
    expect(policy).not.toContain('identity_accessProjectionSources');
    for (const path of [
      'modules/records/server/src/adapters/employee-requests-read.ts',
      'modules/records/server/src/adapters/workflow-document-sources.ts',
      'modules/records/server/src/adapters/workflow-flow-routing-facts.ts',
      'modules/records/server/src/adapters/commerce-entrypoint-facts.ts',
    ]) {
      const source = read(path);
      expect(source, path).not.toMatch(/\.prepare\(|\.bind\(|SELECT /);
    }
  });

  it('retires the fixed attachment CAS step and source locks to the closed caller-unit contract', async () => {
    expect(callerUnitPlans).toEqual({
      attachmentVersionStep: 'UPDATE employee_requests SET version=version+1,updated_at=? WHERE id=? AND version=?',
      commerceOwnerSourceLock: 'LOCK TABLE employee_requests IN SHARE ROW EXCLUSIVE MODE',
      legalRequestSourceLock: 'LOCK TABLE employee_requests,employee_request_events IN SHARE ROW EXCLUSIVE MODE',
      legalApprovalSourceLock: 'LOCK TABLE approval_instances,approval_steps,approval_decisions IN SHARE ROW EXCLUSIVE MODE',
    });
    expect(callerUnitRust).toContain('include_str!("records-caller-unit-plans.json")');
    expect(recordsCallerUnitPlan(RECORDS_PLAN_ATTACHMENT_VERSION_STEP, [42, 'request', 3])).toEqual({
      sql: callerUnitPlans.attachmentVersionStep,
      values: [42, 'request', 3],
    });
    expect(() => recordsCallerUnitPlan(RECORDS_PLAN_ATTACHMENT_VERSION_STEP, [42])).toThrow('RECORDS_CALLER_UNIT_PLAN_INVALID');
    expect(() => recordsCallerUnitPlan(RECORDS_PLAN_LEGAL_REQUEST_SOURCE_LOCK, ['extra'])).toThrow('RECORDS_CALLER_UNIT_PLAN_INVALID');

    const { db, bound } = fakeDb();
    const step = attachmentServiceRecordsFacts(db as never).versionStep('employee_request', 'request', 3, 42);
    expect(step).not.toBeNull();
    await step!.run();
    expect(bound).toEqual([{ sql: callerUnitPlans.attachmentVersionStep, values: [42, 'request', 3] }]);
    expect(attachmentServiceRecordsFacts(db as never).versionStep('unknown', 'request', 3, 42)).toBeNull();

    bound.length = 0;
    for (const lock of [
      recordsCallerUnitStatement(db as never, RECORDS_PLAN_LEGAL_REQUEST_SOURCE_LOCK),
      recordsCallerUnitStatement(db as never, RECORDS_PLAN_LEGAL_APPROVAL_SOURCE_LOCK),
      ...commerceOwnerRequestSourceReadLocks(db as never),
    ]) await lock.run();
    expect(bound).toEqual([
      { sql: callerUnitPlans.legalRequestSourceLock, values: [] },
      { sql: callerUnitPlans.legalApprovalSourceLock, values: [] },
      { sql: callerUnitPlans.commerceOwnerSourceLock, values: [] },
    ]);
    for (const path of [
      'modules/records/server/src/adapters/attachments-service-facts.ts',
      'modules/records/server/src/adapters/commerce-owner-sources.ts',
      'modules/files/server/src/adapters/employee-evidence-read.ts',
      'modules/legal/server/src/adapters/evidence-attachment-read.ts',
    ]) {
      expect(read(path), path).not.toMatch(/LOCK TABLE|version=version\+1|\.prepare\(/);
    }
  });
});

describe('legal attachment callers bind directly to the Records plan bridge', () => {
  const readRepo = (path: string) => readFileSync(resolve(__dirname, '../../..', path), 'utf8');

  it('plans the employee_request image in both TS callers with the unchanged binds', () => {
    const employee = readRepo('modules/files/server/src/adapters/employee-evidence-read.ts');
    const legal = readRepo('modules/legal/server/src/adapters/evidence-attachment-read.ts');
    for (const [name, source, binds] of [
      ['employee-evidence-read', employee, '[id,companyId],companyId,database'],
      ['evidence-attachment-read', legal, '[source.ownerId,actor.companyId],actor.companyId,database'],
    ] as const) {
      expect(source, name).toContain(
        `nativeRecordsReadFirst<string>(RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,${binds},'image')`,
      );
      expect(source, name).toContain("from '@erpx/records-server/public/native-records-read'");
      expect(source, name).toContain("from '@erpx/records-server/public/native-caller-unit'");
      expect(source, name).toContain('recordsCallerUnitStatement(database,RECORDS_PLAN_LEGAL_REQUEST_SOURCE_LOCK)');
      expect(source, name).toContain('recordsCallerUnitStatement(database,RECORDS_PLAN_LEGAL_APPROVAL_SOURCE_LOCK)');
      expect(source, name).not.toContain('@erpx/records-server/public/legal-attachment-read-sources');
      expect(source, name).not.toContain('legalRequestAttachmentSource');
      expect(source, name).not.toContain('LOCK TABLE');
      expect(source, name).not.toContain('SELECT ');
    }
  });

  it('retires the Records legal-attachment wrapper and its package exports', () => {
    expect(existsSync(resolve(__dirname, '../../../modules/records/server/src/adapters/legal-attachment-read-sources.ts'))).toBe(false);
    expect(existsSync(resolve(__dirname, '../../../modules/records/server/src/public/legal-attachment-read-sources.ts'))).toBe(false);
    const pkg = readRepo('modules/records/server/package.json');
    expect(pkg).not.toContain('legal-attachment-read-sources');
    expect(pkg).toContain('"./public/native-records-read"');
    expect(pkg).toContain('"./public/native-caller-unit"');
  });

  it('keeps the TS content orchestration until composition mounts the content_owner kinds', () => {
    // BLOCKED (lead-only): platform/composition content_owner has no
    // employee_request / legal-preservation kind, so service.ts cannot yet
    // fail closed to a native signed reader like supplier_bill/brand.
    const service = readRepo('modules/files/server/src/adapters/attachments/service.ts');
    expect(service).toContain('hasLegalEvidenceAttachmentReadParent(db)');
    expect(service).toContain('withLegalEvidenceAttachmentContentRead(db,actor,linkId,selected,read,authorize)');
    expect(service).toContain('isEmployeeEvidenceAttachmentType(selected.targetType)');
    expect(service).toContain('withEmployeeEvidenceAttachmentContentRead(db,actor,linkId,selected,read,authorize)');
  });
});
