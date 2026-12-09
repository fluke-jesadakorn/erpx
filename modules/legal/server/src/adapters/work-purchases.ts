import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {WorkItem} from "@erpx/work-projection-ui/lib/work-item";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {legalPackageEnforcementMode} from "@erpx/commercial-server/public/purchase-command-boundary";
import {featureSpecs} from "@erpx/legal-ui/lib/legal/features";
import {visibility} from "@erpx/legal-server/adapters/legal/access";
import {legalReadScope} from "@erpx/legal-server/adapters/purchases";
import {legalKindCapability} from "@erpx/legal-server/domain/purchases";
import type {LegalKind} from "@erpx/legal-server/domain/model";
import {legalMemberEditExistsSql} from "./legal-read-tail-r25-sources";
import {scheduledFeaturePredicate} from "@erpx/pms-server/public/feature-availability";
import {engineeringVerificationPredicate} from "@erpx/platform-administration-server/public/engineering-verification";
import {nativeLegalReadAll,LEGAL_RD_WORK_ROWS_N_ENF,LEGAL_RD_WORK_ROWS_N_MGR,LEGAL_RD_WORK_ROWS_R_ENF,LEGAL_RD_WORK_ROWS_R_MGR,LEGAL_RD_WORK_ROWS_N_ENF_PROD,LEGAL_RD_WORK_ROWS_N_MGR_PROD,LEGAL_RD_WORK_ROWS_R_ENF_PROD,LEGAL_RD_WORK_ROWS_R_MGR_PROD,LEGAL_RD_WORK_ROWS_N_ENF_BUILT,LEGAL_RD_WORK_ROWS_N_MGR_BUILT,LEGAL_RD_WORK_ROWS_R_ENF_BUILT,LEGAL_RD_WORK_ROWS_R_MGR_BUILT} from './native-legal-read';
import contract from './work-purchases-sources.json' with {type:'json'};
const WORK_TRUE_KINDS={n:{enf:LEGAL_RD_WORK_ROWS_N_ENF,mgr:LEGAL_RD_WORK_ROWS_N_MGR},r:{enf:LEGAL_RD_WORK_ROWS_R_ENF,mgr:LEGAL_RD_WORK_ROWS_R_MGR}} as const;
const WORK_PROD_KINDS={n:{enf:LEGAL_RD_WORK_ROWS_N_ENF_PROD,mgr:LEGAL_RD_WORK_ROWS_N_MGR_PROD},r:{enf:LEGAL_RD_WORK_ROWS_R_ENF_PROD,mgr:LEGAL_RD_WORK_ROWS_R_MGR_PROD}} as const;
const WORK_BUILT_KINDS={n:{enf:LEGAL_RD_WORK_ROWS_N_ENF_BUILT,mgr:LEGAL_RD_WORK_ROWS_N_MGR_BUILT},r:{enf:LEGAL_RD_WORK_ROWS_R_ENF_BUILT,mgr:LEGAL_RD_WORK_ROWS_R_MGR_BUILT}} as const;
const fill = (template: string, values: Record<string, string>) => {
  let rendered = template;
  for (const [name, value] of Object.entries(values)) {
    const token = `{${name}}`;
    if (!rendered.includes(token)) throw new Error('LEGAL_WORK_PURCHASES_CONTRACT_INVALID');
    rendered = rendered.split(token).join(value);
  }
  return rendered;
};
/** Re-resolve native identifiers after shared Flow enrichment. An enrichment
 * cannot restore missing-source work or elevate a history-only decision. */
export async function filterLegalPurchasedWork(database:SqlDatabase,actor:WorkContext,items:WorkItem[]){
 if(await legalPackageEnforcementMode()!=="enforced"||!items.some(item=>item.type==="legal"))return items;
 if(!hasPermission(actor,"legal.read"))return items.filter(item=>item.type!=="legal");
 const purchase=await legalReadScope(database,actor),scope=visibility(actor),ids=items.filter(item=>item.type==="legal").map(item=>item.id);
 const sources=[contract.recordSource,contract.approvalSource,Object.values(featureSpecs).map(spec=>fill(contract.featureSource,{table:spec.table})).join(' UNION ALL ')].join(' UNION ALL ');
 const scheduledWork=scheduledFeaturePredicate('i.company_id','legal'),workManager=!actor.branchId&&!actor.departmentId&&hasPermission(actor,'legal.manage'),workVis=actor.role==='legal_requester'?'r':'n';
 const prodWork=process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduledWork.startsWith('EXISTS(')&&scheduledWork.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'")&&scheduledWork.includes('AND FALSE ELSE');
 const workKind=scheduledWork==='TRUE'&&purchase.where.endsWith(workManager?"OR i.kind IN ('rule','template'))":'AND TRUE')?WORK_TRUE_KINDS[workVis][workManager?'mgr':'enf']:prodWork&&purchase.where.endsWith(workManager?`(${scheduledWork} OR i.kind IN ('rule','template'))`:`AND ${scheduledWork}`)?WORK_PROD_KINDS[workVis][workManager?'mgr':'enf']:null;
 const builtWork=process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduledWork.startsWith('EXISTS(')&&scheduledWork.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'")&&scheduledWork.includes('company_release_acceptances')&&/release\.software_version='release-[0-9a-f]{64}'/.test(scheduledWork);
 const builtKind=!workKind&&builtWork&&purchase.where.endsWith(workManager?`(${scheduledWork} OR i.kind IN ('rule','template'))`:`AND ${scheduledWork}`)?WORK_BUILT_KINDS[workVis][workManager?'mgr':'enf']:null;
 const rows=(workKind?await nativeLegalReadAll<{work_id:string;source:string;kind:LegalKind;can_edit:boolean}>(workKind,[actor.userId,ids.join(','),...scope.values],database):builtKind?await nativeLegalReadAll<{work_id:string;source:string;kind:LegalKind;can_edit:boolean}>(builtKind,[actor.userId,ids.join(','),...scope.values,scheduledWork],database):await database.prepare(fill(contract.rows,{memberEdit:legalMemberEditExistsSql("editor"),sources,inList:ids.map(()=>'?').join(','),scope:scope.sql,purchase:purchase.where})).bind(actor.userId,...ids,...scope.values).all<{work_id:string;source:string;kind:LegalKind;can_edit:boolean}>()).results,map=new Map(rows.map(row=>[row.work_id,row]));
 return items.flatMap(item=>{if(item.type!=="legal")return [item];const source=map.get(item.id);if(!source)return [];const flags=purchase.purchases?.[legalKindCapability(source.kind)],canAct=Boolean(flags&&(source.source==='record'?flags.newWork:flags.settleExisting)&&(source.source!=='approval'||purchase.purchases?.['legal.documents']?.settleExisting)&&(source.source!=='task'||purchase.purchases?.['legal.obligations']?.settleExisting)&&(source.source==='approval'?hasPermission(actor,'legal.approve'):source.can_edit&&hasPermission(actor,'legal.edit')));return canAct?[item]:[{...item,canAct:false,actionKind:"work" as const,queue:item.queue==="completed"?"completed" as const:"waiting" as const,nextAction:"Review retained Legal source",flow:item.flow?{...item.flow,canAct:false,canManage:false}:undefined,relationships:(item.relationships??[]).filter(value=>!["assigned","approval"].includes(value))}];});
}
