import {workflowFinalOwnerProjections as identityaccessFinalOwnerProjections} from "@erpx/identity-access-server/public/workflow-final-owner-projections";
import {approverUnionProjectionSql} from './json-each-sources';
import {fill, fragments} from './read-fragments';
const identityaccessFinalSources=identityaccessFinalOwnerProjections();
import type {ApprovalKind} from '@erpx/workflow-server/domain/approvals';
export function participantSql(
  kind: ApprovalKind,
  alias: string,
  userParameter = "?",
  activeAssignment?: string,
) {
  const roleCheck=activeAssignment ? fill(fragments.participantRoleCheck, {
    from: identityaccessFinalSources.approval_participant_projection_assignments_aa_from,
    active: activeAssignment,
  }) : "";
  return fill(fragments.participant, {
    kind,
    alias,
    user: userParameter,
    union: approverUnionProjectionSql('step'),
    role: roleCheck,
  });
}
