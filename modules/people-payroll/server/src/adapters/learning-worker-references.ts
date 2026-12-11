import 'server-only';
import {createHash} from 'node:crypto';
import {nativePeoplePayrollReadAll} from './native-people-payroll-read';
import {nativePpLock} from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {PP_LOCK_LEARNING_WORKER_SOURCES} from './pp-lock-tail-r68-native';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';

/** Learning's included learner foundation exposes identity and placement only.
 * Its original reviewer scope applies before rows are returned or selected.
 * Learning owns the current IAM and purchased-capability decision; no People
 * directory, compensation, contact or lifecycle authority is implied. */
const args=(actor:WorkContext)=>[actor.companyId,actor.branchId,actor.branchId,actor.departmentId,actor.departmentId];
export function learningWorkerReferenceSourceReadLocks(database:SqlDatabase){
 return [nativePpLock(PP_LOCK_LEARNING_WORKER_SOURCES,[]).withContext({db:database})];
}
/** Opaque, server-only full source image. A legitimate Learning mutation never
 * changes its worker's native People records. Include inactive/merged records
 * so a concurrent or deferred eligibility change cannot disappear as zero. */
export async function learningWorkerReferenceWitness(database:SqlDatabase,companyId:string,userId:string|null=null){
 const image=await nativePeoplePayrollReadAll<{image:string|null}>('people_payroll_rd_learning_worker_witness',[companyId,userId,userId],database).then(result=>result.results[0]?.image??null);
 return createHash('sha256').update(image??'null').digest('hex');
}
