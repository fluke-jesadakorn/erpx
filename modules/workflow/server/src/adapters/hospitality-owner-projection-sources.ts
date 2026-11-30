import "server-only";
import {approvalInstancesSql,approvalStepsSql,auditEventsSql} from './approval-projection-sources';
import {fragments} from './read-fragments';
/** Closed owner projections for hospitality, Files and Runtime native joins. Callers retain original guards, filters and binds in one supplied statement/transaction. No SQL or table input is accepted. */
export const hospitalityOwnerProjectionSources = {
  approval_decisions: fragments.approvalDecisions,
  approval_instances: approvalInstancesSql,
  approval_steps: approvalStepsSql,
  audit_events: auditEventsSql,
} as const;
