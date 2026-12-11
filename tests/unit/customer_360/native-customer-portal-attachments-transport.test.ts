import {afterEach,beforeEach,expect,it,vi} from 'vitest';
vi.mock('server-only',()=>({}));
const owner=vi.hoisted(()=>({request:vi.fn()}));
vi.mock("@erpx/platform-runtime-server/public/native-http",()=>({nativeRequest:owner.request}));
import {
 nativeCustomerPortalAttachmentCreate,
 nativeCustomerPortalAttachmentPreview,
 nativeCustomerPortalAttachmentReserve,
 nativeCustomerPortalAttachmentStatus,
 nativeCustomerPortalAttachmentUpload,
 nativeCustomerPortalAttachmentsSets,
 nativeCustomerPortalAttachmentWithdraw,
} from '../../../products/portal/ui/src/routes/api/customer-portal/[holdingSlug]/attachments/native-portal';
const config=JSON.stringify({privateBaseUrl:'http://127.0.0.1:3199',timeoutMs:2000,holdings:[{origin:'https://acme.example.test',holdingSlug:'acme',holdingId:'holding-one'}]});
const singleConfig=JSON.stringify({privateBaseUrl:'http://127.0.0.1:3199',timeoutMs:2000,host:'acme.example.test',holdingSlug:'acme'});
const request=()=>({headers:new Headers({host:'acme.example.test',origin:'https://acme.example.test',cookie:'session=value'})}) as Request;
const jsonResponse=(body:unknown,status=200)=>new Response(JSON.stringify(body),{status,headers:{'content-type':'application/json'}});
beforeEach(()=>{vi.resetAllMocks();vi.stubEnv('ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG',config);});
afterEach(()=>{vi.unstubAllGlobals();vi.unstubAllEnvs();});
it('forwards create with the idempotency key and session headers and unwraps data',async()=>{
 owner.request.mockResolvedValue(jsonResponse({data:{setId:'set-1'}},201));
 await expect(nativeCustomerPortalAttachmentCreate(request(),'acme','{"targetId":"binding-1"}','cmd-0001')).resolves.toEqual({setId:'set-1'});
 const [url,init]=owner.request.mock.calls[0] as [URL,{method:string;headers:Record<string,string>;body:string}];
 expect(String(url)).toBe('http://127.0.0.1:3199/api/customer-portal/acme/attachments/attachment-sets');
 expect(init.method).toBe('POST');expect(init.body).toBe('{"targetId":"binding-1"}');
 expect(init.headers).toMatchObject({host:'acme.example.test',origin:'https://acme.example.test',cookie:'session=value','idempotency-key':'cmd-0001','content-type':'application/json'});
});
it('forwards reserve, withdraw and status to the exact native paths',async()=>{
 owner.request.mockResolvedValue(jsonResponse({data:{uploadIntentId:'up-1',uploadUrl:'/api/customer-portal/acme/attachments/uploads/up-1/content'}},201));
 await expect(nativeCustomerPortalAttachmentReserve(request(),'acme','set-1','{"filename":"a.pdf"}','cmd-0002')).resolves.toMatchObject({uploadIntentId:'up-1'});
 expect(String((owner.request.mock.calls[0] as [URL])[0])).toBe('http://127.0.0.1:3199/api/customer-portal/acme/attachments/attachment-sets/set-1/files');
 owner.request.mockResolvedValue(jsonResponse({data:{withdrawn:true}}));
 await expect(nativeCustomerPortalAttachmentWithdraw(request(),'acme','link-1','{"reason":"no longer needed"}','cmd-0003')).resolves.toEqual({withdrawn:true});
 expect(String((owner.request.mock.calls[1] as [URL])[0])).toBe('http://127.0.0.1:3199/api/customer-portal/acme/attachments/attachment-links/link-1/withdraw');
 owner.request.mockResolvedValue(jsonResponse({data:{state:'ready'}}));
 await expect(nativeCustomerPortalAttachmentStatus(request(),'acme','link-1')).resolves.toEqual({state:'ready'});
 expect(String((owner.request.mock.calls[2] as [URL])[0])).toBe('http://127.0.0.1:3199/api/customer-portal/acme/attachments/attachment-links/link-1/status');
});
it('forwards the sets metadata query string unchanged',async()=>{
 owner.request.mockResolvedValue(jsonResponse({data:{sets:[]}}));
 const search='?targetType=customer_access_binding&targetId=b-1&purposeKey=customer_support_evidence&componentKind=action&expectedTargetVersion=2';
 await expect(nativeCustomerPortalAttachmentsSets(request(),'acme',search)).resolves.toEqual({sets:[]});
 expect(String((owner.request.mock.calls[0] as [URL])[0])).toBe(`http://127.0.0.1:3199/api/customer-portal/acme/attachments/attachment-sets${search}`);
});
it('returns preview bytes with the sandboxed preview headers and the native media type',async()=>{
 owner.request.mockResolvedValue(new Response(new Uint8Array([37,80,68,70]),{status:200,headers:{'content-type':'application/pdf'}}));
 const response=await nativeCustomerPortalAttachmentPreview(request(),'acme','/shared/link-1/content');
 expect(response.status).toBe(200);
 expect(response.headers.get('content-type')).toBe('application/pdf');
 expect(response.headers.get('content-disposition')).toBe('inline');
 expect(response.headers.get('cache-control')).toBe('private, no-store');
 expect(response.headers.get('content-security-policy')).toBe("sandbox; default-src 'none'");
 expect(response.headers.get('accept-ranges')).toBe('none');
 expect([...new Uint8Array(await response.arrayBuffer())]).toEqual([37,80,68,70]);
 expect(String((owner.request.mock.calls[0] as [URL])[0])).toBe('http://127.0.0.1:3199/api/customer-portal/acme/attachments/shared/link-1/content');
});
it('forwards bounded upload bytes and the caller content type on PUT',async()=>{
 owner.request.mockResolvedValue(jsonResponse({data:{accepted:true}},202));
 const bytes=new TextEncoder().encode('%PDF-1.4 body');
 await expect(nativeCustomerPortalAttachmentUpload(request(),'acme','up-1',bytes,'application/pdf')).resolves.toEqual({accepted:true});
 const [url,init]=owner.request.mock.calls[0] as [URL,{method:string;headers:Record<string,string>;body:Uint8Array}];
 expect(String(url)).toBe('http://127.0.0.1:3199/api/customer-portal/acme/attachments/uploads/up-1/content');
 expect(init.method).toBe('PUT');expect(init.body).toBe(bytes);
 expect(init.headers).toMatchObject({host:'acme.example.test',cookie:'session=value','content-type':'application/pdf'});
});
it('maps native errors preserving status, code and message',async()=>{
 owner.request.mockResolvedValue(jsonResponse({error:{code:'CUSTOMER_PORTAL_ATTACHMENT_CHANGED',message:'The original customer document or file authority changed.'}},409));
 await expect(nativeCustomerPortalAttachmentStatus(request(),'acme','link-1')).rejects.toMatchObject({status:409,code:'CUSTOMER_PORTAL_ATTACHMENT_CHANGED',message:'The original customer document or file authority changed.'});
 owner.request.mockResolvedValue(jsonResponse({error:{code:'CUSTOMER_SHARED_FILE_NOT_FOUND',message:'Shared file not found.'}},404));
 await expect(nativeCustomerPortalAttachmentPreview(request(),'acme','/shared/link-1/content')).rejects.toMatchObject({status:404,code:'CUSTOMER_SHARED_FILE_NOT_FOUND'});
});
it('fails closed on unknown Holding, missing or invalid config, transport failure and drifted replies',async()=>{
 await expect(nativeCustomerPortalAttachmentStatus(request(),'unknown','link-1')).rejects.toMatchObject({status:404,code:'NOT_FOUND'});
 expect(owner.request).not.toHaveBeenCalled();
 vi.stubEnv('ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG',undefined);
 await expect(nativeCustomerPortalAttachmentStatus(request(),'acme','link-1')).rejects.toMatchObject({status:503,code:'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE'});
 vi.stubEnv('ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG','{not-json');
 await expect(nativeCustomerPortalAttachmentStatus(request(),'acme','link-1')).rejects.toMatchObject({status:503,code:'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID'});
 vi.stubEnv('ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG',config);
 owner.request.mockRejectedValue(new Error('transport down'));
 await expect(nativeCustomerPortalAttachmentStatus(request(),'acme','link-1')).rejects.toMatchObject({status:503,code:'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE'});
 owner.request.mockResolvedValue(jsonResponse({unexpected:true}));
 await expect(nativeCustomerPortalAttachmentStatus(request(),'acme','link-1')).rejects.toMatchObject({status:503,code:'NATIVE_CUSTOMER_PORTAL_RESPONSE_INVALID'});
});
it('accepts the single host and holdingSlug config shape',async()=>{
 vi.stubEnv('ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG',singleConfig);
 owner.request.mockResolvedValue(jsonResponse({data:{state:'ready'}}));
 await expect(nativeCustomerPortalAttachmentStatus(request(),'acme','link-1')).resolves.toEqual({state:'ready'});
 expect((owner.request.mock.calls[0] as [URL,{headers:Record<string,string>}])[1].headers.host).toBe('acme.example.test');
});
