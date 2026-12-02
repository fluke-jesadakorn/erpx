import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {requireWorkContext} from "@erpx/identity-access-server/public/authorization";
import {ApiError,errorResponse} from "@erpx/platform-runtime-server/public/http";
import {ownedMaintenancePlanDetail,ownedMaintenancePlans} from "@erpx/assets-ui/adapters/server/native-maintenance-owned";
type C={params:Promise<{holdingSlug:string}>};
const headers={'Cache-Control':'private, no-store'};
function unavailable():never{throw new ApiError(503,'NATIVE_MAINTENANCE_UNAVAILABLE','The native Maintenance service is unavailable.');}
export async function GET(request:Request,context:C){
 try{
  const actor=await requireWorkContext((await context.params).holdingSlug),id=new URL(request.url).searchParams.get('id');
  const data=id?await ownedMaintenancePlanDetail(actor,actor.holdingSlug,id):await ownedMaintenancePlans(actor,actor.holdingSlug);
  if(data===undefined)unavailable();
  return Response.json(canonicalDestinationLinks({data}),{headers});
 }catch(error){return errorResponse(error);}
}
