import {createHash} from 'node:crypto';
import {beforeEach,afterEach,expect,it,vi} from 'vitest';
import type {ComponentProps} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
vi.mock('server-only',()=>({}));
const owner=vi.hoisted(()=>({binding:vi.fn(),queries:vi.fn(),list:vi.fn(),detail:vi.fn(),preferences:vi.fn(),snapshot:vi.fn(),request:vi.fn()}));
vi.mock("@erpx/platform-runtime-server/public/native-http",()=>({nativeRequest:owner.request}));
vi.mock("@erpx/legal-server/public/presentation-context-queries",()=>({legalPortalPresentationSnapshot:owner.snapshot}));
vi.mock("@erpx/platform-runtime-server/public/runtime",()=>({holdingBindingBySlug:owner.binding}));
vi.mock("@erpx/identity-access-server/public/native-quick-access",()=>({readNativeQuickAccessPreferenceForRequest:owner.preferences}));
vi.mock('next/navigation',()=>({useRouter:()=>({push:vi.fn(),replace:vi.fn(),refresh:vi.fn(),prefetch:vi.fn()}),usePathname:()=>'/legal-portal/tenant',useSearchParams:()=>new URLSearchParams(),redirect:(href:string)=>{throw Error(`REDIRECT:${href}`);}}));
import Page from '@erpx/product-legal-portal-ui/routes/legal-portal/[holdingSlug]/page';
import {nativeLegalPortalDetail,nativeLegalPortalDownload} from '../../../products/legal-portal/ui/src/routes/api/legal-portal/[holdingSlug]/native-portal';
import {LegalPortal} from '@erpx/legal-ui/components/legal-portal';
const privateMarker='PRIVATE_LEGAL_PORTAL_UNUSED_SOURCE';
const share={id:'share-1',name:'Reviewed shared agreement',version:7,expires_at:1890000000000,document_id:privateMarker,user_id:privateMarker,checksum:privateMarker,privateSnapshot:privateMarker};
const detail={shareId:'share-1',kind:'contract',doc:{id:privateMarker,name:'Reviewed shared agreement',body:'Approved shared contract body',version:7,checksum:'native-document-checksum',object_key:privateMarker},comments:[{body:'Approved external comment',created_at:25,created_by:privateMarker}],envelopes:[],billing:[],signingEnabled:false,privateSnapshot:privateMarker};
let actor:{userId:string;email:string;sessionId:string};
beforeEach(()=>{vi.resetAllMocks();actor={userId:'external-verified-one',email:'one@example.invalid',sessionId:privateMarker};owner.binding.mockResolvedValue({id:'holding-one'});owner.queries.mockImplementation(async()=>({actor,queries:{portalList:owner.list}}));owner.list.mockResolvedValue([share]);owner.detail.mockResolvedValue(detail);owner.preferences.mockResolvedValue({pinnedIds:['share:share-1'],version:8,privateAuthority:privateMarker});owner.snapshot.mockImplementation(async(_slug:string,selected?:string)=>({initial:await owner.list(),initialDetail:selected?await owner.detail():undefined,commandScope:createHash('sha256').update(JSON.stringify(['holding-one',actor.userId,actor.sessionId])).digest('hex'),preferences:await owner.preferences()}));vi.stubGlobal('fetch',vi.fn(()=>{throw Error('UNEXPECTED_LEGAL_PAGE_GET');}));});
afterEach(()=>{vi.unstubAllGlobals();vi.unstubAllEnvs();});
const page=(selected?:string)=>Page({params:Promise.resolve({holdingSlug:'tenant'}),searchParams:Promise.resolve(selected?{share:selected}:{})});
const props=async(selected?:string)=>(await page(selected)).props as ComponentProps<typeof LegalPortal>;
it('projects only consumed original share and preference display values at the actual Server Page Client boundary',async()=>{
 const value=await props('share-1');expect(value.initial).toEqual([{id:'share-1',name:'Reviewed shared agreement',version:7,expires_at:1890000000000}]);expect(value.quickAccessPreferences).toEqual({pinnedIds:['share:share-1'],version:8});expect(value.initialDetail).toMatchObject({shareId:'share-1',doc:{version:7,checksum:'native-document-checksum'},comments:[{body:'Approved external comment',created_at:25}]});expect(JSON.stringify(value)).not.toContain(privateMarker);expect(value.quickAccessItems[0].href).toContain('share=share-1');expect(owner.snapshot).toHaveBeenCalledExactlyOnceWith('tenant','share-1');expect(owner.queries).not.toHaveBeenCalled();
});
it('renders actual selected original content and initial share list without a mount discovery request',async()=>{
 const selected=renderToStaticMarkup(await page('share-1'));expect(selected).toContain('Approved shared contract body');expect(selected).toContain('Approved external comment');expect(selected).not.toContain(privateMarker);const list=renderToStaticMarkup(await page());expect(list).toContain('Reviewed shared agreement');expect(list).toContain('v7');expect(list).not.toContain(privateMarker);expect(globalThis.fetch).not.toHaveBeenCalled();
});
it('retains the same account session Holding key on source refresh and isolates a different verified account',async()=>{
 const first=await page();owner.list.mockResolvedValue([{...share,version:8}]);owner.preferences.mockResolvedValue({pinnedIds:null,version:9});expect((await page()).key).toEqual(first.key);actor={...actor,userId:'external-verified-two',email:'two@example.invalid'};const second=await page();expect(second.key).not.toEqual(first.key);expect(String(second.key)).not.toContain(actor.userId);expect(String(second.key)).not.toContain(privateMarker);
});
const nativePortalConfig=JSON.stringify({privateBaseUrl:'http://127.0.0.1:3199',timeoutMs:2000,holdings:[{origin:'https://tenant.example.test',holdingSlug:'tenant',holdingId:'holding-one'}]});
const nativeDetailRequest=()=>({headers:new Headers({host:'tenant.example.test',origin:'https://tenant.example.test',cookie:'session=value'})}) as Request;
const nativeDetailWire={shareId:'share-1',kind:'contract',doc:{id:'doc-1',name:'Agreement',body:'Body',version:7,checksum:'digest'},comments:[{body:'Comment',created_at:25}],envelopes:[],billing:[]};
it('native portal detail forwards the session headers, validates the wire and disables signing',async()=>{
 vi.stubEnv('ERPX_NATIVE_LEGAL_PORTAL_CONFIG',nativePortalConfig);
 owner.request.mockResolvedValue(new Response(JSON.stringify({data:nativeDetailWire}),{status:200,headers:{'content-type':'application/json'}}));
 await expect(nativeLegalPortalDetail(nativeDetailRequest(),'tenant','share-1')).resolves.toEqual({...nativeDetailWire,signingEnabled:false});
 const [url,init]=owner.request.mock.calls[0] as [URL,{method:string;headers:Record<string,string>}];
 expect(String(url)).toBe('http://127.0.0.1:3199/api/legal-portal/tenant/share-1');expect(init.method).toBe('GET');
 expect(init.headers).toMatchObject({host:'tenant.example.test',origin:'https://tenant.example.test',cookie:'session=value'});
});
it('native portal detail maps native errors and fails closed on drift, unknown Holding and missing config',async()=>{
 vi.stubEnv('ERPX_NATIVE_LEGAL_PORTAL_CONFIG',nativePortalConfig);
 owner.request.mockResolvedValue(new Response(JSON.stringify({error:{code:'LEGAL_SHARE_UNAVAILABLE',message:'This share expired or is unavailable.'}}),{status:404}));
 await expect(nativeLegalPortalDetail(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:404,code:'LEGAL_SHARE_UNAVAILABLE',message:'This share expired or is unavailable.'});
 owner.request.mockResolvedValue(new Response(JSON.stringify({data:{...nativeDetailWire,shareId:'other-share'}}),{status:200}));
 await expect(nativeLegalPortalDetail(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:503,code:'NATIVE_LEGAL_PORTAL_RESPONSE_INVALID'});
 owner.request.mockResolvedValue(new Response(JSON.stringify({data:{...nativeDetailWire,extra:true}}),{status:200}));
 await expect(nativeLegalPortalDetail(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:503,code:'NATIVE_LEGAL_PORTAL_RESPONSE_INVALID'});
 await expect(nativeLegalPortalDetail(nativeDetailRequest(),'unknown','share-1')).rejects.toMatchObject({status:404,code:'NOT_FOUND'});
 vi.stubEnv('ERPX_NATIVE_LEGAL_PORTAL_CONFIG','');
 await expect(nativeLegalPortalDetail(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:503,code:'NATIVE_LEGAL_PORTAL_CONFIGURATION_INVALID'});
});
it('native portal download forwards the session headers and returns raw bytes with the native attachment headers',async()=>{
 vi.stubEnv('ERPX_NATIVE_LEGAL_PORTAL_CONFIG',nativePortalConfig);
 owner.request.mockResolvedValue(new Response(new Uint8Array([37,80,68,70,45,49]),{status:200,headers:{'content-type':'application/pdf','content-disposition':"attachment; filename*=UTF-8''fictional-original.pdf",'cache-control':'private, no-store','x-content-type-options':'nosniff'}}));
 const response=await nativeLegalPortalDownload(nativeDetailRequest(),'tenant','share-1');
 expect(response.status).toBe(200);expect(response.headers.get('content-type')).toBe('application/pdf');
 expect(response.headers.get('content-disposition')).toContain('attachment;');expect(response.headers.get('cache-control')).toBe('private, no-store');expect(response.headers.get('x-content-type-options')).toBe('nosniff');
 expect([...new Uint8Array(await response.arrayBuffer())]).toEqual([37,80,68,70,45,49]);
 const [url,init]=owner.request.mock.calls[0] as [URL,{method:string;headers:Record<string,string>}];
 expect(String(url)).toBe('http://127.0.0.1:3199/api/legal-portal/tenant/share-1/download');expect(init.method).toBe('GET');
 expect(init.headers).toMatchObject({host:'tenant.example.test',origin:'https://tenant.example.test',cookie:'session=value'});
});
it('native portal download maps native denials and fails closed on drift, unknown Holding, bad config and transport failure',async()=>{
 vi.stubEnv('ERPX_NATIVE_LEGAL_PORTAL_CONFIG',nativePortalConfig);
 owner.request.mockResolvedValue(new Response(JSON.stringify({error:{code:'LEGAL_SHARE_UNAVAILABLE',message:'This share expired or is unavailable.'}}),{status:404}));
 await expect(nativeLegalPortalDownload(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:404,code:'LEGAL_SHARE_UNAVAILABLE',message:'This share expired or is unavailable.'});
 owner.request.mockResolvedValue(new Response(new Uint8Array([1]),{status:200,headers:{'content-type':'application/pdf'}}));
 await expect(nativeLegalPortalDownload(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:503,code:'NATIVE_LEGAL_PORTAL_RESPONSE_INVALID'});
 await expect(nativeLegalPortalDownload(nativeDetailRequest(),'unknown','share-1')).rejects.toMatchObject({status:404,code:'NOT_FOUND'});
 owner.request.mockRejectedValue(new Error('transport down'));
 await expect(nativeLegalPortalDownload(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:503,code:'NATIVE_LEGAL_PORTAL_UNAVAILABLE'});
 vi.stubEnv('ERPX_NATIVE_LEGAL_PORTAL_CONFIG','');
 await expect(nativeLegalPortalDownload(nativeDetailRequest(),'tenant','share-1')).rejects.toMatchObject({status:503,code:'NATIVE_LEGAL_PORTAL_CONFIGURATION_INVALID'});
});
