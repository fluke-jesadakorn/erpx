import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {planIdentityStatement,PC_ORGANIZATION_CHANGE_ASSIGNMENT_ACTIVE} from "./native-control-read-plan";
export async function organizationChangeAssignmentActive(db:SqlDatabase,actor:WorkContext){
  return !!await planIdentityStatement(db,PC_ORGANIZATION_CHANGE_ASSIGNMENT_ACTIVE,[actor.assignmentId,actor.userId,actor.companyId,actor.role]).first();
}
