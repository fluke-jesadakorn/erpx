import {ssoAudienceForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import 'server-only';
import { productIds } from '@erpx/platform-contracts/product-registry';
import { productHostForHost, requestProductOrigin } from '@erpx/platform-runtime-ui/lib/product-hosts';
import { sessionFromRequest } from '@erpx/identity-access-server/public/account-session';
import { nativeProviderContextRead, nativeProviderContextSelect } from '@erpx/identity-access-server/adapters/provider-context-native';
import { ApiError } from '@erpx/platform-runtime-server/public/http';

/** Presentation bridge for authenticated staff hosts. The native owner router
 * resolves Platform assignments, IAM authority, versions, CAS, receipts and
 * audit in one serializable Control transaction. */
function actorFor(request: Request) {
  const host = request.headers.get('host');
  const audience = ssoAudienceForHost(host);
  return async () => {
    const session = await sessionFromRequest(request);
    if (!session) throw new ApiError(401, 'SIGN_IN_REQUIRED', 'Sign in again to continue.');
    return {
      userId: session.user.id,
      sessionId: session.session.id,
      audience: audience ?? undefined,
      publicHost: host ?? undefined,
      origin: (audience ? requestProductOrigin(audience, request.headers) : null) ?? (host ? `https://${host}` : undefined),
    };
  };
}
export async function providerContextStoreForRequest(request: Request) {
  const actor = actorFor(request);
  return {
    read: async () => nativeProviderContextRead(await actor()),
    select: async (input: Parameters<typeof nativeProviderContextSelect>[1], key: string) =>
      nativeProviderContextSelect(await actor(), input, key, true),
  };
}
export async function providerSwitcherStore(request: Request) {
  const audience = productHostForHost(request.headers.get('host'));
  if (!audience || !['apps', 'admin', ...productIds].includes(audience)) throw new ApiError(404, 'NOT_FOUND', 'Not found.');
  return providerContextStoreForRequest(request);
}
