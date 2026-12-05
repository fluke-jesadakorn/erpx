import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {LEARNING_LOCK_PACKAGE_OBLIGATION_SOURCES,LEARNING_RD_PACKAGE_OBLIGATIONS,nativeLearningLock,nativeLearningReadAll} from "./native-learning-plan";
import {keyedRowRead,latestEventLateral,sourceLiteral} from "./learning-read-sql";

/** Exact source fragments retained for the People Payroll package-obligation
 * composer until its native read lands. They are never executed here. */
export const learningPackageSettlementSources={
 assignments:keyedRowRead(`a.*,c.company_id course_company_id,c.required_for,
 event.id event_id,event.version event_version,event.action event_action,event.status event_status,
 COALESCE(c.id IS NOT NULL AND c.company_id=a.company_id AND a.course_version<=c.version,false) source_valid,
 COALESCE(event.status=a.status AND event.version<=a.version AND command.command_id IS NOT NULL
 AND command.operation='learning.assignment.'||event.action AND command.record_id=a.id
 AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=a.company_id
 AND command.result_json::jsonb->>'id'=a.id AND command.result_json::jsonb->>'version'=event.version::text
 AND command.result_json::jsonb->>'status'=a.status,false) terminal_proven`, `
 FROM learning_assignments a LEFT JOIN learning_courses c ON c.id=a.course_id
 ${latestEventLateral('e.*','learning_assignment_events','assignment_id','a')}
 LEFT JOIN command_receipts command ON event.id='learning-assignment-event-'||command.command_id`),
 handoffs:sourceLiteral('learning_eligibility_handoffs'),
 certificates:sourceLiteral('learning_certificates'),
} as const;

type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockLearningPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){
 const {database,companyId}=packageSettlementSource(owner,lock);
 await nativeLearningLock(LEARNING_LOCK_PACKAGE_OBLIGATION_SOURCES,[],database).run();
 sources.set(database,companyId);
}
export function assertLearningPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){
 owner.assertActiveTransaction(database);
 if(sources.get(database)!==companyId)throw Error("LEARNING_PACKAGE_OBLIGATION_SOURCE_REQUIRED");
}
/** Raw lineage remains visible even when the source is broken, inactive or
 * absent from the current user's Work. These are owner facts, never a UI list. */
export async function learningPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertLearningPackageObligationSources(owner,database,input.companyId);
 if(input.moduleId!=="learning"||input.packageId!=="learn"||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)
  throw Error("LEARNING_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativeLearningReadAll<{kind:string;id:string;version:number;state:string;pending:boolean}>(LEARNING_RD_PACKAGE_OBLIGATIONS,[input.companyId],database)).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"learning",observedAt:input.now,
  revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),
  outstanding:facts.filter(fact=>fact.pending).length};
}
