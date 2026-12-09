import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_BENEFITS_PACKAGE_OBLIGATIONS} from './native-people-payroll-read';
import { PP_LOCK_TABLE_BENEFIT_PAYROLL, ppLockRows } from './pp-lock-tail-r68-native';
import { PP_RD20_PAYROLL_RUNS_SQL, PP_RD20_PAYROLL_POSTINGS_SQL } from './pp-read-tail-r20-sources';
import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {assertBenefitPackageObligationSources,benefitPackageSettlementSources as benefits} from "@erpx/benefits-server/public/package-obligations";

type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockBenefitPeoplePackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await ppLockRows(PP_LOCK_TABLE_BENEFIT_PAYROLL, [], database, companyId);sources.set(database,companyId);}
export function assertBenefitPeoplePackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error("BENEFIT_PEOPLE_PACKAGE_OBLIGATION_SOURCE_REQUIRED");assertBenefitPackageObligationSources(owner,database,companyId);}
/** A later Payroll calculation retains its original owner. Only actual captured
 * Benefits input IDs join that owner; unrelated payroll never becomes an addon duty. */
export const benefitPayrollSettlementSources={
 captures:`SELECT item.id,item.run_id,item.engagement_id,item.status,item.input_snapshot_json,run.company_id,run.version run_version,run.status run_status,run.currency run_currency,benefit.value source,
 input.id input_id,input.election_id,input.company_id input_company_id,input.person_id,input.engagement_id input_engagement_id,input.currency input_currency,input.source_election_version,input.employee_deduction_minor,input.employer_cost_minor
 FROM hr_payroll_items item JOIN hr_payroll_runs run ON run.id=item.run_id
 CROSS JOIN LATERAL jsonb_array_elements(CASE WHEN jsonb_typeof(item.input_snapshot_json::jsonb->'benefitInputs')='array' THEN item.input_snapshot_json::jsonb->'benefitInputs' ELSE '[]'::jsonb END) benefit(value)
 JOIN (${benefits.inputs}) input ON input.id=benefit.value->>'id' AND input.company_id=run.company_id`,
 runs:PP_RD20_PAYROLL_RUNS_SQL,postings:PP_RD20_PAYROLL_POSTINGS_SQL,
} as const;
export async function benefitPeoplePackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertBenefitPeoplePackageObligationSources(owner,database,input.companyId);
 if(input.moduleId!=="people_payroll"||input.packageId!=="people-benefits"||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("BENEFIT_PEOPLE_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativePeoplePayrollReadAll<{kind:string;id:string;version:number;state:string;image:unknown;pending:boolean}>(PEOPLE_PAYROLL_RD_BENEFITS_PACKAGE_OBLIGATIONS,[input.companyId],database)).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"people_payroll",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.filter(fact=>fact.pending).length};
}
