import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import type {Source} from '@erpx/people-payroll-server/public/people-handoff-contract';import {assertion} from "@erpx/workflow-server/public/command-assertions";import {ApiError} from "@erpx/platform-runtime-server/public/http";import {nativeTalentReadAll,nativeTalentReadFirst} from "./native-talent-read";
// Hire consumption writes are owned by the native People Payroll handoff port.
function nativeWriteUnavailable():never{throw new ApiError(503,'NATIVE_TALENT_HANDOFF_UNAVAILABLE','The native Talent handoff command is unavailable.');}
/** Owner-local assertion EXISTS family (round 29). The row source, WHERE
 * predicate and optional `NOT ` are parameterized; emitted SQL stays
 * byte-identical to the former inline guards. Distinct from r24's positive-only
 * `existsRow` and r27's version-checked `existsVersionRow`: this is the
 * NOT-capable assertion shape shared by the hire-source and hire-consumption
 * witnesses. Text only: nothing is cached or executed here. */
const existsAssertion=(negated:boolean,source:string,where:string)=>`${negated?'NOT ':''}EXISTS(SELECT 1 FROM ${source} WHERE ${where})`;
export function peopleHireHandoffFacts(database:SqlDatabase){return {readHireSourceRow(id:string,companyId:string){return nativeTalentReadFirst<Source>('talent_rd_hire_source_row',[id,companyId],database);},
async readHireHandoffQueueEffect(companyId:string){const results=await nativeTalentReadAll<Record<string,unknown>>('talent_rd_hire_handoff_queue',[companyId],database);return {results};},
readConsumeHireHandoffReceipt(id:string,companyId:string){return nativeTalentReadFirst<Record<string,unknown>>('talent_rd_consume_hire_handoff_receipt',[id,companyId],database);},
stageConsumeHireHandoffEffect2(candidate_id:string){return database.prepare("SELECT id FROM talent_candidates WHERE id=? FOR SHARE").bind(candidate_id);},
guard9(key:string,value:"hire-source",id:string,companyId:string,expectedOfferVersion:number,expectedCandidateVersion:number,today:string){return assertion(database,key,value,existsAssertion(false,"talent_hire_handoffs h JOIN talent_offers o ON o.id=h.offer_id JOIN talent_candidates c ON c.id=h.candidate_id","h.id=? AND h.company_id=? AND o.status='accepted' AND o.version=? AND h.source_offer_version=o.version AND c.version=? AND c.status='active' AND c.retention_until>=?"),[id,companyId,expectedOfferVersion,expectedCandidateVersion,today]);},
guard10(key:string,value:"hire-not-consumed",id:string){return assertion(database,key,value,existsAssertion(true,"talent_hire_consumption_receipts","handoff_id=?"),[id]);},
stageConsumeHireHandoffEffect6(..._args:unknown[]):never{return nativeWriteUnavailable();}};}
