import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import type { GraphTask } from '@erpx/projects-server/public/project-structure';
import {nativeOperationsReadAll} from './native-operations-read';
export function projectStructureSources(db: SqlDatabase) {
    return { async graphTasks(projectId: string, companyId: string) {
            return nativeOperationsReadAll<GraphTask>('operations_rd_project_structure_tasks',[projectId,companyId],db);
        } };
}
