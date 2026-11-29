import { providerCommercialApi } from "@erpx/commercial-server/public/provider-commercial";

export const dynamic = "force-dynamic";

/** Every Platform Commercial operation keeps one exact native ingress:
 * Account Cookie + Platform Commercial authority are verified by Rust. */
async function handle(
  request: Request,
  { params }: { params: Promise<{ path?: string[] }> },
) {
  return providerCommercialApi(request, (await params).path ?? []);
}

export { handle as GET, handle as POST };
