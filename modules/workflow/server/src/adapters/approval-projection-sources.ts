import "server-only";
import { selectHeadSql } from './closed-projection-sources';
import { fragments } from './read-fragments';
/** Byte-identical closed projection fragments shared by owner join modules. Values are fixed SQL; callers retain their own scope/authority filters and supply no SQL or relation name. */
export const approvalInstancesSql = fragments.approvalInstances;
export const approvalStepsSql = fragments.approvalSteps;
/** Byte-identical star-projection span shared by the by-instance step read and the Work settlement step read; emitted SQL is unchanged. */
export const approvalStepsStarSql = fragments.approvalStepsStar;
export const approvalStepsByInstanceSql = `${approvalStepsStarSql} WHERE instance_id=? ORDER BY ordinal`;
/** Byte-identical prefix shared by the approval-instance star reads; callers keep their own filters and bind order, emitted SQL is unchanged. */
export const approvalInstancesStarWhereSql = fragments.approvalInstancesStarWhere;
/** Byte-identical generator family for approval-step ordinal point reads: callers choose the projection, the emitted SQL is unchanged. */
export const approvalStepByOrdinalSql = (columns: string): string => `${selectHeadSql}${columns} FROM approval_steps WHERE instance_id=? AND ordinal=?`;
export const auditEventsSql = fragments.auditEvents;
