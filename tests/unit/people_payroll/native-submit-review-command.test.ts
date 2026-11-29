import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
vi.mock('server-only', () => ({}));
import {
  nativePpCommand,
  nativePpStatement,
  nativePpWriteOf,
} from '../../../modules/people-payroll/server/src/adapters/native-people-payroll-command';
import { readFileSync } from 'node:fs';

const actor = {
  userId: 'user-1',
  holdingId: 'holding-1',
  holdingSlug: 'acme',
  companyId: 'company-1',
  assignmentId: 'assignment-1',
  role: 'payroll_preparer',
  authority: { revision: 3, assignmentVersion: 2 },
  iam: { permissions: ['payroll.prepare'] },
} as any;

const fingerprint = 'a'.repeat(64);
const result = { id: 'run-1', status: 'in_review', version: 4, submittedBy: 'user-1', inputDigest: 'digest' };
const authority = { role: 'payroll_preparer', assignmentId: 'assignment-1', companyId: 'company-1' };

describe('native submit-review command envelope', () => {
  const original = process.env.ERPX_NATIVE_PEOPLE_PAYROLL_CONFIG;
  const fetchMock = vi.fn();

  beforeEach(() => {
    process.env.ERPX_NATIVE_PEOPLE_PAYROLL_CONFIG = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44971',
      timeoutMs: 1000,
      holdings: [{ origin: 'https://acme.example.test', holdingSlug: 'acme', holdingId: 'holding-1', companyId: 'company-1' }],
    });
    fetchMock.mockReset();
    fetchMock.mockResolvedValue(new Response(JSON.stringify({ data: { kind: 'pp_payroll_readiness_stmt_1', rows: 1 }, context: { companyId: 'company-1' } }), { status: 200, headers: { 'content-type': 'application/json' } }));
    vi.stubGlobal('fetch', fetchMock);
  });

  afterEach(() => {
    if (original === undefined) delete process.env.ERPX_NATIVE_PEOPLE_PAYROLL_CONFIG;
    else process.env.ERPX_NATIVE_PEOPLE_PAYROLL_CONFIG = original;
    vi.unstubAllGlobals();
  });

  it('posts the workflow receipt fields with the allow-listed statement', async () => {
    await nativePpCommand(actor, 'pp_payroll_readiness_stmt_1', ['user-1', 'digest', 1, 2, 'run-1', 'company-1', 3], 'review-key-1', 99, {
      operation: 'people.payroll.submit-review',
      recordId: 'run-1',
      requestHash: fingerprint,
      result,
      authority,
    });
    expect(fetchMock).toHaveBeenCalledTimes(1);
    const [url, init] = fetchMock.mock.calls[0] as [URL, RequestInit];
    expect(String(url)).toBe('http://127.0.0.1:44971/api/v1/holdings/acme/people-payroll/native-command');
    expect((init.headers as Record<string, string>)['idempotency-key']).toBe('review-key-1');
    expect((init.headers as Record<string, string>)['x-erpx-context-user']).toBe('user-1');
    const body = JSON.parse(init.body as string);
    expect(body.kind).toBe('pp_payroll_readiness_stmt_1');
    expect(body.operation).toBe('people.payroll.submit-review');
    expect(body.recordId).toBe('run-1');
    expect(body.requestHash).toBe(fingerprint);
    expect(body.result).toEqual(result);
    expect(body.authority).toEqual(authority);
  });

  it('fails closed on an invalid request hash without a request', async () => {
    await expect(nativePpCommand(actor, 'pp_payroll_readiness_stmt_1', ['x'], 'review-key-2', 1, {
      operation: 'people.payroll.submit-review',
      recordId: 'run-1',
      requestHash: 'not-a-digest',
      result,
      authority,
    })).rejects.toMatchObject({ code: 'NATIVE_PEOPLE_PAYROLL_UNAVAILABLE' });
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('marks only owner-native writes inside a prepared effect list', () => {
    expect(nativePpWriteOf(nativePpStatement('pp_payroll_readiness_stmt_1').bind('user-1', 1))).toEqual({
      kind: 'pp_payroll_readiness_stmt_1',
      values: ['user-1', 1],
    });
    expect(nativePpWriteOf({ run: async () => ({}) })).toBeNull();
  });

  it('keeps the caller-unit guards and removes the TS writer wiring', () => {
    const source = readFileSync(
      new URL('../../../modules/people-payroll/server/src/adapters/payroll-readiness.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('executeCommand(');
    expect(source).toContain('nativePpCommand(');
    expect(source).toContain('workContextGuards(database,actor,key)');
    expect(source).toContain('iamMutationGuards(database,actor,key)');
    expect(source).toContain('workflowAssignmentGuard(database,actor,key)');
    expect(source).toContain('prepareOwnerCommandStatements(database,actor,key,operation,input,id,_version,effects)');
    expect(source).toContain("nativePpStatement('pp_payroll_readiness_stmt_1')");
    expect(source).toContain('requestHash');
  });

  it('keeps every other-liability remittance guard on the caller unit', () => {
    const source = readFileSync(
      new URL('../../../modules/people-payroll/server/src/adapters/payroll-other-remittance.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('executeCommand(');
    expect(source).toContain('nativePpCommand(');
    expect(source).toContain("nativePpStatement('pp_payroll_other_remittance_stmt_1')");
    expect(source).toContain('payroll.liability.remit');
    expect(source).toContain('workContextGuards(database,actor,key)');
    expect(source).toContain('iamMutationGuards(database,actor,key)');
    expect(source).toContain('workflowAssignmentGuard(database,actor,key)');
    expect(source).toContain('prepareOwnerCommandStatements(database,actor,key,operation,input,id,version,effects)');
    expect(source).toContain('requestHash');
    expect(source).toContain('retainPayrollOtherRemittance(database,actor,runId,input,key,plan)');
  });

  it('keeps the evaluation-AI queue commit on one allow-listed native write', () => {
    const source = readFileSync(
      new URL('../../../modules/people-payroll/server/src/adapters/people-evaluation-ai.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('executeCommand');
    expect(source).toContain('nativePpCommand(');
    expect(source).toContain("nativePpStatement('pp_people_evaluation_ai_stmt_1')");
    expect(source).not.toContain('commit:(...args)=>executeCommand');
    expect(source).toContain('commit:(...args)=>nativeCommit(database,...args)');
    expect(source).toContain('workContextGuards(database,actor,key)');
    expect(source).toContain('iamMutationGuards(database,actor,key)');
    expect(source).toContain('workflowAssignmentGuard(database,actor,key)');
    expect(source).toContain('aiSnapshotGuard');
    expect(source).toContain('requestHash');
  });
});
