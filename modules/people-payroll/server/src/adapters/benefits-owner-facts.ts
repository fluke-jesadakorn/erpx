import {PP_RD15_PEOPLE_SNAPSHOT_SQL} from './pp-read-tail-r15-sources';
import {ppRd45EngagementProjection} from './pp-read-tail-r45-sources';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {benefitActivePerson, benefitReadImage, benefitSourceWitness} from './pp-read-tail-r69-native';
import {nativePpLock} from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {PP_LOCK_TABLE_BENEFITS_PEOPLE_SOURCE} from './pp-lock-tail-r68-native';
export function activeBenefitPerson(db:SqlDatabase,companyId:string,userId:string){return benefitActivePerson<{id:string;engagement_id:string;branch_id:string|null;department_id:string|null}>(db,companyId,userId);}
export const benefitElectionEmployeeName=()=>"SELECT legal_name FROM hr_people WHERE id=e.person_id";
export const benefitDependentParticipants=()=>"JOIN hr_people p ON p.id=d.person_id AND p.company_id=d.company_id LEFT JOIN LATERAL (SELECT x.branch_id,x.department_id FROM hr_engagements x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON true";
export const benefitElectionParticipants=()=>"JOIN hr_people p ON p.id=x.person_id AND p.company_id=x.company_id JOIN hr_engagements e ON e.id=x.engagement_id AND e.company_id=x.company_id";

/** Benefits leases these included worker references before the first command
 * snapshot. It does not require a separate People-directory purchase. */
export function benefitPeopleSourceLocks(database:SqlDatabase){return [nativePpLock(PP_LOCK_TABLE_BENEFITS_PEOPLE_SOURCE,[]).withContext({db:database})];}
export async function benefitPeopleSourceWitness(database:SqlDatabase,companyId:string,personId:string){
 return benefitSourceWitness(database,companyId,personId);
}

/** Closed minimal relations for the original Benefits sensitive-file policy. */
export const benefitAttachmentPeopleSources={
 people:PP_RD15_PEOPLE_SNAPSHOT_SQL,
 engagements:ppRd45EngagementProjection("id,person_id,company_id,branch_id,department_id,status,version,start_date"),
} as const;

/** Complete point facts stay inside the Benefits private read transaction.
 * Included worker references do not confer People-directory access. */
export function benefitAttachmentPeopleReadImage(database:SqlDatabase,companyId:string,personId:string|null,userId:string){
 return benefitReadImage(database,companyId,personId,userId);
}
