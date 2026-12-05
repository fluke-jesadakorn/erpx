import {nativeFieldJournalFlowReadback,nativeFieldJournalFlowCommand} from '@erpx/finance-ui/public/server';
import {nativeServiceInvoiceFlowCommand,nativeServiceInvoiceFlowReadback} from '@erpx/finance-ui/public/server';
import {serviceCountWriterOwner} from '@erpx/inventory-server/public/service-initial-physical-stock-count';
import {serviceCountCommand,serviceCountFlow} from '../../../../../../../../lib/service-count-native-command';
import {nativeInitialCountContext} from '@erpx/field-service-ui/public/native-initial-count';
import {financeDocumentFlow} from "@erpx/finance-server/public/record-presentation";
import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {withFinanceFlowAssignment} from "@erpx/finance-server/public/document-purchases";
import { z } from "zod";
import { flowKinds } from "@erpx/platform-shared-ui/lib/flow";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { requireFlowAccess } from "@erpx/workflow-server/public/flow-access";
import {assignFlowPrimary,resolveFlow} from '@erpx/workflow-server/public/flow-routing';
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";

type Context = {params:Promise<{holdingSlug:string;kind:string;id:string}>};
const schema = z.object({stepKey:z.string().min(1).max(100),userId:z.string().min(1).max(180),expectedVersion:z.number().int().nonnegative(),recordVersion:z.number().int().positive(),reason:z.string().trim().min(3).max(2000),saveDefault:z.boolean().default(false)});
export async function GET(request:Request, context:Context) {
  try {
    const p = await context.params, kind = z.enum(flowKinds).parse(p.kind), actor = await requireWorkContext(p.holdingSlug);
    if(kind==='stock_count'&&await serviceCountWriterOwner(actor,p.id)==='service'){
      const captured=nativeInitialCountContext(actor);
      if(!captured)throw new ApiError(409,'WORK_CONTEXT_CHANGED','The work context changed.');
      return Response.json(canonicalDestinationLinks({data:await serviceCountFlow(request,actor,p.holdingSlug,p.id,captured)}),{headers:{'Cache-Control':'private, no-store'}});
    }
    if(kind==='journal'){
      const native=await nativeFieldJournalFlowReadback(request,actor,p.holdingSlug,p.id);
      if(native)return native;
    }
    if(kind==='invoice'){
      const native=await nativeServiceInvoiceFlowReadback(request,actor,p.holdingSlug,p.id);
      if(native)return native;
    }
    const db = await requireFlowAccess(actor,kind,p.id,undefined,request.headers.get("cookie"));
    return Response.json(canonicalDestinationLinks({data:await (kind==="invoice"||kind==="journal"?financeDocumentFlow(actor,kind,p.id):resolveFlow(db,actor,kind,p.id))}),{headers:{"Cache-Control":"private, no-store"}});
  } catch (error) { return errorResponse(error); }
}
export async function POST(request:Request, context:Context) {
  try {
    if (request.headers.get("origin") && request.headers.get("origin") !== requestPublicOrigin(request)) throw new ApiError(403,"ORIGIN_FORBIDDEN","Use the application origin.");
    const p = await context.params, kind = z.enum(flowKinds).parse(p.kind), actor = await requireWorkContext(p.holdingSlug);
    const key = request.headers.get("Idempotency-Key"); if (!key) throw new ApiError(422,"COMMAND_KEY_REQUIRED","Idempotency-Key is required.");
    if(kind==='stock_count'&&await serviceCountWriterOwner(actor,p.id)==='service'){
      const command=await serviceCountCommand(request,actor,p.holdingSlug,{kind:'generic-assign',id:p.id},key);
      const flow=await serviceCountFlow(request,actor,p.holdingSlug,p.id,command.context);
      return Response.json(canonicalDestinationLinks({data:flow,command:{id:command.data.id,version:command.data.version}}),{headers:{"Cache-Control":"private, no-store","X-ERPX-Native-Count":"1"}});
    }
    if(kind==='journal'){
      const result=await nativeFieldJournalFlowCommand(request.clone(),actor,p.holdingSlug,p.id);
      if(result)return result;
    }
    if(kind==='invoice'){
      const result=await nativeServiceInvoiceFlowCommand(request.clone(),actor,p.holdingSlug,p.id);
      if(result){
        if(!result.ok)return result;
        const acknowledgement=await result.json();
        const readback=await nativeServiceInvoiceFlowReadback(request,actor,p.holdingSlug,p.id,acknowledgement.data);
        if(!readback)throw new ApiError(503,'NATIVE_FINANCE_CONTEXT_CHANGED','The invoice source changed. Retain the original request for retry.');
        return readback;
      }
    }
    const db = await requireFlowAccess(actor,kind,p.id,undefined,request.headers.get("cookie"));
    const input=schema.parse(await request.json());
    if(kind==="invoice"||kind==="journal")await withFinanceFlowAssignment(actor,key,tx=>assignFlowPrimary(tx??db,actor,kind,p.id,input,key),{kind,id:p.id});
    else await assignFlowPrimary(db,actor,kind,p.id,input,key);
    return Response.json(canonicalDestinationLinks({data:await (kind==="invoice"||kind==="journal"?financeDocumentFlow(actor,kind,p.id):resolveFlow(db,actor,kind,p.id))}),{headers:{"Cache-Control":"private, no-store"}});
  } catch (error) {
    if (error instanceof z.ZodError) return errorResponse(new ApiError(422,"VALIDATION_FAILED",error.issues[0]?.message ?? "Invalid input."));
    return errorResponse(error);
  }
}
