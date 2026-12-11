import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {lockProjectTaskSettlementSources} from "@erpx/operations-server/public/project-package-obligation-sources";
import {notExistsRow} from './read-tail-r37';
import {scopeBindProjection} from './read-tail-r39';
import {nativeProjectLock,nativeProjectReadAll,PROJECTS_LOCK_PACKAGE_OBLIGATIONS,PROJECTS_RD_PACKAGE_OBLIGATIONS} from './native-projects-read';
/** r19 retained lock-bearing remainder: the three read fragments below
 * (row-source prefix, receipt-event proof, fact-union arm) are settlement
 * sources, textually lock-free but semantically lock-gated. Every consumer
 * must first run lockProjectPackageObligationSources, which takes the native
 * PROJECTS_LOCK_PACKAGE_OBLIGATIONS table lock plus the Operations task
 * settlement locks and records the database/company pair; reads assert that
 * gate before running. Do not move these fragments into the lock-free
 * read-head contract or relax the lock without explicit instruction: the
 * shared settlement snapshot is the lock's semantics. */
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockProjectPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){
 const {database,companyId}=packageSettlementSource(owner,lock);
 await (await nativeProjectLock(PROJECTS_LOCK_PACKAGE_OBLIGATIONS,[],database)).run();
 await lockProjectTaskSettlementSources(database);sources.set(database,companyId);
}
export function assertProjectPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){
 owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error("PROJECT_PACKAGE_OBLIGATION_SOURCE_REQUIRED");
}
/** Byte-identical fixed row-source prefix shared by the settlement table reads;
 * one definition keeps every source relation identical. */
const tableRowsSql=`SELECT * FROM `;
/** G4 / retire.projects.read-tail-r42: the Projects row source is the same closed
 * head with the Projects relation appended. Delegating keeps one byte literal for
 * the shared prefix; the rendered source stays byte-identical. No locks, native
 * statements or cross-owner text are emitted here. */
export const projectRowsSql=`${tableRowsSql}staff_projects`;
/** Byte-identical assignment-scope subquery delegate; the closed bind projection
 * lives in read-tail-r39 so the purchase and metric authority reads keep the
 * exact same emitted SQL and only the scope alias varies per caller. */
export const projectAssignmentScopeSql=(alias:string)=>scopeBindProjection('company-branch-department',alias);
/** Byte-identical package-actual proof guard shared by the work-log and
 * cost-allocation arms of projectPackageObligations. Only the source kind,
 * source alias, measure column and the two whitespace gaps vary; every source
 * relation, equality and bind order stays exactly as in the former inline
 * copies. The two gap parameters preserve the original newline position. */
export const projectPackageActualProof=(kind:string,alias:string,measure:string,kindGap:string,idGap:string)=>
 notExistsRow('staff_project_package_actuals','actual',
 `actual.source_kind='${kind}'${kindGap}AND actual.source_id=${alias}.id${idGap}AND actual.source_version=${alias}.version AND actual.company_id=${alias}.company_id AND actual.project_id=${alias}.project_id AND actual.${measure}=${alias}.${measure}`);
/** Byte-identical receipt-event proof arm shared by the work-log and
 * cost-allocation arms of projectPackageObligations. Only the event table, row
 * alias, operation prefix and the two FK columns vary; newlines, indentation
 * and bind order stay exactly as in the former inline copies. */
export const projectReceiptEventProof=(table:string,alias:string,op:string,fkId:string,fkVer:string)=>
  `(SELECT 1 FROM ${table} event JOIN command_receipts command ON command.record_id=${alias}.id\n AND command.operation='${op}'||CASE WHEN ${alias}.state='approved' THEN 'approve' ELSE 'reject' END\n AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=${alias}.company_id\n AND command.result_json::jsonb->>'id'=${alias}.id AND command.result_json::jsonb->>'version'=${alias}.version::text\n AND command.result_json::jsonb->>'state'=${alias}.state WHERE event.${fkId}=${alias}.id AND event.${fkVer}=${alias}.version AND event.action=${alias}.state)`;
/** Byte-identical package-actual source witness shared by the work-log and
 * cost-allocation arms of the package-actual fact read. Only the source
 * relation, row alias and measure column vary; no binds and no whitespace gaps. */
export const packageActualSourceProof=(relation:string,alias:string,measure:string)=>
  notExistsRow(relation,alias,
    `${alias}.id=a.source_id AND ${alias}.project_id=a.project_id AND ${alias}.company_id=a.company_id AND ${alias}.version=a.source_version AND ${alias}.state='approved' AND ${alias}.${measure}=a.${measure}`);
type EventFactArmArgs={kind:string;alias:string;state:string;table:string;op:string;fkId:string;fkVer:string;
  actualKind:string;measure:string;kindGap:string;idGap:string;scopeGuard:string;relation:string;whereScope:string};
/** Byte-identical closed work-log/cost-allocation UNION arm. The first emitted
 * line carries no leading space (the call site supplies it); every other gap,
 * alias, literal and whitespace position stays exactly as in the former pairs. */
export const eventFactArm=(a:EventFactArmArgs)=>
  `UNION ALL SELECT '${a.kind}',${a.alias}.id,${a.alias}.version,${a.alias}.state,p.id IS NULL OR ${a.alias}.state='${a.state}' OR NOT EXISTS
 ${projectReceiptEventProof(a.table,a.alias,a.op,a.fkId,a.fkVer)}
 OR (${a.scopeGuard}${a.alias}.state='approved' AND ${projectPackageActualProof(a.actualKind,a.alias,a.measure,a.kindGap,a.idGap)})
 FROM ${a.relation} ${a.alias} CROSS JOIN scope LEFT JOIN projects p ON p.id=${a.alias}.project_id WHERE ${a.whereScope}${a.alias}.company_id=scope.company_id`;
export const projectPackageSettlementSources={
 projects:projectRowsSql,members:`${tableRowsSql}staff_project_members`,milestones:`${tableRowsSql}staff_project_milestones`,
 workLogs:`${tableRowsSql}staff_project_work_logs`,costs:`${tableRowsSql}staff_project_cost_allocations`,actuals:`${tableRowsSql}staff_project_package_actuals`,handoffs:`${tableRowsSql}staff_project_handoffs`,
} as const;
export async function projectPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertProjectPackageObligationSources(owner,database,input.companyId);
 if(input.moduleId!=="projects"||!["projects","projects-costs"].includes(input.packageId)||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("PROJECT_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativeProjectReadAll<{kind:string;id:string;version:number;state:string;pending:boolean}>(PROJECTS_RD_PACKAGE_OBLIGATIONS,[input.companyId,input.packageId==='projects'],database)).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"projects",observedAt:input.now,
 revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.filter(fact=>fact.pending).length};
}
