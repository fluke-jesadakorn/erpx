import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeWorkflowReadFirst } from './native-workflow-read';
import { fragments } from './read-fragments';
export const financeSourceRevisionSql = fragments.financeSourceRevision;
export async function financeSourceRevision(db: SqlDatabase, companyId: string) { return Number((await nativeWorkflowReadFirst<{revision: number}>('wf_native_finance_source_revision', [companyId], companyId, db))?.revision ?? 0); }
