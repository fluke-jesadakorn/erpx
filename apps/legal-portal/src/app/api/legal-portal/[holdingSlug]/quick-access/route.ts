// App-owned entry; native session-preference port owns this surface via
// the product handler. Fail-closed classification lives in native-port.
import { GET as get, POST as post } from "@erpx/product-legal-portal-ui/routes/api/legal-portal/[holdingSlug]/quick-access/route";
import { bind } from "../../../../../native-port";
export const dynamic = "force-dynamic";
// Downstream port validates transport config (fails closed 503 before any
// write); no audited-denial code here — see native-port bind.
export const GET = bind(get);
export const POST = bind(post);
