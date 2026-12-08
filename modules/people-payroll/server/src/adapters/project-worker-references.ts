import 'server-only';
import {createHash} from 'node:crypto';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_PROJECT_WORKER_REFERENCE} from './native-people-payroll-read';
import {nativePpLock} from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {PP_LOCK_PROJECT_WORKER_REFERENCES} from './pp-lock-tail-r68-native';

/** Projects includes worker references; it never acquires private HR authority.
 * The original Operations activeStaff owner still decides actual eligibility,
 * including account linking and cross-branch project membership. */
export function projectWorkerReferenceSourceReadLocks(database:SqlDatabase){
 return [nativePpLock(PP_LOCK_PROJECT_WORKER_REFERENCES,[]).withContext({db:database})];
}
export async function projectWorkerReferenceWitness(database:SqlDatabase,companyId:string,userIds:readonly string[]){
 const users=JSON.stringify([...new Set(userIds)].sort()),image=(await nativePeoplePayrollReadAll<{image:string|null}>(PEOPLE_PAYROLL_RD_PROJECT_WORKER_REFERENCE,[companyId,users],database)).results[0]?.image??null;
 return createHash('sha256').update(image??'null').digest('hex');
}
