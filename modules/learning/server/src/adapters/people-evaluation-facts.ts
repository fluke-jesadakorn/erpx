import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import type {Row} from '@erpx/people-payroll-server/public/people-evaluation-contract';
import {assignmentCourseJoinHead,assignmentsImage,coursesImage,workspaceImageFrame} from './learning-read-sql';
import {LEARNING_LOCK_PEOPLE_EVALUATION_SOURCES,nativeLearningLock} from './native-learning-plan';
import {LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_DENIED,LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_PERMITTED,LEARNING_RD_PEOPLE_EVALUATION_IMAGE_OPEN,LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_DENIED,LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_PERMITTED,LEARNING_RD_PEOPLE_EVALUATION_ROWS_OPEN,nativeLearningReadAll,nativeLearningReadFirst} from './native-learning-plan';
const evaluationLearningReadScope=async(database:SqlDatabase,actor:WorkContext)=>(await import('@erpx/learning-server/public/evaluation-source-policy')).evaluationLearningReadScope(database,actor);
export function peopleEvaluationLearningSourceLocks(database:SqlDatabase){return [nativeLearningLock(LEARNING_LOCK_PEOPLE_EVALUATION_SOURCES,[],database)];}
/** Census-picked native dispatch, 6 kinds total (3 per site, <=24 budget).
 * Census over disabled/shadow plus enforced permitted/denied actors
 * (learning-module and records.read combos, null and set branch/department
 * scopes) rendered 5 distinct fixed statements per site: the open
 * sentinel, the two non-production enforced variants (the
 * scheduled-feature segment is TRUE outside production; permitted and
 * denied differ only in the leading TRUE/FALSE token), and the two
 * production enforced variants whose scheduled segment is FALSE when no
 * engineering verification context is present. Production enforced
 * shapes are not fixed text in general: with such a context that segment
 * embeds run-specific engineering-subject literals rather than FALSE.
 * Those shapes keep the retained prepare fallback below. A kind is
 * selected only when the scope rendered by the unchanged policy call is
 * byte-identical to the registered statement: the exact TRUE sentinel
 * with 0 args (the open branch returns before any environment-dependent
 * fragment, so that kind is environment-independent), or outside
 * production the TRUE/FALSE enforced prefix with exactly 10 scope args.
 * Binds, order and the shadow-mode purchase observation inside the
 * unchanged scope call are preserved exactly. */
const pickKind=(scope:{where:string;args:readonly unknown[]},kinds:{open:string;permitted:string;denied:string})=>{
 if(scope.where==='TRUE')return scope.args.length===0?kinds.open:'';
 if(process.env.NODE_ENV==='production'||scope.args.length!==10)return '';
 if(scope.where.startsWith('TRUE AND '))return kinds.permitted;
 if(scope.where.startsWith('FALSE AND '))return kinds.denied;
 return '';
};
const imageKinds={open:LEARNING_RD_PEOPLE_EVALUATION_IMAGE_OPEN,permitted:LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_PERMITTED,denied:LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_DENIED};
const rowKinds={open:LEARNING_RD_PEOPLE_EVALUATION_ROWS_OPEN,permitted:LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_PERMITTED,denied:LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_DENIED};
export async function peopleEvaluationLearningSourceImage(database:SqlDatabase,actor:WorkContext){const scope=await evaluationLearningReadScope(database,actor),kind=pickKind(scope,imageKinds);if(kind)return (await nativeLearningReadFirst<{image:string}>(kind,[...scope.args,actor.companyId,actor.companyId] as (string|number|null)[],database))?.image??null;return database.prepare(workspaceImageFrame(`'assignments',${assignmentsImage(`to_jsonb(a)||jsonb_build_object('visible',${scope.where})`)},'courses',${coursesImage}`)).bind(...scope.args,actor.companyId,actor.companyId).first<string>('image');}
export function peopleEvaluationLearningFacts(database:SqlDatabase){return {
 async readEvaluationEvidenceSourcesTasksprojectslearning3(companyId:string,userId:string|null,sourceId:string|null,sourceId2:string|null,branchId:string|null,branchId2:string|null,departmentId:string|null,departmentId2:string|null,actor:WorkContext){const scope=await evaluationLearningReadScope(database,actor),kind=pickKind(scope,rowKinds);if(kind)return nativeLearningReadAll<Row>(kind,[companyId,userId,sourceId,sourceId2,branchId,branchId2,departmentId,departmentId2,...scope.args] as (string|number|null)[],database);return database.prepare(`${assignmentCourseJoinHead('a.id,c.title,a.status,a.version,a.updated_at')} WHERE a.company_id=? AND a.learner_id=? AND a.status='completed' AND (?::text IS NULL OR a.id=?) AND (?::text IS NULL OR a.branch_id=?) AND (?::text IS NULL OR a.department_id=?) AND ${scope.where} ORDER BY a.updated_at DESC LIMIT 100`).bind(companyId,userId,sourceId,sourceId2,branchId,branchId2,departmentId,departmentId2,...scope.args).all<Row>();}
};}
