import 'server-only';
import {fragments} from './read-fragments';
/** Fixed explicit-column owning projections; retains the consumer's supplied statement snapshot. */
export function peoplePayrollFinalOwnerProjections(){return {
  "payroll_cancellation_flow_routes_f_from": fragments.payrollCancellationFlowRoutesFrom,
  "people_lifecycle_command_receipts_from": fragments.peopleLifecycleCommandReceiptsFrom,
  "workflow_approvals_facts_approval_steps_from": fragments.workflowApprovalsStepsFrom,
  "workflow_approvals_facts_approval_instances_from": fragments.workflowApprovalsInstancesFrom
} as const;}
