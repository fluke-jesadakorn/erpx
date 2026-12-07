import {ppRd38SinglePredTail} from './pp-read-tail-r38-sources';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_ORGANIZATION_DRAFT_LIFECYCLE_CASES} from './native-people-payroll-read';
export async function organizationDraftLifecycleCases(db:SqlDatabase,companyId:string){return (await nativePeoplePayrollReadAll<{id:string;engagement_id:string;person_id:string;workflow:string;status:string;version:number;definition:{positionId?:string}}>(PEOPLE_PAYROLL_RD_ORGANIZATION_DRAFT_LIFECYCLE_CASES,[companyId],db)).results;}
export async function organizationDraftLeaveAssignments(db:SqlDatabase,companyId:string){return (await db.prepare(ppRd38SinglePredTail('engagement_id,id,policy_version_id,effective_from,effective_to,version', 'leave_policy_assignments', 'company_id', ' ORDER BY engagement_id,id')).bind(companyId).all<{engagement_id:string}&Record<string,unknown>>()).results;}
