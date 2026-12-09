import {identitySnapshotSources as organizationSnapshotSources} from '@erpx/organization-server/public/identity-snapshot-sources';
import { executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import {planIdentityAssertion,planIdentityControlRead,planIdentityStatement,PC_ASSIGNMENT_SHARE,PC_WORKFLOW_ACTIVE_CONTEXT,PC_WORKFLOW_ACTIVE_CONTEXT_LOCK,PC_WORKFLOW_ACTIVE_GRANT,PC_WORKFLOW_ASSIGNMENT_GUARD,PC_WORKFLOW_ASSIGNMENT_VERSION_GUARD,PC_WORKFLOW_CONTEXT_GUARD} from './native-control-read-plan';
const organizationSources=organizationSnapshotSources();
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import type {CommandActor} from "@erpx/workflow-server/public/commands-contract";
export type WorkflowAssertionPort=(db:SqlDatabase,id:string,step:string,query:string,args?:(string|number|null)[])=>SqlStatement;
export function createWorkflowCommandGuards(assertion:WorkflowAssertionPort){
 if(typeof assertion!=='function')throw new Error('WORKFLOW_ASSERTION_PORT_REQUIRED');
function workflowWorkContextGuards(db:SqlDatabase,actor:CommandActor,id:string):SqlStatement[]{
 return (actor.authority ? [
       planIdentityStatement(db,PC_WORKFLOW_ACTIVE_CONTEXT_LOCK,[actor.authority.sessionId,actor.companyId]),
       planIdentityAssertion(db,id,'work-context',PC_WORKFLOW_CONTEXT_GUARD,[actor.authority.sessionId,actor.companyId,actor.userId,actor.assignmentId,actor.authority.revision,actor.authority.assignmentVersion]),
       planIdentityStatement(db,PC_ASSIGNMENT_SHARE,[actor.assignmentId]),
       planIdentityAssertion(db,id,'assignment-version',PC_WORKFLOW_ASSIGNMENT_VERSION_GUARD,[actor.assignmentId,actor.authority.assignmentVersion,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId]),
      ]:[]);
}
function workflowAssignmentGuard(db:SqlDatabase,actor:CommandActor,id:string){return planIdentityAssertion(db,id,"assignment",PC_WORKFLOW_ASSIGNMENT_GUARD,[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId]);}
 return Object.freeze({workflowWorkContextGuards,workflowAssignmentGuard});
}
export function workflowAssignmentAuthorityProjection(){return "(SELECT jsonb_build_object('scopeKind',scope_kind,'scopeNodeId',scope_node_id) FROM assignments WHERE id=?)";}
export async function workflowActiveContext(db:SqlDatabase,actor:CommandActor){const plan=await planIdentityControlRead(PC_WORKFLOW_ACTIVE_CONTEXT,[actor.authority!.sessionId,actor.companyId]);return executeNativeFirst<{revision:number;assignment_id:string;assignment_version:number}>(db, plan);}
export async function workflowActiveGrant(db:SqlDatabase,actor:CommandActor,now:number){const plan=await planIdentityControlRead(PC_WORKFLOW_ACTIVE_GRANT,[actor.authority!.sessionId,actor.companyId,actor.userId,actor.assignmentId,actor.userId,actor.role,actor.authority!.assignmentVersion,now,now,now]);return executeNativeFirst(db, plan);}
