import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import "server-only";
import {learningWorkerReferenceWitness} from '@erpx/people-payroll-server/public/learning-worker-references';
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type {Row} from '@erpx/commerce-server/public/commerce';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { hasModuleAccess } from "@erpx/platform-catalogue/module-access";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { createLearningExecutiveEvidence, createLearningWork, type LearningExecutiveEvidenceMetric } from "@erpx/learning-server/application/learning";
import type { LearningAssignment as Assignment } from "@erpx/learning-server/domain/learning";
import {learningActionSchema} from "@erpx/learning-server/domain/learning";
import {withLearningPurchasedCommand,requireLearningPurchasedRead,type LearningCapability} from "@erpx/learning-server/adapters/purchases";
import {LEARNING_RD_ASSIGNMENT_COMMAND_WITNESS,LEARNING_RD_ASSIGNMENT_REFERENCE_SOURCE,LEARNING_RD_ASSIGNMENT_REQUIRED_FOR,LEARNING_RD_LEARNER_REFERENCE_ASSIGNMENTS,LEARNING_RD_LEARNER_REFERENCE_COURSE,nativeLearningReadFirst} from "./native-learning-plan";
import {nativeLearningEvidenceRow,type NativeLearningEvidenceRow} from "./native-lane-31/client";
export type { LearningExecutiveEvidenceMetric } from "@erpx/learning-server/application/learning";
function access(a: WorkContext, write = false) {
  requirePermission(a, write ? "records.write" : "records.read");
  if (!hasModuleAccess(a.modules, "learning"))
    throw new ApiError(
      403,
      "MODULE_FORBIDDEN",
      "Your current role cannot access Learning.",
    );
}
type DatabaseSource = SqlDatabase | (() => Promise<SqlDatabase>);
const databaseSource = (source: DatabaseSource) => typeof source === "function" ? source : async () => source;
function lazyDatabase(a: WorkContext) { let resource: Promise<SqlDatabase> | null = null; return () => resource ??= holdingResources(a.holdingId).then(resources => resources.write); }
/* Native learning workspace/detail reads are owned by the mounted axum port
 * (@erpx/learning-server/public/native-learning). The TypeScript workspace and
 * detail readers were read-only and are retired; no TS fallback remains. */
/* r5 read-tail family: the four assignment-child images formerly composed here
 * are retired; the native owner plan now owns the complete witness statement. */
function assignmentWitness(actor:WorkContext,id:string){return async(write:SqlDatabase)=>
 JSON.stringify(await nativeLearningReadFirst<Record<string,unknown>>(LEARNING_RD_ASSIGNMENT_COMMAND_WITNESS,[id,actor.companyId],write));
}
function learnerReferenceWitness(actor:WorkContext,learnerId:string,courseId:string){return async(write:SqlDatabase)=>JSON.stringify({
 people:await learningWorkerReferenceWitness(write,actor.companyId,learnerId),
 course:await nativeLearningReadFirst<string>(LEARNING_RD_LEARNER_REFERENCE_COURSE,[courseId,actor.companyId],write),
 assignments:await nativeLearningReadFirst<string>(LEARNING_RD_LEARNER_REFERENCE_ASSIGNMENTS,[actor.companyId,learnerId],write),
 });}
function assignmentReferenceWitness(actor:WorkContext,id:string){return async(write:SqlDatabase)=>{
 const source=await nativeLearningReadFirst<{learner_id:string;course_id:string}>(LEARNING_RD_ASSIGNMENT_REFERENCE_SOURCE,[id,actor.companyId],write);
 return source?learnerReferenceWitness(actor,source.learner_id,source.course_id)(write):'null';
 };}
// Wave 3: assignment writes execute only in the native axum Learning route
// (learning_http ChangeAssignment). No TypeScript SQL writer remains for this
// capability; callers must use the native command client and fail closed.
function learningAssignmentChanges(_source:DatabaseSource){
  return (_a:WorkContext,_id:string,_input:unknown,_key:string):Promise<never>=>Promise.reject(new ApiError(503,'NATIVE_LEARNING_UNAVAILABLE','The native Learning assignment command is unavailable.'));
}
export function nativeLearningAssignmentChanges(source:DatabaseSource){return async(a:WorkContext,id:string,raw:unknown,key:string)=>{
 access(a,true);const input=learningActionSchema.parse(raw);
 return withLearningPurchasedCommand(await databaseSource(source)(),a,{key,operation:`learning.assignment.${input.action}`,target:{kind:"assignment",id},purpose:"settle-existing",capabilities:["learn.assignments"],permission:input.action==="waive"||input.action==="cancel"?"records.review":"records.write",existing:true,sourceWitness:assignmentWitness(a,id),readOnlySourceWitness:assignmentReferenceWitness(a,id),
 additionalCapabilities:async write=>{
  if(input.action!=="complete"&&input.action!=="waive")return [];
  const row=await nativeLearningReadFirst<{required_for:string|null}>(LEARNING_RD_ASSIGNMENT_REQUIRED_FOR,[id,a.companyId],write);
  const caps:LearningCapability[]=["learn.results"];if(row?.required_for)caps.push("learn.certificates");return caps;
 }},write=>learningAssignmentChanges(write)(a,id,input,key));
};}
export async function changeLearningAssignment(a:WorkContext,id:string,raw:unknown,key:string){return nativeLearningAssignmentChanges(lazyDatabase(a))(a,id,raw,key);}
/* Native learning assignment detail (history/handoff/certificate) is owned by
 * the mounted axum port; the TS detail reader and its export are retired. */
/* Native evidence-detail reads are owned by the mounted axum port
 * (native_lane_31). The two former inline SQL readers are retired; the retained
 * TypeScript consumer only transports bounded identities and validates the
 * projected row. There is no SQL fallback. */
const evidenceRow=(row:NativeLearningEvidenceRow|null)=>row?(Object.fromEntries(Object.entries(row).filter(([,value])=>value!==undefined)) as Row):null;
export function nativeLearningExecutiveEvidence(_db:SqlDatabase){return createLearningExecutiveEvidence({authorize:access,error:violation=>new ApiError(violation.status,violation.code,violation.message),
 completions:(a,id,range)=>nativeLearningEvidenceRow(a,"learning-completions",id,range).then(evidenceRow),
 overdue:(a,id)=>nativeLearningEvidenceRow(a,"overdue-required-learning",id).then(evidenceRow),
 });}
export async function learningExecutiveEvidenceRow(db:SqlDatabase,a:WorkContext,metric:LearningExecutiveEvidenceMetric,recordId:string,range?:{from:number;toExclusive:number}){await requireLearningPurchasedRead(db,a,metric==="learning-completions"?"learn.results":"learn.assignments");return nativeLearningExecutiveEvidence(db)(a,metric,recordId,range);}
/* Native learning work read. The mounted axum workspace route owns the scoped
 * assignments + eligibility SQL and applies results-history redaction before
 * the rows leave the owner; the TS work projection consumes that payload. The
 * learnerEligible predicate kept at module scope remains for the transactional
 * assignmentWitness (R3) and is not part of this read. */
export async function nativeLearningWork(a:WorkContext):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{
 if(!hasModuleAccess(a.modules,"learning"))return [];
 let page:Awaited<ReturnType<typeof import("@erpx/platform-workplace/lib/native-learning").nativeLearningWorkspacePage>>;
 try{
  page=await (await import("@erpx/platform-workplace/lib/native-learning")).nativeLearningWorkspacePage(a);
 }catch(error){if(error instanceof ApiError&&error.code==="PACKAGE_REQUIRED")return [];throw error;}
 const assignments=page.assignments as unknown as Assignment[];
 const workspace={courses:[],assignments,people:[],canWrite:page.canWrite,canReview:page.canReview,actorId:page.actorId,purchases:page.purchases};
 const items=await createLearningWork({workspace:async()=>workspace})(a),itemsById=new Map(assignments.map(row=>[row.id,row]));if(!page.purchases)return items;
 const p=page.purchases;
 return items.map(item=>{const assignment=itemsById.get(item.id),resultAction=assignment?.status==="in_progress",canAct=item.canAct&&hasPermission(a,"records.write")&&!!p["learn.assignments"]?.settleExisting&&(!resultAction||hasPermission(a,"records.review")||!!p["learn.results"]?.settleExisting&&(!assignment?.required_for||!!p["learn.certificates"]?.settleExisting));return {...item,canAct,queue:item.queue==="todo"&&!canAct?"waiting" as const:item.queue};});
}
/** Thin native-backed alias retained for record-purchases.filterLearningWork (R1). */
export const learningWork = nativeLearningWork;
