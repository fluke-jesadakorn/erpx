import 'server-only';
import {createHash} from 'node:crypto';
import {permissionForRoles} from '@erpx/identity-access-ui/lib/permissions';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {StaffPolicyIdentityAccessFacts} from '@erpx/identity-access-server/public/operations-staff-policy-facts';
import type {LegacyRoutineAccess} from '@erpx/identity-access-server/public/rules/legacy-module-access';
import type {TemplateRow} from '@erpx/operations-server/domain/routines';
import {nativeOperationsReadAll,OPERATIONS_RD_LEGACY_ROUTINE_TEMPLATES} from './native-operations-read';
import {nativeOperationsLock,OPERATIONS_LOCK_LEGACY_ROUTINE_SOURCES} from './native-operations-plan';

/** One-off license evidence only. Actual commands still require their original
 * staff, creator, independent review and task configuration policies. */
export function lockLegacyRoutineAccess(database:SqlDatabase){
 return nativeOperationsLock(OPERATIONS_LOCK_LEGACY_ROUTINE_SOURCES,database).run();
}

/** Original activeStaff uses inclusive UTC employment dates. Re-review at the
 * next date boundary even if no lifecycle mutation changes an owner version. */
export function nextLegacyRoutineTransition(observedAt:number){
 return (Math.floor(observedAt/86_400_000)+1)*86_400_000;
}

export async function legacyRoutineAccess(database:SqlDatabase,companyId:string,assignment:{id:string;userId:string},now=Date.now()):Promise<LegacyRoutineAccess>{
 const original=StaffPolicyIdentityAccessFacts(database),staff=(await original.readReadActiveStaffResults(companyId,now,now,assignment.userId)).results;
 const owner=!!await original.readCompanyAuthorityEffect(assignment.id,companyId,permissionForRoles(['holding_owner']),now,now);
 // These are exactly the original get/list visibility alternatives. A private
 // orphan, another creator or a Project routine is not standalone coverage.
 // The statement is planned by the Operations native read port and executed on
 // the caller's open unit; this module carries no SQL for this read.
 const templates=(await nativeOperationsReadAll<TemplateRow>(OPERATIONS_RD_LEGACY_ROUTINE_TEMPLATES,[companyId,assignment.userId,owner?1:0],database)).results;
 const image={staff:staff.map(row=>({personId:row.person_id,engagementId:row.engagement_id,version:row.engagement_version,companyId:row.company_id,branchId:row.branch_id,departmentId:row.department_id,start:row.start_date,end:row.end_date})).sort((a,b)=>a.engagementId.localeCompare(b.engagementId)),templates};
 return {source:'operations/original-routines/v1',activeStaff:staff.length===1,retainedTemplates:templates.length,revision:createHash('sha256').update(JSON.stringify(image)).digest('hex')};
}
