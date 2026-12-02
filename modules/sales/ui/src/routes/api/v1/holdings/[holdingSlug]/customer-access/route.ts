import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {requireWorkContext} from "@erpx/identity-access-server/public/authorization";
import {requestPublicOrigin} from "@erpx/manage-erpx-server/public/public-origin";
import {ApiError,errorResponse} from "@erpx/platform-runtime-server/public/http";
import {headers as requestHeaders} from "next/headers";
import {nativePublishPortalSupportResponse,nativeClosePortalSupportRequest} from "@erpx/customer-authority-server/public/native-portal-support";
import {nativeCustomerAccessCommand} from "@erpx/sales-ui/public/native-customer-access-page";
type Context={params:Promise<{holdingSlug:string}>};
const headers={'Cache-Control':'private, no-store'};
export async function POST(r:Request,c:Context){try{if(r.headers.get('origin')!==requestPublicOrigin(r))throw new ApiError(403,'ORIGIN_FORBIDDEN','Use the application origin.');const key=r.headers.get('Idempotency-Key');if(!key)throw new ApiError(422,'COMMAND_KEY_REQUIRED','Idempotency-Key is required.');const a=await requireWorkContext((await c.params).holdingSlug),input=await r.json();if(!input||typeof input!=='object')throw new ApiError(422,'COMMAND_REQUIRED','Provide a customer access command.');const native=await nativeCustomerAccessCommand(a,input as Record<string,unknown>,key);if(native)return Response.json(canonicalDestinationLinks({data:native}),{headers});if(input.action==='close-support'&&typeof input.requestId==='string')return Response.json(canonicalDestinationLinks({data:await nativeClosePortalSupportRequest(a,input.requestId,input,key,await requestHeaders())}),{headers});
  if(input.action==='respond-support'&&typeof input.requestId==='string')return Response.json(canonicalDestinationLinks({data:await nativePublishPortalSupportResponse(a,input.requestId,input,key,await requestHeaders())}),{headers});
  // Every access request/decision is native-owned; no TypeScript fallback.
  throw new ApiError(503,'NATIVE_CUSTOMER_ACCESS_CONFIGURATION_REQUIRED','Customer access commands require the native Customer Authority service.');}catch(e){return errorResponse(e);}}
