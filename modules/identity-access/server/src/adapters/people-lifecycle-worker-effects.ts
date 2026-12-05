import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import { stageLifecycleAppliedPackage } from "@erpx/people-payroll-server/public/identity-applied-package-effects";
import { executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_LIFECYCLE_WORKER_AUTHORITY, planIdentityControlRead } from './native-control-read-plan';
import type { PoolClient, QueryResult } from 'pg';
export function lifecycleIdentityEffects(client: PoolClient) {
    return { applyEffect(company_id: string, person_id: string, effective_at: number) { return nativeIdentityWrite("w_e02e16d099d9", [company_id, person_id, effective_at]); },
        applyEffect2(company_id: string, person_id: string) { return nativeIdentityWrite("w_39048208fdaf", [company_id, person_id]); },
        async readValid(authorizing_assignment_id: string, now: number) { const plan = await planIdentityControlRead(PC_LIFECYCLE_WORKER_AUTHORITY, [authorizing_assignment_id, now]); return executeNativeQuery<QueryResult<Record<string, unknown>>>(client, plan); },
        applyEffect7(company_id: string, person_id: string, effective_at: number, id: string) { return nativeIdentityWrite("w_worker_effect_revoke", [company_id, person_id, effective_at, id]); },
        applyEffect8(company_id: string, person_id: string, effective_at: number, id: string) { return nativeIdentityWrite("w_worker_effect_revoke_cutoff", [company_id, person_id, effective_at, id]); },
        applyEffect11(id: string, now: number) { return stageLifecycleAppliedPackage(client,id,now); },
        applyEffect22(value: string, company_id: string, id: string, value2: string, now: number) { return nativeIdentityWrite("w_3ee473c1b14f", [value, company_id, id, value2, now]); } };
}
