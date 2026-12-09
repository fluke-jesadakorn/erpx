import 'server-only';
import {hasPermission} from '@erpx/identity-access-ui/lib/permissions';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {assignmentReadSql} from '@erpx/identity-access-server/public/record-source-authority';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import type {WorkItem} from '@erpx/work-projection-ui/lib/work-item';
import {commercePackageEnforcementMode,readPurchasedAccesses} from '@erpx/commercial-server/public/purchase-command-boundary';
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {crmPurchaseLeadRows,crmPurchaseActivityRows,crmPurchaseAccountRows,crmPurchaseContactRows,crmPurchaseGuestLinkRows,crmOpportunityExistsSql,crmOpportunityLeadSql,crmClockCteSql,crmAssignmentScopeExistsSql,requireCRMPurchasedRead,crmReferenceHistory,type CRMPurchaseTarget} from '@erpx/crm-server/adapters/purchases';
import {crmClockedSourceScopeSql} from './read-tail-r33-sql';
import {crmLeadRowSourceSql} from './read-tail-r40-sql';
import {crmSelectOneSql} from './read-tail-r42-sql';
import {nativeCrmReadAll,nativeCrmReadFirst,CRM_RD_NATIVE_IDENTITY_EXISTS,CRM_RD_WORKSPACE_RECORD_SOURCE,CRM_RD_ANALYTICS_WORK_FILTER,CRM_RD_ANALYTICS_WORK_FILTER_PMS_DENIED,CRM_RD_ANALYTICS_WORK_FILTER_READ_DENIED,CRM_RD_ANALYTICS_WORK_FILTER_READ_DENIED_PMS_DENIED,CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED,CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_PMS_DENIED,CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_READ_DENIED,CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_READ_DENIED_PMS_DENIED} from './native-crm-read';
import {crmScalarSubquerySql} from './read-tail-r43-sql';
import {crmUnionAllSql} from './read-tail-r44-sql';
const crmNativeIdSql=(table:string)=>`SELECT id FROM ${table}`;
const nativeIds=[crmNativeIdSql('crm_leads'),crmNativeIdSql('crm_lead_activities'),crmNativeIdSql('crm_opportunities'),crmNativeIdSql('crm_accounts'),crmNativeIdSql('crm_contacts'),crmNativeIdSql('crm_guest_links')].join(' UNION ALL ');
const validLeads=crmLeadRowSourceSql(`FROM (${crmPurchaseLeadRows}) lead WHERE NOT EXISTS(${crmOpportunityLeadSql}lead.id) OR EXISTS(${crmOpportunityExistsSql}opportunity.id=lead.id AND opportunity.company_id=lead.company_id)`);
/** Native record identity is classified independently of generic module labels.
 * Opportunity IDs are mapped to the original lead-ID command/read interface. */
const recordRows=`SELECT lead.id,'lead' kind,lead.id target_id,lead.company_id,lead.branch_id,lead.department_id,NULL::text created_by,NULL::text account_id,NULL::text contact_id FROM (${validLeads}) lead
 ${crmUnionAllSql(`activity.id,'activity',activity.id,activity.company_id,activity.branch_id,activity.department_id,NULL,NULL,NULL FROM (${crmPurchaseActivityRows}) activity JOIN (${validLeads}) lead ON lead.id=${crmScalarSubquerySql('lead_id','crm_lead_activities WHERE id=activity.id')} AND lead.company_id=activity.company_id`)}
 ${crmUnionAllSql(`opportunity.id,'lead',lead.id,lead.company_id,lead.branch_id,lead.department_id,NULL,NULL,NULL FROM crm_opportunities opportunity JOIN (${validLeads}) lead ON lead.id=opportunity.lead_id`)}
 ${crmUnionAllSql(`account.id,'account',account.id,account.company_id,NULL,NULL,account.created_by,account.id,NULL FROM (${crmPurchaseAccountRows}) account`)}
 ${crmUnionAllSql(`contact.id,'contact',contact.id,contact.company_id,NULL,NULL,contact.created_by,NULL,contact.id FROM (${crmPurchaseContactRows}) contact`)}
 ${crmUnionAllSql(`link.id,'guest-link',link.id,link.company_id,link.branch_id,NULL,link.created_by,NULL,native.contact_id FROM (${crmPurchaseGuestLinkRows}) link JOIN crm_guest_links native ON native.id=link.id`)}`;
function scope(actor:WorkContext,id:string,company:string){
 const history=purchasedCapabilityPredicate('crm_source.company_id','sales.crm','history','crm_clock.now_ms'),hotel=purchasedCapabilityPredicate('crm_source.company_id','pms.reservations','history','crm_clock.now_ms');
 return {where:crmClockedSourceScopeSql('crm_clock',crmClockCteSql,recordRows,'crm_source',id,company,`${hasPermission(actor,'commerce.read')?'TRUE':'FALSE'} AND ${history}
 AND CASE WHEN crm_source.kind IN ('lead','activity') THEN (?::text IS NULL OR crm_source.branch_id=?) AND (?::text IS NULL OR crm_source.department_id=?) ELSE (?::text IS NULL OR crm_source.created_by=? OR EXISTS(${crmSelectOneSql(`(${validLeads}) scoped_lead JOIN crm_leads native ON native.id=scoped_lead.id WHERE scoped_lead.company_id=crm_source.company_id AND (native.account_id=crm_source.account_id OR native.contact_id=crm_source.contact_id) AND scoped_lead.branch_id=? AND (?::text IS NULL OR scoped_lead.department_id=?)`)})) END
 AND ${crmAssignmentScopeExistsSql('crm_source.company_id,COALESCE(crm_source.branch_id,?::text) branch_id,COALESCE(crm_source.department_id,?::text) department_id','crm_authority','commerce.read')}
 AND (crm_source.kind<>'guest-link' OR (${hasPermission(actor,'pms.read')?'TRUE':'FALSE'} AND (?::text IS NULL OR crm_source.branch_id=?) AND ${hotel} AND ${assignmentReadSql('crm_source','pms.read')})))`),args:[actor.branchId,actor.branchId,actor.departmentId,actor.departmentId,actor.branchId,actor.userId,actor.branchId,actor.departmentId,actor.departmentId,actor.branchId,actor.departmentId,actor.assignmentId,actor.userId,actor.role,actor.branchId,actor.branchId,actor.assignmentId,actor.userId,actor.role]};
}
export async function crmSourceReadScope(database:SqlDatabase,actor:WorkContext,surface:'records'|'staff'|'inbox'){
 const mode=await commercePackageEnforcementMode();if(mode!=='enforced'){if(mode==='shadow')await readPurchasedAccesses(database,mode,actor.companyId,['sales.crm']);return {where:'TRUE',args:[] as unknown[]};}
 const id=surface==='records'?'workspace_records.id':surface==='staff'?'staff_notifications.record_id':'e.source_id',company=surface==='records'?'workspace_records.company_id':surface==='staff'?'staff_notifications.company_id':'e.company_id',type=surface==='staff'?'staff_notifications.record_type':'e.source_type',actual=`EXISTS(${crmSelectOneSql(`(${nativeIds}) native_crm WHERE native_crm.id=${id}`)})`,relevant=surface==='records'?actual:`(${type} IN ('crm_lead','crm_activity','crm_account','crm_contact','crm_opportunity','crm_guest_link') OR ${actual})`,source=scope(actor,id,company);
 return {where:`(NOT ${relevant} OR ${source.where})`,args:source.args};
}
export async function requireCRMWorkspaceRecordRead(database:SqlDatabase,actor:WorkContext,_moduleId:string,id:string){
 if(await commercePackageEnforcementMode()==='disabled')return;
 const row=await nativeCrmReadFirst<{kind:CRMPurchaseTarget['kind'];target_id:string}>(CRM_RD_WORKSPACE_RECORD_SOURCE,[id,actor.companyId],database);
 if(row){await requireCRMPurchasedRead(database,actor,{kind:row.kind,id:row.target_id});if(row.kind==='guest-link'&&!await crmReferenceHistory(database,actor,'pms.reservations'))throw new ApiError(404,'CRM_SOURCE_NOT_FOUND','The original Hotel identity source is unavailable.');}
 else if(await nativeCrmReadFirst(CRM_RD_NATIVE_IDENTITY_EXISTS,[id],database))throw new ApiError(404,'CRM_SOURCE_NOT_FOUND','The original CRM source is unavailable in this workspace.');
}
/** Calendar and Sales customer readers retain their original scopes and apply
 * current CRM source/authority/purchase before grouping or limiting rows. */
export async function crmLeadProjectionScope(database:SqlDatabase,actor:WorkContext,alias:'l'){
 const mode=await commercePackageEnforcementMode();if(mode!=='enforced'){if(mode==='shadow')await readPurchasedAccesses(database,mode,actor.companyId,['sales.crm']);return {where:'TRUE',args:[] as unknown[]};}
 const history=purchasedCapabilityPredicate('crm_projection.company_id','sales.crm','history','crm_projection_clock.now_ms');
 return {where:crmClockedSourceScopeSql('crm_projection_clock',crmClockCteSql,validLeads,'crm_projection',`${alias}.id`,`${alias}.company_id`,`${hasPermission(actor,'commerce.read')?'TRUE':'FALSE'} AND ${assignmentReadSql('crm_projection','commerce.read')} AND ${history})`),args:[actor.assignmentId,actor.userId,actor.role]};
}
export async function filterCRMPurchasedWork(database:SqlDatabase,actor:WorkContext,items:WorkItem[]){
 const selected=items.filter(item=>item.type==='crm_lead'||item.type==='crm_activity');if(!selected.length||await commercePackageEnforcementMode()!=='enforced')return items;
 const ids=[...new Set(selected.map(item=>item.id))],visible=scope(actor,'crm_work.id','crm_work.company_id'),purchase=(await readPurchasedAccesses(database,'enforced',actor.companyId,['sales.crm']))['sales.crm'];
 const kind=hasPermission(actor,'commerce.sales')?(hasPermission(actor,'commerce.read')?(hasPermission(actor,'pms.read')?CRM_RD_ANALYTICS_WORK_FILTER:CRM_RD_ANALYTICS_WORK_FILTER_PMS_DENIED):hasPermission(actor,'pms.read')?CRM_RD_ANALYTICS_WORK_FILTER_READ_DENIED:CRM_RD_ANALYTICS_WORK_FILTER_READ_DENIED_PMS_DENIED):hasPermission(actor,'commerce.read')?(hasPermission(actor,'pms.read')?CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED:CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_PMS_DENIED):hasPermission(actor,'pms.read')?CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_READ_DENIED:CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_READ_DENIED_PMS_DENIED;
 const rows=(await nativeCrmReadAll<{id:string;kind:string;can_act:boolean}>(kind,[actor.assignmentId,actor.userId,actor.role,actor.userId,actor.userId,actor.companyId,ids.join(','),...visible.args],database)).results,map=new Map(rows.map(row=>[`${row.kind}:${row.id}`,row]));
 return items.flatMap(item=>{if(item.type!=='crm_lead'&&item.type!=='crm_activity')return [item];const row=map.get(`${item.type==='crm_lead'?'lead':'activity'}:${item.id}`);if(!row)return [];if(purchase.settleExisting&&row.can_act)return [item];return [{...item,canAct:false,actionKind:'work' as const,queue:item.queue==='completed'?'completed' as const:'waiting' as const,nextAction:'Review retained CRM source',flow:item.flow?{...item.flow,canAct:false,canManage:false}:undefined,relationships:(item.relationships??[]).filter(value=>!['assigned','approval'].includes(value))}];});
}
