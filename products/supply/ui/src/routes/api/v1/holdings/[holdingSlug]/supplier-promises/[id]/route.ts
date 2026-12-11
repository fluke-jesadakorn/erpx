import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {requireWorkContext} from "@erpx/identity-access-server/public/authorization";
import {requestPublicOrigin} from "@erpx/manage-erpx-server/public/public-origin";
import {ApiError,errorResponse} from "@erpx/platform-runtime-server/public/http";
import {ownedRecordSupplierPromise} from "@erpx/procurement-ui/public/native-supplier-promise-history-owned";
const nativeUnavailable=()=>{throw new ApiError(503,"NATIVE_PROCUREMENT_UNAVAILABLE","The native Procurement service is unavailable.");};
type Context={params:Promise<{holdingSlug:string;id:string}>};
export async function POST(request:Request,context:Context){try{const origin=request.headers.get('origin');if(origin&&origin!==requestPublicOrigin(request))throw new ApiError(403,'ORIGIN_FORBIDDEN','Use the application origin.');const {holdingSlug,id}=await context.params,actor=await requireWorkContext(holdingSlug),key=request.headers.get('Idempotency-Key');if(!key)throw new ApiError(422,'COMMAND_KEY_REQUIRED','Idempotency-Key is required.');const body=await request.json();/* Native-only: unconfigured owner fails closed (503) and non-empty attachment sets keep the owner refusal (422 SUPPLIER_PROMISE_EVIDENCE_UNSUPPORTED); no TypeScript writer fallback. */const data=await ownedRecordSupplierPromise(actor,holdingSlug,id,body,key)??nativeUnavailable();return Response.json(canonicalDestinationLinks({data}),{headers:{'Cache-Control':'private, no-store'}});}catch(error){return errorResponse(error);}}
