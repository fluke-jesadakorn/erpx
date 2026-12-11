import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {loadPublicMarketingSubmissionForm,publicMarketingSubmissionSchema} from "@erpx/marketing-server/public/public-submission";
import {productHostForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import {holdingBindingBySlug,holdingResources} from "../../../../../../../../../../platform/runtime/server/src/public/runtime";
import {requestPublicOrigin} from "@erpx/manage-erpx-server/public/public-origin";
import {ApiError,errorResponse} from "@erpx/platform-runtime-server/public/http";
import {loadPublicMarketingForm} from "@erpx/marketing-server/public/marketing-public-form";
import {nativeMarketingPublicConfigured,submitNativeMarketingPublicSubmission} from "@erpx/marketing-ui/public/native/native-marketing-public";
import {readBoundedPublicMarketingBody} from "@erpx/marketing-server/public/public-form-body";
type Context={params:Promise<{holdingSlug:string;formId:string}>};
async function form(context:Context,submissionKey?:string){const {holdingSlug,formId}=await context.params,binding=await holdingBindingBySlug(holdingSlug),{write}=await holdingResources(binding.id),row=submissionKey?await loadPublicMarketingSubmissionForm(write,holdingSlug,formId,submissionKey):await loadPublicMarketingForm(write,holdingSlug,formId);return {write,row};}
export async function GET(_request:Request,context:Context){try{
 // Mirror the native public-form source guards before any Holding binding
 // or retained TypeScript read transaction is consulted; the owner read
 // would reject these same ids with this code after those reads.
 const {holdingSlug,formId}=await context.params;
 if(!/^[a-z0-9_-]{1,128}$/.test(holdingSlug)||!/^[A-Za-z0-9_.:-]{1,200}$/.test(formId))throw new ApiError(422,'MARKETING_PUBLIC_FORM_INVALID','Use a bounded public form id.');
 // Nested content/media take the same bounded-id/string shape rules as the
 // page below; a malformed record becomes null instead of reaching the
 // anonymous presentation consumer, and top-level shape stays normalized.
 // The presentation itself is re-derived field by field (ready/blockers
 // normalized, never spread) so unknown keys or non-string blockers from a
 // malformed source cannot reach that consumer either. Blockers keep only
 // the two codes the sole producer emits, deduped, and ready additionally
 // requires none present: a non-array blocker list, or one carrying only
 // unknown/non-string codes that filtering would empty, is malformed and
 // never ready. Alt text keeps the native 1..500 bound and
 // mediaType is bounded like revision (omit, never forward unbounded).
 const {row}=await form(context);
 // Mirror the native source-row rules (valid_row/sourceRow) for exactly the
 // identity fields this response emits (preview_json at the native
 // transport's 1 Mi char cap); a malformed row fails closed as
 // unavailable instead of reaching the anonymous consumer.
 if(!row||typeof row.id!=='string'||!/^[A-Za-z0-9_.:-]{1,200}$/.test(row.id)||typeof row.name!=='string'||row.name.length<1||row.name.length>512||typeof row.version!=='number'||!Number.isSafeInteger(row.version)||row.version<0||typeof row.preview_json!=='string'||row.preview_json.length<1||row.preview_json.length>1048576)throw new ApiError(503,'MARKETING_PUBLIC_FORM_UNAVAILABLE','The native Marketing form service is unavailable.');
 let preview:unknown;try{preview=JSON.parse(row.preview_json);if(!preview||typeof preview!=='object'||Array.isArray(preview))throw new Error('preview');}catch{throw new ApiError(503,'MARKETING_PUBLIC_FORM_UNAVAILABLE','The native Marketing form service is unavailable.');}const pres=row.presentation&&typeof row.presentation==='object'&&!Array.isArray(row.presentation)?row.presentation:{ready:false,blockers:[],content:null,media:null},content=pres.content&&typeof pres.content==='object'&&!Array.isArray(pres.content)&&typeof pres.content.id==='string'&&/^[A-Za-z0-9_.:-]{1,180}$/.test(pres.content.id)&&typeof pres.content.version==='number'&&Number.isSafeInteger(pres.content.version)&&pres.content.version>=1?{id:pres.content.id,version:pres.content.version,headline:typeof pres.content.headline==='string'?pres.content.headline:null,summary:typeof pres.content.summary==='string'?pres.content.summary:null}:null,media=pres.media&&typeof pres.media==='object'&&!Array.isArray(pres.media)&&typeof pres.media.id==='string'&&/^[A-Za-z0-9_.:-]{1,180}$/.test(pres.media.id)&&typeof pres.media.altText==='string'&&pres.media.altText.length>=1&&pres.media.altText.length<=500?{id:pres.media.id,altText:pres.media.altText,...(typeof pres.media.revision==='number'&&Number.isSafeInteger(pres.media.revision)&&pres.media.revision>=1?{revision:pres.media.revision}:{}),...(typeof pres.media.mediaType==='string'&&pres.media.mediaType.length>=1&&pres.media.mediaType.length<=200&&!/[\u0000-\u001f\u007f-\u009f]/.test(pres.media.mediaType)?{mediaType:pres.media.mediaType}:{})}:null;const blockers=Array.isArray(pres.blockers)?pres.blockers.filter((blocker,index,all)=>typeof blocker==='string'&&['reviewed_content_unavailable','approved_creative_unavailable'].includes(blocker)&&all.indexOf(blocker)===index):[];return Response.json(canonicalDestinationLinks({data:{id:row.id,name:row.name,version:row.version,preview,presentation:{ready:pres.ready===true&&Array.isArray(pres.blockers)&&pres.blockers.length===0,blockers,content,media},consentRequired:true}}),{headers:{'Cache-Control':'no-store'}});}catch(e){return errorResponse(e);}}
export async function POST(request:Request,context:Context){try{
 const {holdingSlug,formId}=await context.params;
 // Mirror the native ingress guards (native_public_submission/http.rs):
 // bounded slug/form id and no query string fail closed before any
 // origin, body or retained TypeScript read is consulted.
 if(!/^[a-z0-9_-]{1,128}$/.test(holdingSlug)||!/^[A-Za-z0-9_.:-]{1,200}$/.test(formId)||request.url.includes('?'))throw new ApiError(422,'MARKETING_PUBLIC_SUBMISSION_INVALID','Use one bounded public form submission.');
 if(request.headers.get('origin')!==requestPublicOrigin(request))throw new ApiError(403,'ORIGIN_FORBIDDEN','Use the form website.');
 // Mirror the native ingress order (origin, content-type, key): a wrong
 // media type is the owner's 415 even when the key is also absent.
 if(request.headers.get('content-type')?.split(';')[0]?.trim().toLowerCase()!=='application/json')throw new ApiError(415,'CONTENT_TYPE_UNSUPPORTED','Use form submission JSON.');
 const key=request.headers.get('Idempotency-Key');if(!key||!/^[A-Za-z0-9:_.-]{8,180}$/.test(key))throw new ApiError(422,'COMMAND_KEY_REQUIRED','Idempotency-Key is required.');
 // Only the Cloudflare edge address may key the native rate limit; a
 // client-supplied forwarding chain is spoofable and must not rotate
 // buckets. Absent (local development) keeps the historical 'local' key;
 // a present but malformed chain fails closed instead of reaching storage.
 const cfIp=request.headers.get('cf-connecting-ip');
 const ip=cfIp===null?'local':cfIp.trim();
 if(!ip||ip.length>200||/[\s,\u0000-\u001f\u007f-\u009f]/.test(ip))throw new ApiError(422,'MARKETING_PUBLIC_SUBMISSION_INVALID','Use one bounded public form submission.');
 // Allow UTF-8 and JSON escaping at the displayed field limits without accepting an unbounded request.
 const bodyText=await readBoundedPublicMarketingBody(request);
 let parsed:unknown;try{parsed=JSON.parse(bodyText);}catch{throw new ApiError(422,'INVALID_JSON','Invalid form submission.');}
 // Mirror native parse_wire: a non-object or any unknown member fails
 // closed here instead of being silently stripped by zod and forwarded
 // as a different body than the anonymous client sent.
 if(!parsed||typeof parsed!=='object'||Array.isArray(parsed)||Object.keys(parsed).some(name=>!['contactName','contactDetail','brief','consentAccepted','source','campaignId','formVersion'].includes(name)))throw new ApiError(422,'MARKETING_PUBLIC_SUBMISSION_INVALID','Use one bounded public form submission.');
 // Mirror native wire_body: explicit null campaign/formVersion means absent,
 // which the zod .optional() fields would otherwise reject as a type error.
 const wire=parsed as Record<string,unknown>;if(wire.campaignId===null)delete wire.campaignId;if(wire.formVersion===null)delete wire.formVersion;
 let body:ReturnType<typeof publicMarketingSubmissionSchema.parse>;
 try{body=publicMarketingSubmissionSchema.parse(parsed);}catch{throw new ApiError(422,'MARKETING_PUBLIC_SUBMISSION_INVALID','Use one bounded public form submission.');}
 // The native text rules reject control characters (Unicode Cc, incl.
 // U+007F-U+009F) and over-long campaign ids that the zod bounds alone
 // admit; reject before the retained pin-read touches storage. The native
 // maxima count UTF-8 bytes (Rust `len()`) while zod counts UTF-16 units,
 // so also bound the encoded length: multibyte text within the zod limit
 // would otherwise reach the pin-read only to be rejected by the owner.
 const utf8=(value:string)=>Buffer.byteLength(value);
 if(utf8(body.contactName)>160||utf8(body.contactDetail)>2000||utf8(body.brief)>3000||utf8(body.source)>120||[body.contactName,body.contactDetail,body.brief,body.source].some(value=>/[\u0000-\u001f\u007f-\u009f]/.test(value))||(body.campaignId!==undefined&&(utf8(body.campaignId)>200||/[\u0000-\u001f\u007f-\u009f]/.test(body.campaignId)))||(body.formVersion!==undefined&&(!Number.isSafeInteger(body.formVersion)||body.formVersion<1)))throw new ApiError(422,'MARKETING_PUBLIC_SUBMISSION_INVALID','Use one bounded public form submission.');
 // Native owner port selected: fail closed at the surface when it is not
 // configured instead of running the retained TypeScript load/submit path.
 // Checked after the ingress validations above (mirroring the native
 // backend-last order, where an unmounted backend 503s only a well-formed
 // submission) and before the pin-read touches storage.
 if(!nativeMarketingPublicConfigured())throw new ApiError(503,'MARKETING_PUBLIC_NATIVE_UNAVAILABLE','The native Marketing public submission service is unavailable.');
 const {row}=await form(context,key);
 // The pin must carry bounded owner ids before either is forwarded; a
 // malformed pin row is a native-unavailable failure, never a submission.
 if(!row||typeof row.id!=='string'||!/^[A-Za-z0-9_.:-]{1,200}$/.test(row.id)||typeof row.company_id!=='string'||!/^[A-Za-z0-9_.:-]{1,200}$/.test(row.company_id))throw new ApiError(503,'MARKETING_PUBLIC_NATIVE_UNAVAILABLE','The native Marketing public submission service is unavailable.');
 // Native owner route owns rate limit, candidate/engagement creation and
 // receipt in one transaction; the row only pins Company/form/version,
 // which the owner re-derives. No session/context headers are forwarded.
 const result=await submitNativeMarketingPublicSubmission({companyId:row.company_id,formId:row.id,versioned:productHostForHost(request.headers.get('host'))==='forms',key,ip,body:{contactName:body.contactName,contactDetail:body.contactDetail,brief:body.brief,consentAccepted:body.consentAccepted,source:body.source,...(body.campaignId!==undefined?{campaignId:body.campaignId}:{}),...(body.formVersion!==undefined?{formVersion:body.formVersion}:{})}});
 return Response.json(canonicalDestinationLinks({data:result}),{status:201,headers:{'Cache-Control':'no-store'}});
 }catch(e){return errorResponse(e);}}
