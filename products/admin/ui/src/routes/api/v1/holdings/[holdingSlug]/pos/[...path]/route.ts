import { POST as posPost } from "@erpx/pos-ui/routes/api/v1/holdings/[holdingSlug]/pos/[...path]/route";

type Context = { params: Promise<{ holdingSlug: string; path?: string[] }> };
const operations = new Set(["connection/create", "connection/refresh"]);

/** The Company Stripe page is served by the admin app, but provider setup is a
 * POS-owner command. Expose only that page's two native operations here. */
export async function POST(request: Request, context: Context) {
  const { path = [] } = await context.params;
  if (!operations.has(path.join("/"))) return new Response("Not Found", { status: 404 });
  return posPost(request, context as Parameters<typeof posPost>[1]);
}
