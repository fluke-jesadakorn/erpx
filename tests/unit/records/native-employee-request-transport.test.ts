import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));

import {
  nativeEmployeeRequestAct,
  nativeEmployeeRequestSave,
} from '@erpx/records-ui/adapters/server/native-employee-request-save';

const actor = {
  holdingSlug: 'acme',
  holdingId: 'h001',
  companyId: 'acme-co',
  userId: 'u1',
  assignmentId: 'a1',
  authority: { sessionId: 's1', revision: 7, assignmentVersion: 3 },
  iam: { permissions: ['records.read'] },
  scope: {
    kind: 'branch',
    holdingId: 'h001',
    holdingSlug: 'acme',
    holdingName: 'Acme',
    companyId: 'acme-co',
    branchId: 'b1',
    branchSlug: 'branch-one',
    branchName: 'Branch One',
  },
} as unknown as WorkContext;

const receipt = { id: 'request-1', version: 2, state: 'in_progress' };

beforeEach(() => {
  process.env.ERPX_NATIVE_RECORDS_CONFIG = JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:45993',
    timeoutMs: 1000,
    holdings: [
      {
        origin: 'https://acme.jesadakorn.com',
        holdingSlug: 'acme',
        holdingId: 'h001',
        companyId: 'acme-co',
      },
    ],
  });
});
afterEach(() => {
  delete process.env.ERPX_NATIVE_RECORDS_CONFIG;
  vi.unstubAllGlobals();
});

function stub() {
  const calls: { url: URL; init: RequestInit }[] = [];
  vi.stubGlobal('fetch', vi.fn(async (url: URL, init: RequestInit) => {
    calls.push({ url, init });
    return new Response(JSON.stringify({ data: receipt, context: {} }), {
      status: 200,
      headers: { 'content-type': 'application/json' },
    });
  }));
  return calls;
}

it('sends the full draft schema to the native save path', async () => {
  const calls = stub();
  const input = {
    kind: 'service',
    category: 'it',
    title: 'Access',
    description: 'Need access',
    location: 'Office',
    impact: 'normal',
    branchId: 'b1',
    departmentId: null,
    neededDate: '',
    currency: '',
    items: [],
    parentRequestId: null,
    expectedVersion: 1,
  };
  await expect(nativeEmployeeRequestSave(actor, null, input, 'request:save-1', null)).resolves.toEqual(receipt);
  expect(calls[0]!.url.pathname).toBe('/api/v1/holdings/acme/requests');
  expect(JSON.parse(String(calls[0]!.init.body))).toEqual(input);
});

it('sends only the owner action fields and the request path', async () => {
  const calls = stub();
  await expect(
    nativeEmployeeRequestAct(
      actor,
      'request-1',
      {
        action: 'resolve',
        expectedVersion: 2,
        note: 'Received',
        assetReference: '',
        override: false,
        assigneeUserId: null,
        teamId: null,
        approverUserId: null,
        purchaseOrderId: null,
        attachmentSetIds: ['set-1'],
      } as never,
      'request:act-1',
      null,
    ),
  ).resolves.toEqual(receipt);
  expect(calls[0]!.url.pathname).toBe('/api/v1/holdings/acme/requests/request-1/actions');
  expect(JSON.parse(String(calls[0]!.init.body))).toEqual({
    action: 'resolve',
    expectedVersion: 2,
    note: 'Received',
    assetReference: '',
    assigneeUserId: null,
    teamId: null,
    purchaseOrderId: null,
    override: false,
    approverUserId: null,
  });
});
