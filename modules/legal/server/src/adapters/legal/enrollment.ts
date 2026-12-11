import "server-only";
import { SignJWT, jwtVerify } from "jose";
import { runtimeEnv, holdingBindingBySlug, holdingResources } from "../../../../../../platform/runtime/server/src/public/runtime";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { createLegalEnrollmentAccess } from "@erpx/legal-server/application/enrollment";
import { legalEnrollmentAudience } from "@erpx/legal-server/domain/enrollment";
import {legalPortalPurchasePredicate} from '@erpx/legal-server/adapters/portal-purchases';
import {scheduledFeaturePredicate} from "@erpx/pms-server/public/feature-availability";
import {engineeringVerificationPredicate,engineeringVerificationContext} from "@erpx/platform-administration-server/public/engineering-verification";
import {nativeLegalReadFirst} from '../native-legal-read';
export function enrollmentToken(secret: string, slug: string, shareId: string, expiresAt: number) { return new SignJWT({ slug, shareId }).setProtectedHeader({ alg: "HS256" }).setAudience(legalEnrollmentAudience).setIssuedAt().setExpirationTime(Math.floor(expiresAt / 1000)).sign(new TextEncoder().encode(secret)); }
export async function enrollmentAccess(token: string) {
  const env = await runtimeEnv();
  return createLegalEnrollmentAccess({ verify: async token => (await jwtVerify(token, new TextEncoder().encode(env.BETTER_AUTH_SECRET), { algorithms: ["HS256"], audience: legalEnrollmentAudience })).payload, clock: { now: () => Date.now() }, error: (status, code, message) => new ApiError(status, code, message), load: async slug => {
    const binding = await holdingBindingBySlug(slug), { write } = await holdingResources(binding.id);
    return { resource: { write, env }, share: async (id, now) => { const purchase = await legalPortalPurchasePredicate('i'); const scheduled = scheduledFeaturePredicate('i.company_id', 'legal'); const engContext = engineeringVerificationContext(); let kind: string | null = null; let extra: (string | number | null)[] = []; if (purchase === 'TRUE') kind = 'legal_rd_enrollment_share_open'; else if (scheduled === 'TRUE') kind = 'legal_rd_enrollment_share_enf'; else if (process.env.NODE_ENV === 'production' && engineeringVerificationPredicate('engineering_subject.company_id') === 'FALSE' && scheduled.startsWith('EXISTS(') && scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'") && purchase.endsWith(`${scheduled})`)) kind = 'legal_rd_enrollment_share_prod'; else if (engContext && scheduled.includes('engineering_verification_contexts') && purchase.endsWith(`${scheduled})`)) { kind = 'legal_rd_enrollment_share_eng'; extra = ['enf', scheduled]; } if (!kind) throw new ApiError(500, 'NATIVE_LEGAL_READ_PLAN_INVALID', 'The native Legal read plan was invalid.'); return nativeLegalReadFirst<{ email: string; id: string }>(kind, [id, now, ...extra], write); } };
  } })(token);
}
