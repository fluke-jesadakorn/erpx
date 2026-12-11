import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { nativeRefundCommand } from "@erpx/pms-server/public/pms-booking-refunds";
import { ApiError,errorResponse } from "@erpx/platform-runtime-server/public/http";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";

type Context={params:Promise<{holdingSlug:string}>};
export async function POST(request:Request,{params}:Context){
 try{
  if(request.headers.get('origin')!==requestPublicOrigin(request))throw new ApiError(403,'ORIGIN_FORBIDDEN','Use the ERPX website');
  const {holdingSlug}=await params,actor=await requireWorkContext(holdingSlug);
  const body=await request.json();
  if(typeof body?.id!=='string')throw new ApiError(422,'PMS_REFUND_ID_REQUIRED','Select a refund request');
  if(body.action && !['approve','retry','recover-receipt'].includes(body.action))throw new ApiError(422,'PMS_REFUND_ACTION','Choose an available refund action');
  const reason=typeof body.reason==='string'?body.reason:'';
  // All booking-refund actions are native-only: the Rust owner runs the
  // command and composition posts the Finance effects before commit. No
  // TypeScript writer fallback remains on this route.
  const action=!body.action?'approve':body.action;
  return Response.json(canonicalDestinationLinks({data:await nativeRefundCommand(request.headers,actor.holdingId,action,body.id,reason)}),{headers:{'Cache-Control':'private, no-store'}});
 }catch(error){return errorResponse(error);}
}
