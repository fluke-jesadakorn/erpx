import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import type { GraphTask } from '@erpx/projects-server/public/project-structure';
import {nativeOperationsReadAll,OPERATIONS_RD_PROJECT_STRUCTURE_TASKS} from './native-operations-read';
export function projectStructureSources(db: SqlDatabase) {
    return { async graphTasks(projectId: string, companyId: string) {
            return nativeOperationsReadAll<GraphTask>(OPERATIONS_RD_PROJECT_STRUCTURE_TASKS,[projectId,companyId],db);
        } };
}
