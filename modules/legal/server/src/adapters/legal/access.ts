import {requireLegalItemPurchasedRead} from '@erpx/legal-server/adapters/purchases';
import {createLegalAccessApplication} from "@erpx/legal-server/application/access";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import type { LegalItem, LegalKind } from "@erpx/legal-server/public/rules/model";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import { productionFeatureGuard } from "@erpx/pms-server/public/feature-availability";
import { legalEvent } from '@erpx/collaboration-server/public/native/native-legal-event';
import {legalItemSelectSql} from '../legal-read-tail-r16-sources';
import {legalMemberEditExistsSql} from '../legal-read-tail-r25-sources';
import {legalReleasedItemGuardSql} from '../legal-read-tail-r38-sources';
import {nativeLegalLock,LEGAL_LOCK_COMPANY_ADVISORY,LEGAL_LOCK_FILES_ADVISORY} from '../native-legal-lock';
import {nativeLegalGuard,nativeLegalReadFirst,LEGAL_GUARD_DESTRUCTION_ACTIVE,LEGAL_GUARD_ITEMS_PREPARATION,LEGAL_GUARD_SETTINGS_ENABLED_TRUE,LEGAL_GUARD_VISIBLE_ITEM_CURRENT,LEGAL_GUARD_VISIBLE_ITEM_CURRENT_EDIT,LEGAL_GUARD_VISIBLE_ITEM_REQUEST_CURRENT,LEGAL_GUARD_VISIBLE_ITEM_REQUEST_CURRENT_EDIT,LEGAL_RD_ELIGIBLE_PROBE,LEGAL_RD_FACT_COMPLIANCE,LEGAL_RD_FACT_CONTRACT,LEGAL_RD_FACT_CORPORATE,LEGAL_RD_FACT_COUNSEL,LEGAL_RD_FACT_IP,LEGAL_RD_FACT_LICENSE,LEGAL_RD_FACT_MATTER,LEGAL_RD_FACT_OBLIGATION,LEGAL_RD_FACT_PRIVACY,LEGAL_RD_FACT_REQUEST,LEGAL_RD_FACT_RULE,LEGAL_RD_FACT_TEMPLATE,LEGAL_RD_MEMBER_EDIT_POINT,LEGAL_RD_SETTINGS_ENABLED,LEGAL_RD_VISIBLE_ITEM,LEGAL_RD_VISIBLE_ITEM_REQUEST} from '../native-legal-read';
import contract from '../legal-access-sources.json' with {type:'json'};
const fill = (template: string, values: Record<string, string>) => {
  let rendered = template;
  for (const [name, value] of Object.entries(values)) {
    const token = `{${name}}`;
    if (!rendered.includes(token)) throw new Error('LEGAL_ACCESS_CONTRACT_INVALID');
    rendered = rendered.split(token).join(value);
  }
  return rendered;
};
export const tables: Record<LegalKind, string> = {
  request: "legal_requests",
  matter: "legal_matters",
  contract: "legal_contracts",
  obligation: "legal_obligations",
  compliance: "legal_compliance",
  license: "legal_licenses",
  corporate: "legal_corporate",
  ip: "legal_ip_assets",
  privacy: "legal_privacy",
  counsel: "legal_counsel",
  template: "legal_templates",
  rule: "legal_rules",
};
/** Fact-table data read; one registered owner statement per Legal kind. */
const factReads: Record<LegalKind, string> = {
  request: LEGAL_RD_FACT_REQUEST,
  matter: LEGAL_RD_FACT_MATTER,
  contract: LEGAL_RD_FACT_CONTRACT,
  obligation: LEGAL_RD_FACT_OBLIGATION,
  compliance: LEGAL_RD_FACT_COMPLIANCE,
  license: LEGAL_RD_FACT_LICENSE,
  corporate: LEGAL_RD_FACT_CORPORATE,
  ip: LEGAL_RD_FACT_IP,
  privacy: LEGAL_RD_FACT_PRIVACY,
  counsel: LEGAL_RD_FACT_COUNSEL,
  template: LEGAL_RD_FACT_TEMPLATE,
  rule: LEGAL_RD_FACT_RULE,
};
export function fail(
  message: string,
  code = "LEGAL_INVALID",
  status = 422,
): never {
  throw new ApiError(status, code, message);
}
export function visibility(a: WorkContext, alias = "i") {
  return {
    sql: `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?) AND (${alias}.classification='internal' OR ${fill(contract.visibilityMemberGuard,{alias})})${a.role==='legal_requester'?` AND ${alias}.kind='request' AND ${alias}.created_by=?`:''}`,
    values: [
      a.companyId,
      a.branchId,
      a.branchId,
      a.departmentId,
      a.departmentId,
      a.userId,
      ...(a.role==='legal_requester'?[a.userId]:[]),
    ],
  };
}
export async function enabled(db: SqlDatabase, a: WorkContext) {
  return !!(await nativeLegalReadFirst(LEGAL_RD_SETTINGS_ENABLED, [a.companyId], db));
}
function application(db:SqlDatabase,a:WorkContext){
 const scope=visibility(a);
 return createLegalAccessApplication({actor:a,require:permission=>requirePermission(a,permission),error:(status,code,message)=>new ApiError(status,code,message),repository:{
  visible:id=>nativeLegalReadFirst<Omit<LegalItem,"data">>(a.role==='legal_requester'?LEGAL_RD_VISIBLE_ITEM_REQUEST:LEGAL_RD_VISIBLE_ITEM,[id,...scope.values],db),
  enabled:()=>enabled(db,a),
  editor:async id=>Boolean(await nativeLegalReadFirst(LEGAL_RD_MEMBER_EDIT_POINT,[id,a.userId],db)),
  data:(id,kind)=>nativeLegalReadFirst<{data:LegalItem["data"]}>(factReads[kind],[id],db),
  eligible:async(id,scope,permission)=>Boolean(await nativeLegalReadFirst(LEGAL_RD_ELIGIBLE_PROBE,[a.companyId,id,scope.branch_id,scope.department_id,permission],db)),
 }});
}
export async function access(db:SqlDatabase,a:WorkContext,id:string,permission="legal.read"){const item=await application(db,a).access(id,permission);await requireLegalItemPurchasedRead(db,a,item);return item;}
export function lock(db: SqlDatabase, company: string) {
  return nativeLegalLock(db, LEGAL_LOCK_COMPANY_ADVISORY, [`legal:${company}`]);
}
export function guards(
  db: SqlDatabase,
  a: WorkContext,
  id: string,
  version: number,
  key: string,
  edit = false,
  allowFrozen = false,
  preparation = false,
): SqlStatement[] {
  const v = visibility(a);
  return [
    nativeLegalLock(db, LEGAL_LOCK_FILES_ADVISORY),
    lock(db, a.companyId),
    ...(preparation&&!a.branchId&&!a.departmentId&&hasPermission(a,"legal.manage")?[nativeLegalGuard(LEGAL_GUARD_ITEMS_PREPARATION,key,"legal-preparation-only",[id],db)]:productionFeatureGuard(db,key,a.companyId,"legal")),
    ...(!allowFrozen
      ? [
          nativeLegalGuard(
            LEGAL_GUARD_DESTRUCTION_ACTIVE,
            key,
            "legal-content-available",
            [id],
            db,
          ),
        ]
      : []),
    nativeLegalGuard(
      LEGAL_GUARD_SETTINGS_ENABLED_TRUE,
      key,
      "legal-enabled",
      [a.companyId],
      db,
    ),
    nativeLegalGuard(
      a.role==='legal_requester'
        ? (edit ? LEGAL_GUARD_VISIBLE_ITEM_REQUEST_CURRENT_EDIT : LEGAL_GUARD_VISIBLE_ITEM_REQUEST_CURRENT)
        : (edit ? LEGAL_GUARD_VISIBLE_ITEM_CURRENT_EDIT : LEGAL_GUARD_VISIBLE_ITEM_CURRENT),
      key,
      "legal-access",
      [id, version, ...v.values, ...(edit ? [a.userId] : [])],
      db,
    ),
  ];
}
export function eligible(db:SqlDatabase,a:WorkContext,id:string,scope:{branch_id:string|null;department_id:string|null}={branch_id:a.branchId,department_id:a.departmentId},permission:string|null=null){return application(db,a).eligible(id,scope,permission);}
export function personGuard(db:SqlDatabase,a:WorkContext,key:string,userId:string,scope:{branch_id:string|null;department_id:string|null}={branch_id:a.branchId,department_id:a.departmentId},permission:string|null=null){
  return assertion(db,key,`legal-person-${userId}-${permission??'member'}`,"legal_person_eligible(?,?,?,?,?)",[a.companyId,userId,scope.branch_id,scope.department_id,permission]);
}
export function event(
  db: SqlDatabase,
  a: WorkContext,
  id: string,
  action: string,
  note: string,
  version: number,
) {
  return legalEvent(db, a.companyId, a.userId).record(id, action, note, version, crypto.randomUUID(), Date.now());
}
