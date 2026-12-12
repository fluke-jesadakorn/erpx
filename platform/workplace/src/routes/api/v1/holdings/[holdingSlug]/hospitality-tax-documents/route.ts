import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { z } from 'zod';
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { errorResponse } from "@erpx/platform-runtime-server/public/http";
import { taxDocumentView } from "@erpx/finance-server/public/hospitality-tax-documents";

type Context={params:Promise<{holdingSlug:string}>};
export async function GET(request:Request,context:Context) {
  try {
    const actor=await requireWorkContext((await context.params).holdingSlug);
    const invoiceId=z.string().uuid().parse(new URL(request.url).searchParams.get('invoiceId'));
    return Response.json(canonicalDestinationLinks({data:await taxDocumentView(actor,invoiceId)}),{headers:{'Cache-Control':'private, no-store'}});
  } catch(error) { return errorResponse(error); }
}
