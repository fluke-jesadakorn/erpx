import { nativePrepare } from '@erpx/identity-access-server/public/native-identity-write';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import { PC_BETA_ACCEPTED_ASSIGNMENT, PC_BETA_INVITER_GUARD, PC_BETA_REVIEWED_INVITATION, PC_BETA_REVIEWED_PARENT_GUARD, PC_BETA_REVIEWED_ROLE_GUARD, planIdentityGuard } from './native-control-read-plan';
import { executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { planIdentityControlRead } from './native-control-read-plan';
export function betaInvitationSources(db:SqlDatabase){return {async acceptedAssignment(value:string,id:string,now:number){return executeNativeFirst(db, await planIdentityControlRead(PC_BETA_ACCEPTED_ASSIGNMENT, [value, id, now]));},
async reviewedInvitation(company_id:string,id:string){return executeNativeFirst<{
      payload: {
        parentId: string;
        grants: {
          roleId: string;
          expectedRoleRevision: number;
          scopeKind: string;
          scopeNodeId: string | null;
          validUntil: number;
        }[];
      };
    }>(db, await planIdentityControlRead(PC_BETA_REVIEWED_INVITATION, [company_id, id]));},
guardInviter(key:string,value:"inviter-still-authorized",invited_by:string,company_id:string,now:number,now2:number){return planIdentityGuard(db, company_id, key, value, PC_BETA_INVITER_GUARD, [invited_by, company_id, now, now2]);},
guardReviewedParent(key:string,value:"reviewed-parent",parentId:string,now:number,id:string,company_id:string,now2:number){return planIdentityGuard(db, company_id, key, value, PC_BETA_REVIEWED_PARENT_GUARD, [parentId, now, id, company_id, now2]);},
guardReviewedRole(key:string,value:string,roleId:string,company_id:string,expectedRoleRevision:number){return planIdentityGuard(db, company_id, key, value, PC_BETA_REVIEWED_ROLE_GUARD, [roleId, company_id, expectedRoleRevision]);},
prepareItAssignment(value:string,id:string,company_id:string,now:number,validUntil:number,parentId:string){return nativePrepare("w_ca99a9314958")
              .bind(
                value,
                id,
                company_id,
                now,
                validUntil,
                parentId,
              );}};}
