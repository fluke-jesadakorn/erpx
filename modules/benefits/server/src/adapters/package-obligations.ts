import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {benefitEligibilitySettlementLocks} from "@erpx/learning-server/public/benefit-source-facts";
import {benefitExistsHead} from "@erpx/benefits-server/adapters/benefits-read-sql";
import {nativeBenefitReadAll,RD_PACKAGE_OBLIGATION_FACTS} from "@erpx/benefits-server/adapters/native-benefit-read";
import {benefitSettlementEvents} from "./native-lane-settlement/client";

type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockBenefitPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){
 const {database,companyId}=packageSettlementSource(owner,lock);
 await database.batch([database.prepare("LOCK TABLE benefit_plans,benefit_plan_events,benefit_enrollment_windows,benefit_window_events,benefit_dependents,benefit_dependent_events,benefit_elections,benefit_election_events,benefit_payroll_inputs,command_receipts IN SHARE MODE"),...benefitEligibilitySettlementLocks(database)]);
 sources.set(database,companyId);
}
export function assertBenefitPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error("BENEFIT_PACKAGE_OBLIGATION_SOURCE_REQUIRED");}
function terminal(table:string,id:string,kind:string){
 return benefitExistsHead(table, `event JOIN command_receipts command ON command.record_id=${id}.id
 AND command.operation='benefits.${kind}.'||CASE WHEN event.action IN ('create','elect') THEN 'create' ELSE event.action END
 AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=${id}.company_id
 AND command.result_json::jsonb->>'id'=${id}.id AND command.result_json::jsonb->>'status'=event.status
 AND command.result_json::jsonb->>'version'=event.version::text
 WHERE event.${kind==='window'?'window':kind}_id=${id}.id AND event.status=${id}.status AND event.version<=${id}.version`);
}
/** Byte-identical owner-local settlement-source projection shared by the four
 * Benefits actual-source selects; generated SQL is unchanged. */
const settlementSource=(events:string,alias:string,kind:string,table:string)=>`SELECT ${alias}.*,${terminal(events,alias,kind)} terminal_proven FROM ${table} ${alias}`;
/** Closed actual owner lineage, including sources hidden by a user's Work,
 * purchase, state or rollout. Peer owners never substitute caller labels. */
export const benefitPackageSettlementSources={
 plans:settlementSource('benefit_plan_events','p','plan','benefit_plans'),
 windows:settlementSource('benefit_window_events','w','window','benefit_enrollment_windows'),
 dependents:settlementSource('benefit_dependent_events','d','dependent','benefit_dependents'),
 elections:settlementSource('benefit_election_events','e','election','benefit_elections'),
 inputs:"SELECT * FROM benefit_payroll_inputs",
} as const;

/** The settlement facts and event history are owned by the native owner route;
 * no TypeScript SQL remains for either statement in this adapter. */
export async function benefitPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertBenefitPackageObligationSources(owner,database,input.companyId);
 if(input.moduleId!=="benefits"||input.packageId!=="people-benefits"||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("BENEFIT_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativeBenefitReadAll<{kind:string;id:string;version:number;state:string;image:unknown;pending:boolean}>(RD_PACKAGE_OBLIGATION_FACTS,[input.companyId,input.now],database)).results;
 // Event history is immutable and now read solely by the native owner route.
  const events=await benefitSettlementEvents(input.companyId);
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"benefits",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts,events:events.results})).digest("hex"),outstanding:facts.filter(fact=>fact.pending).length};
}
