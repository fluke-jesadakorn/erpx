// App-owned entry; native Legal + Files ports own this surface via the
// product handler. Fail-closed classification lives in native-port.
import { GET as get, POST as post } from "@erpx/product-legal-portal-ui/routes/api/legal-portal/[holdingSlug]/[[...path]]/route";
import { fileBind } from "../../../../../native-port";
export const dynamic = "force-dynamic";
// fileBind: audited FILE_UNAVAILABLE keeps its precise 503 (see native-port).
export const GET = fileBind(get);
export const POST = fileBind(post);
