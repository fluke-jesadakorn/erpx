import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import {nativeEmployeeRequestPreview} from '@erpx/records-ui/adapters/server/native-employee-request-preview';
import { errorResponse } from "@erpx/platform-runtime-server/public/http";
export async function POST(request:Request,context:{params:Promise<{holdingSlug:string}>}){try{
 const actor=await requireWorkContext((await context.params).holdingSlug),raw=await request.json();
 return Response.json(canonicalDestinationLinks({data:await nativeEmployeeRequestPreview(actor,typeof raw?.id==="string"?raw.id:null,raw,request.headers.get("cookie"))}),{headers:{"Cache-Control":"private, no-store"}});
}catch(error){return errorResponse(error);}}
