import { beforeEach, expect, it, vi } from "vitest";

const state = vi.hoisted(() => ({
  calls: [] as string[],
  status: vi.fn(),
  nativeWithdraw: vi.fn(),
  native: vi.fn(),
  nativeBind: vi.fn(),
  writer: vi.fn(),
  journalOwner:vi.fn(),
  paymentOwner:vi.fn(),
  journalNative:vi.fn(),
  bind: vi.fn(),
  write: { name: "holding-write", prepare: () => ({ bind: () => ({ first: async () => null }) }) },
}));

vi.mock("@erpx/files-server/public/field-file-writer-owner",()=>({fieldFileWriterOwner:state.writer,fieldJournalFileOwner:state.journalOwner,servicePaymentFileOwner:state.paymentOwner}));
vi.mock("../../../platform/workplace/src/lib/native-field-family",()=>({
 nativeFinanceJournalFiles:state.journalNative,
 nativeFinancePaymentFiles:vi.fn(),
 nativeFieldFamilyCommand:async(request:Request,actor:unknown,kind:string,id:string,command:unknown)=>Response.json({data:await(kind==='bind'?state.nativeBind:state.native)(request,actor,id,command)},{headers:{'Cache-Control':'private, no-store'}}),
}));
vi.mock("@erpx/files-server/public/project-attachment",()=>({projectAttachmentTarget:async()=>null}));
vi.mock("@erpx/files-server/public/app-attachment-sources",()=>({appAttachmentSources:()=>({compatibilitySet:async()=>false})}));

vi.mock("@erpx/files-server/public/attachments/service", () => ({
  attachmentLinkStatus: state.status,
  bindRecordAttachmentSet: state.bind,
}));

vi.mock("@erpx/files-server/public/native-attachments", () => ({
  nativeAttachmentCommandConfiguration: (raw: string) => JSON.parse(raw),
  nativeAttachmentCommandFailure: (error: unknown) =>
    (error as { nativeFailure?: unknown })?.nativeFailure,
  createNativeAttachmentCommandClient: () => ({ withdraw: state.nativeWithdraw }),
}));

vi.mock("@erpx/identity-access-server/public/authorization", () => ({
  requireWorkContext: async () => ({
    holdingId: "h001",
    holdingSlug: "acme",
    companyId: "acme-co",
    userId: "requester",
    branchId: null,
    departmentId: null,
    assignmentId: "assignment-requester",
    role: "requester",
    assignmentScope: "holding",
    scope: { kind: "holding" },
    authority: { revision: 7, assignmentVersion: 3 },
    modules: ["records"],
    iam: { permissions: ["records.read", "records.write"] },
  }),
}));

vi.mock("@erpx/manage-erpx-server/public/public-origin", () => ({
  requestPublicOrigin: () => "https://dev-erpx.example.test",
}));

vi.mock("@erpx/platform-runtime-server/public/runtime", () => ({
  holdingResources: async () => ({ write: state.write }),
}));

import { POST } from "@erpx/platform-workplace/routes/api/v1/holdings/[holdingSlug]/attachment-links/[linkId]/withdraw/route";
import { POST as bindPost } from "@erpx/platform-workplace/routes/api/v1/holdings/[holdingSlug]/attachment-sets/[setId]/bind/route";
import { ApiError } from "@erpx/platform-runtime-server/public/http";

beforeEach(() => {
  state.calls = [];
  process.env.ERPX_NATIVE_ATTACHMENT_COMMAND_CONFIG = JSON.stringify({
    privateBaseUrl: "http://127.0.0.1:44993",
    timeoutMs: 1000,
    holdings: [
      { origin: "https://dev-erpx.example.test", holdingSlug: "acme", holdingId: "h001" },
    ],
  });
  state.journalOwner.mockReset().mockResolvedValue(false);
  state.paymentOwner.mockReset().mockResolvedValue(false);
  state.journalNative.mockReset().mockImplementation(async()=>Response.json({data:{setId:"set-1",version:5,manifest:[]}}));
  state.writer.mockReset().mockResolvedValue("legacy");
  state.native.mockReset().mockResolvedValue(undefined);
  state.nativeBind.mockReset().mockResolvedValue(undefined);
  state.bind.mockReset().mockResolvedValue({setId:'set-1',version:5,manifest:[]});
  state.nativeWithdraw.mockReset().mockImplementation(async () => {
    state.calls.push("native-withdraw");
    return {
      linkId: "link-1",
      setId: "set-1",
      sourceId: "source-1",
      sourceState: "available",
      linkState: "withdrawn",
      scan: { attempts: 1, lastResult: "clean", lastError: null, signature: null, definitionUpdatedAt: null, scannedAt: 10 },
      previewAvailable: true,
      bindable: false,
      expiresAt: 20,
      boundAt: null,
      withdrawnAt: 30,
    };
  });
  state.status.mockReset().mockImplementation(async () => {
    state.calls.push("status");
    return {
      linkId: "link-1",
      setId: "set-1",
      sourceId: "source-1",
      sourceState: "available",
      linkState: "withdrawn",
      scan: { attempts: 1, lastResult: "clean", lastError: null, scannedAt: 10 },
      previewAvailable: true,
      bindable: false,
      expiresAt: 20,
      boundAt: null,
      withdrawnAt: 30,
    };
  });
});

it('keeps native bind failure closed and retains the unselected bind route',async()=>{
 const request=()=>new Request('https://dev-erpx.example.test/api/v1/holdings/acme/attachment-sets/set-1/bind',{method:'POST',headers:{origin:'https://dev-erpx.example.test','idempotency-key':'bind-key-001','content-type':'application/json'},body:'{"expectedTargetVersion":4}'}),ctx={params:Promise.resolve({holdingSlug:'acme',setId:'set-1'})};
 state.writer.mockResolvedValueOnce('field');state.nativeBind.mockRejectedValueOnce(new ApiError(503,'NATIVE_ATTACHMENT_UNAVAILABLE','Unavailable'));expect((await bindPost(request(),ctx)).status).toBe(503);expect(state.bind).not.toHaveBeenCalled();
 expect((await bindPost(request(),ctx)).status).toBe(200);expect(state.bind).toHaveBeenCalledOnce();
 state.bind.mockClear();state.writer.mockResolvedValueOnce('field');state.nativeBind.mockResolvedValueOnce({setId:'set-1',version:5,manifest:[]});const selected=await bindPost(request(),ctx);expect(selected.status).toBe(200);expect(state.nativeBind).toHaveBeenLastCalledWith(expect.any(Request),expect.any(Object),'set-1',{key:'bind-key-001',body:'{"expectedTargetVersion":4}',expectedVersion:4});expect(state.bind).not.toHaveBeenCalled();
});

it("returns the post-withdraw status contract consumed by AttachmentPanel", async () => {
  const request = new Request("https://dev-erpx.example.test/api/v1/holdings/acme/attachment-links/link-1/withdraw", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "Idempotency-Key": "withdraw-001",
      Origin: "https://dev-erpx.example.test",
    },
    body: JSON.stringify({ reason: "Replace the incorrect photo" }),
  });
  const response = await POST(request, {
    params: Promise.resolve({ holdingSlug: "acme", linkId: "link-1" }),
  });

  expect(response.status).toBe(200);
  expect(response.headers.get("cache-control")).toBe("private, no-store");
  expect(state.calls).toEqual(["native-withdraw"]);
  expect(state.nativeWithdraw).toHaveBeenCalledWith(
    request.headers,
    expect.objectContaining({
      holdingId: "h001",
      holdingSlug: "acme",
      companyId: "acme-co",
      userId: "requester",
      authority: { revision: 7, assignmentVersion: 3 },
    }),
    "acme",
    "link-1",
    { reason: "Replace the incorrect photo", key: "withdraw-001" },
  );
  expect(state.status).not.toHaveBeenCalled();
  await expect(response.json()).resolves.toMatchObject({
    data: { linkId: "link-1", sourceState: "available", linkState: "withdrawn", withdrawnAt: 30 },
  });
});

it("fails closed without the native command configuration", async () => {
  delete process.env.ERPX_NATIVE_ATTACHMENT_COMMAND_CONFIG;
  const response = await POST(
    new Request("https://dev-erpx.example.test/api/v1/holdings/acme/attachment-links/link-1/withdraw", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "Idempotency-Key": "withdraw-001",
        Origin: "https://dev-erpx.example.test",
      },
      body: JSON.stringify({ reason: "Replace the incorrect photo" }),
    }),
    { params: Promise.resolve({ holdingSlug: "acme", linkId: "link-1" }) },
  );
  expect(response.status).toBe(503);
  await expect(response.json()).resolves.toMatchObject({
    error: { code: "NATIVE_ATTACHMENT_WRITER_UNAVAILABLE" },
  });
  expect(state.nativeWithdraw).not.toHaveBeenCalled();
});

it('selects only a configured link and validates native owner context and full post-withdraw status',async()=>{
 const {createNativeFieldAttachmentBridge}=await import('../../../modules/files/server/src/adapters/attachments/native-field-attachment');
 const actor={userId:'requester',holdingId:'h001',holdingSlug:'acme',companyId:'acme-co',branchId:null,departmentId:null,assignmentId:'grant',role:'worker',assignmentScope:'holding',scope:{kind:'holding'},authority:{revision:7,assignmentVersion:3},modules:['field_service'],iam:{permissions:['records.read','records.write']}} as unknown as import('@erpx/identity-access-server/public/authorization').WorkContext;
 const context={userId:'requester',holdingId:'h001',companyId:'acme-co',branchId:null,departmentId:null,branchSlug:null,departmentSlug:null,assignmentId:'grant',assignmentVersion:3,revision:7,role:'worker',assignmentScopeKind:'holding',modules:['field_service'],permissions:['records.read','records.write'],expiresAt:1800000000000};const status={linkId:'link-1',setId:'set-1',sourceId:'source-1',sourceState:'quarantined',linkState:'withdrawn',scan:{attempts:0,lastResult:null,lastError:null,signature:null,definitionUpdatedAt:null,scannedAt:null},previewAvailable:false,bindable:false,expiresAt:100,boundAt:null,withdrawnAt:30};
 const config={privateBaseUrl:'http://127.0.0.1:43117',timeoutMs:250,holdings:[{origin:'https://dev-erpx.example.test',holdingSlug:'acme',holdingId:'h001',linkIds:['link-1']}]};const calls:{path:string;method:string;key:string|null;body:string|undefined}[]=[];const bridge=createNativeFieldAttachmentBridge(JSON.stringify(config),async(url,method,headers,body)=>{calls.push({path:url.pathname,method,key:headers.get('idempotency-key'),body});return Response.json({data:status,context});});const incoming=new Headers({host:'dev-erpx.example.test',cookie:'opaque'});
 expect(await bridge(incoming,actor,'other',{key:'withdraw-001',body:'{"reason":"Original"}'})).toBeUndefined();expect(calls).toHaveLength(0);expect(await bridge(incoming,actor,'link-1',{key:'withdraw-001',body:'{"reason":"Original"}'})).toEqual(status);expect(calls[0]).toEqual({path:'/api/v1/holdings/acme/attachment-links/link-1/withdraw',method:'POST',key:'withdraw-001',body:'{"reason":"Original"}'});
 await bridge(incoming,actor,'link-1');expect(calls[1]?.path).toBe('/api/v1/holdings/acme/attachment-links/link-1/status');const stale=createNativeFieldAttachmentBridge(JSON.stringify(config),async()=>Response.json({data:status,context:{...context,userId:'other'}}));await expect(stale(incoming,actor,'link-1')).rejects.toMatchObject({status:409});
});


it('dispatches a selected native withdrawal only after Origin, key, actor and body validation',async()=>{
 state.writer.mockResolvedValue('field');state.native.mockResolvedValue({linkId:'link-1',setId:'set-1',linkState:'withdrawn'});
 const request=(origin:string,key:string,body:string)=>new Request('https://dev-erpx.example.test/api/v1/holdings/acme/attachment-links/link-1/withdraw',{method:'POST',headers:{origin,'Idempotency-Key':key,'content-type':'application/json'},body});const ctx={params:Promise.resolve({holdingSlug:'acme',linkId:'link-1'})};
 expect((await POST(request('https://foreign.example.test','withdraw-001','{"reason":"Original"}'),ctx)).status).toBe(403);expect((await POST(request('https://dev-erpx.example.test','bad','{"reason":"Original"}'),ctx)).status).toBe(422);expect((await POST(request('https://dev-erpx.example.test','withdraw-001','{"reason":"x"}'),ctx)).status).toBe(422);expect(state.native).not.toHaveBeenCalled();
 const body='{"reason":"Original reason"}';const response=await POST(request('https://dev-erpx.example.test','withdraw-001',body),ctx);expect(response.status).toBe(200);expect(state.native).toHaveBeenCalledWith(expect.any(Request),expect.objectContaining({holdingId:'h001'}),'link-1',{key:'withdraw-001',body});expect(state.status).not.toHaveBeenCalled();
});

it('accepts a representable physical link ID longer than 200 bytes in the native selector',async()=>{
 const {createNativeFieldAttachmentBridge}=await import('../../../modules/files/server/src/adapters/attachments/native-field-attachment');const id='link-'+ 'x'.repeat(210);const actor={userId:'requester',holdingId:'h001',holdingSlug:'acme',companyId:'acme-co',branchId:null,departmentId:null,assignmentId:'grant',role:'worker',assignmentScope:'holding',scope:{kind:'holding'},authority:{revision:7,assignmentVersion:3},modules:['field_service'],iam:{permissions:['records.read']}} as unknown as import('@erpx/identity-access-server/public/authorization').WorkContext;let path='';const bridge=createNativeFieldAttachmentBridge(JSON.stringify({privateBaseUrl:'http://127.0.0.1:43117',timeoutMs:250,holdings:[{origin:'https://dev-erpx.example.test',holdingSlug:'acme',holdingId:'h001',linkIds:[id]}]}),async url=>{path=url.pathname;return new Response(null,{status:404});});await expect(bridge(new Headers({host:'dev-erpx.example.test'}),actor,id)).rejects.toMatchObject({status:404});expect(path).toBe(`/api/v1/holdings/acme/attachment-links/${id}/status`);
});

it("does not fall back to the retained owner when the selected native withdrawal fails", async () => {
  state.writer.mockResolvedValue("field");state.native.mockRejectedValue(new ApiError(503, "NATIVE_ATTACHMENT_UNAVAILABLE", "Unavailable"));
  const response = await POST(new Request("https://dev-erpx.example.test/api/v1/holdings/acme/attachment-links/link-1/withdraw", {
    method: "POST",
    headers: { Origin: "https://dev-erpx.example.test", "Idempotency-Key": "withdraw-001", "Content-Type": "application/json" },
    body: JSON.stringify({ reason: "Original reason" }),
  }), { params: Promise.resolve({ holdingSlug: "acme", linkId: "link-1" }) });
  expect(response.status).toBe(503);
  expect(state.status).not.toHaveBeenCalled();
});

it('selects a native Field bind and validates context and the canonical manifest',async()=>{
 const {createNativeFieldBindBridge}=await import('../../../modules/files/server/src/adapters/attachments/native-field-bind');
 const actor={userId:'requester',holdingId:'h001',holdingSlug:'acme',companyId:'acme-co',branchId:null,departmentId:null,assignmentId:'grant',role:'worker',assignmentScope:'holding',scope:{kind:'holding'},authority:{revision:7,assignmentVersion:3},modules:['field_service'],iam:{permissions:['records.read','records.write']}} as unknown as import('@erpx/identity-access-server/public/authorization').WorkContext;
 const context={userId:'requester',holdingId:'h001',companyId:'acme-co',branchId:null,departmentId:null,branchSlug:null,departmentSlug:null,assignmentId:'grant',assignmentVersion:3,revision:7,role:'worker',assignmentScopeKind:'holding',modules:['field_service'],permissions:['records.read','records.write'],expiresAt:1800000000000};
 const data={setId:'set-1',version:5,manifest:[{linkId:'link-1',sourceId:'source-1',purposeKey:'site_photo',checksumSha256:'a'.repeat(64),mediaType:'image/png',bytes:8}]},config={privateBaseUrl:'http://127.0.0.1:43117',timeoutMs:250,holdings:[{origin:'https://dev-erpx.example.test',holdingSlug:'acme',holdingId:'h001',setIds:['set-1']}]};let calls=0;
 const bridge=createNativeFieldBindBridge(JSON.stringify(config),async(url,method,headers,body)=>{calls++;expect(url.pathname).toBe('/api/v1/holdings/acme/attachment-sets/set-1/bind');expect(method).toBe('POST');expect(headers.get('idempotency-key')).toBe('original-key');expect(body).toBe('{"expectedTargetVersion":4}');return Response.json({data,context});});const headers=new Headers({host:'dev-erpx.example.test'}),command={key:'original-key',body:'{"expectedTargetVersion":4}',expectedVersion:4};
 expect(await bridge(headers,actor,'other',command)).toBeUndefined();expect(calls).toBe(0);expect(await bridge(headers,actor,'set-1',command)).toEqual(data);
 const stale=createNativeFieldBindBridge(JSON.stringify(config),async()=>Response.json({data,context:{...context,revision:8}}));await expect(stale(headers,actor,'set-1',command)).rejects.toMatchObject({status:409});
 const malformed=createNativeFieldBindBridge(JSON.stringify(config),async()=>Response.json({data:{...data,manifest:[]},context}));await expect(malformed(headers,actor,'set-1',command)).rejects.toMatchObject({status:503});
});

it('dispatches a persisted Field journal bind to Rust without invoking shared legacy business code',async()=>{
 state.journalOwner.mockResolvedValue(true);
 const response=await bindPost(new Request('https://dev-erpx.example.test/api/v1/holdings/acme/attachment-sets/set-1/bind',{method:'POST',headers:{'content-type':'application/json','idempotency-key':'journal-bind-001',origin:'https://dev-erpx.example.test'},body:'{"expectedTargetVersion":4}'}),{params:Promise.resolve({holdingSlug:'acme',setId:'set-1'})});
 expect(response.status).toBe(200);expect(state.journalNative).toHaveBeenCalledOnce();expect(state.journalNative.mock.calls[0][2]).toMatchObject({route:{kind:'bind',setId:'set-1'},key:'journal-bind-001'});expect(state.bind).not.toHaveBeenCalled();expect(state.writer).not.toHaveBeenCalled();
});
