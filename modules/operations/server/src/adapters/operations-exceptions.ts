import { hasModuleAccess } from '@erpx/platform-catalogue/module-access';
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkItem } from "@erpx/work-projection-ui/lib/work-item";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { visibleSourceRecord } from "@erpx/records-server/public/source-record-policy";
import { holdingResources as nativeHoldingResources } from '../../../../../platform/runtime/server/src/public/runtime';
import { ApiError as NativeApiError } from '@erpx/platform-runtime-server/public/http';
import { type Row, type Exception } from '@erpx/operations-server/domain/operations-exceptions';
import { createOperationsExceptionsApplication, type OperationsExceptionsRepository } from '@erpx/operations-server/application/operations-exceptions';
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { OperationsExceptionsIdentityAccessFacts } from '@erpx/identity-access-server/public/operations-operations-exceptions-facts';
import { nativeOperationsReadAll, OPERATIONS_RD_OPERATIONS_QUEUE_POLICIES, OPERATIONS_RD_OPERATIONS_EXCEPTION_EVENTS } from './native-operations-read';
import { nativeLane28ExceptionCandidates } from './native-lane-28/client';
function application() {
    let database!: SqlDatabase;
    const repository: OperationsExceptionsRepository<SqlStatement> = {
        async readOperationsWorkspaceCandidatespoliciespeople(value: (string | null)[]) {
            // The owner executes the bounded candidate statement with sqlx on
            // the mounted native lane-28 route. This port only transports the
            // scope and keeps the Records source-visibility check below.
            const rows = await nativeLane28ExceptionCandidates(
                String(value[0]), value[1] ?? null, value[3] ?? null,
            );
            return { results: rows as readonly Exception[] as Exception[] };
        },
        readOperationsWorkspaceCandidatespoliciespeople2(companyId: string) { return nativeOperationsReadAll<Row>(OPERATIONS_RD_OPERATIONS_QUEUE_POLICIES,[companyId],database); },
        readOperationsWorkspaceCandidatespoliciespeople3(...args) { return OperationsExceptionsIdentityAccessFacts(database).readOperationsWorkspaceCandidatespoliciespeople3(...args); },
        readOperationsExceptionDetailEffect(recordId: string) { return nativeOperationsReadAll<Row>(OPERATIONS_RD_OPERATIONS_EXCEPTION_EVENTS,[recordId],database); } };
    return createOperationsExceptionsApplication({ repository, clock: { now: Date.now }, prepare: async (holding) => {
            database = (await nativeHoldingResources(holding)).write;
        }, requirePermission: (actor, permission) => fromNativeSync(() => requirePermission(actor, permission)), visibleSourceRecord: (...args) => fromNative(() => visibleSourceRecord(...args, database)) });
}
async function fromNative<Result>(run: () => Promise<Result> | Result): Promise<Result> {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof NativeApiError)
            throw new BusinessRuleError(error.status, error.code, error.message);
        throw error;
    }
}
async function invoke<Result>(run: () => Promise<Result>) {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof BusinessRuleError)
            throw new NativeApiError(error.status, error.code, error.message);
        throw error;
    }
}
export async function operationsWorkspace(a: WorkContext) { return invoke(() => application().operationsWorkspace(a)); }
export async function operationsExceptionDetail(a: WorkContext, recordId: string) { return invoke(() => application().operationsExceptionDetail(a, recordId)); }
export async function operationsExceptionWork(a:WorkContext,nativeField?:()=>Promise<WorkItem[]>):Promise<WorkItem[]>{
 if(!hasModuleAccess(a.modules,'operations'))return [];
 if(!hasModuleAccess(a.modules,'field_service'))return invoke(()=>application().operationsExceptionWork(a));
 if(!nativeField)throw new NativeApiError(503,'NATIVE_FIELD_OPERATIONS_WORK_REQUIRED','The native Field operations work source must be connected.');
 // Legacy queries exclude Field rows. A failed native source propagates; it
 // never falls back to a stale SQL or cached Field queue.
 const [legacy,native]=await Promise.all([invoke(()=>application().operationsExceptionWork(a)),nativeField()]);
 return [...legacy,...native];
}
function fromNativeSync<Result>(run: () => Result): Result {
    try {
        return run();
    }
    catch (error) {
        if (error instanceof NativeApiError)
            throw new BusinessRuleError(error.status, error.code, error.message);
        throw error;
    }
}
