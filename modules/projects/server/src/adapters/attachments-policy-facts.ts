import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeProjectReadFirst,PROJECTS_RD_ATTACHMENT_PROJECT_DESCRIPTOR,PROJECTS_RD_ATTACHMENT_PROJECT_OWNER} from './native-projects-read';
type TargetRow={company_id:string;branch_id:string|null;department_id:string|null;version:number};
type OwnerRow=TargetRow&{lifecycle_status:string;is_owner:number};
export function policyProjectsFacts(db:SqlDatabase){return {
 readDescriptor:(facts:{targetId:string;companyId:string;targetType:string;}):Promise<TargetRow|null>=>facts.targetType==="project"?nativeProjectReadFirst<TargetRow>(PROJECTS_RD_ATTACHMENT_PROJECT_DESCRIPTOR,[facts.targetId,facts.companyId],db):Promise.resolve(null),
 readProject:(facts:{userId:string;targetId:string;companyId:string;}):Promise<OwnerRow|null>=>nativeProjectReadFirst<OwnerRow>(PROJECTS_RD_ATTACHMENT_PROJECT_OWNER,[facts.userId,facts.targetId,facts.companyId,facts.userId,facts.userId],db)
};}
