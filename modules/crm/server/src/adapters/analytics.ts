import {crmSharedHotelAnalyticsSources} from '@erpx/crm-server/adapters/analytics-hotel-sources';
import {crmAnalyticsSalesOrders} from '@erpx/commerce-server/public/crm-analytics-sources';
import {crmHotelAnalyticsReservations,crmHotelAnalyticsStays} from '@erpx/pms-server/public/crm-analytics-sources';
import {marketingAnalyticsSource} from '@erpx/marketing-server/public/analytics-sources';
import 'server-only';
import type {CRMAnalyticsAccess} from '@erpx/crm-ui/lib/analytics-access';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {assignmentReadSql} from '@erpx/identity-access-server/public/record-source-authority';
import {hasPermission} from '@erpx/identity-access-ui/lib/permissions';
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {holdingResources} from '../../../../../platform/runtime/server/src/public/runtime';
import {requirePermission} from '@erpx/identity-access-server/public/iam-permissions';
import {hasModuleAccess} from '@erpx/platform-catalogue/module-access';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {BusinessRuleError} from '@erpx/platform-shared-server/index';
import {createCRMAnalyticsApplication,type CRMAnalyticsRepository,type CRMAnalyticsRow as Row} from '@erpx/crm-server/application/analytics';
import {n,s,analyticsRange,analyticsSchema} from '@erpx/crm-server/domain/analytics';
import {crmLeadProjectionScope} from '@erpx/crm-server/adapters/record-purchases';
import {crmAnalyticsAccess,requireCRMReportAccess} from '@erpx/crm-server/adapters/analytics-purchases';
import {crmClockCteSql} from '@erpx/crm-server/adapters/purchases';
import {crmClockedReadSql} from './read-tail-r39-sql';
import {crmSelectOneSql} from './read-tail-r42-sql';
import {nativeCrmReadAll,CRM_RD_ANALYTICS_PROPERTY_OPTIONS,CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED,CRM_RD_ANALYTICS_BRANCH_OPTIONS,CRM_RD_ANALYTICS_OWNER_OPTIONS,CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED,CRM_RD_ANALYTICS_EVENTS,CRM_RD_ANALYTICS_EVENTS_SCOPED,CRM_RD_ANALYTICS_OVERDUE,CRM_RD_ANALYTICS_OVERDUE_SCOPED,CRM_RD_ANALYTICS_QUALIFICATION_EVENTS,CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED,CRM_RD_ANALYTICS_CAMPAIGN_OPTIONS,CRM_RD_ANALYTICS_CAMPAIGN_OPTIONS_ENFORCED,CRM_RD_ANALYTICS_REVENUE,CRM_RD_ANALYTICS_REVENUE_SHADOW_HOTEL_DENIED,CRM_RD_ANALYTICS_REVENUE_SHADOW,CRM_RD_ANALYTICS_REVENUE_SCOPED_SALES_DENIED_HOTEL_DENIED,CRM_RD_ANALYTICS_REVENUE_SCOPED_HOTEL_DENIED,CRM_RD_ANALYTICS_REVENUE_SCOPED_SALES_DENIED,CRM_RD_ANALYTICS_REVENUE_SCOPED,CRM_RD_ANALYTICS_CANDIDATES,CRM_RD_ANALYTICS_CANDIDATES_ENFORCED,CRM_RD_ANALYTICS_TOUCHES,CRM_RD_ANALYTICS_TOUCHES_ENFORCED,CRM_RD_ANALYTICS_TOUCHES_ENFORCED_PMS_DENIED,CRM_RD_ANALYTICS_COSTS,CRM_RD_ANALYTICS_COSTS_SHADOW,CRM_RD_ANALYTICS_COSTS_ENFORCED} from './native-crm-read';
export type {AnalyticsFilters} from '@erpx/crm-server/domain/analytics';
const clock=`report_clock${crmClockCteSql}`;
function hotelHistory(actor:WorkContext,access:CRMAnalyticsAccess|undefined,privateHistory:boolean){
 if(!access)return {where:'TRUE',args:[] as unknown[]};if(!access.hotel||!privateHistory&&!access.hotelRevenue)return {where:'FALSE',args:[] as unknown[]};
 const purchase=(capability:string)=>purchasedCapabilityPredicate('l.company_id',capability,'history','report_clock.now_ms');
 return {where:`${assignmentReadSql('l','pms.read')} AND ${purchase('pms.reservations')}${privateHistory?` AND EXISTS(${crmSelectOneSql(`(${crmSharedHotelAnalyticsSources}) shared WHERE shared.lead_id=l.id AND shared.company_id=l.company_id AND shared.reservation_id=r.id AND shared.property_id=r.property_id AND shared.guest_id=r.guest_id`)})`:` AND ${purchase('pms.guest-accounts')} AND ${purchase('finance.hotel-posting')}`}`,args:[actor.assignmentId,actor.userId,actor.role]};
}
function salesHistory(actor:WorkContext,access:CRMAnalyticsAccess|undefined,revenue=false){
 if(!access)return {where:'TRUE',args:[] as unknown[]};if(!access.crm||revenue&&!access.salesRevenue)return {where:'FALSE',args:[] as unknown[]};
 return {where:`${assignmentReadSql('l','commerce.read')} AND ${purchasedCapabilityPredicate('l.company_id','sales.orders','history','report_clock.now_ms')}${revenue?` AND ${purchasedCapabilityPredicate('l.company_id','finance.sales-posting','history','report_clock.now_ms')}`:''}`,args:[actor.assignmentId,actor.userId,actor.role]};
}
function application(a:WorkContext,access?:CRMAnalyticsAccess){
 let resource:Promise<Awaited<ReturnType<typeof holdingResources>>['write']>|null=null;const database=()=>resource??=holdingResources(a.holdingId).then(x=>x.write);
 const repository:CRMAnalyticsRepository={
  async options(){const write=await database(),crm=await crmLeadProjectionScope(write,a,'l'),marketing=await marketingAnalyticsSource(write,a,'campaign');
   const [branches,properties,campaigns,owners]=await Promise.all([
    nativeCrmReadAll<Row>(CRM_RD_ANALYTICS_BRANCH_OPTIONS,[a.companyId,a.branchId,a.branchId],write),
    access&&!access.hotel?Promise.resolve({results:[] as Row[]}):nativeCrmReadAll<Row>(access?CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED:CRM_RD_ANALYTICS_PROPERTY_OPTIONS,[a.companyId,a.branchId,a.branchId,...(access?[a.departmentId,a.assignmentId,a.userId,a.role]:[])],write),
    access&&!access.marketing?Promise.resolve({results:[] as Row[]}):nativeCrmReadAll<Row>(marketing.args.length===0?CRM_RD_ANALYTICS_CAMPAIGN_OPTIONS:CRM_RD_ANALYTICS_CAMPAIGN_OPTIONS_ENFORCED,[...marketing.args,a.companyId],write),
    access&&!access.crm?Promise.resolve({results:[] as Row[]}):nativeCrmReadAll<Row>(crm.args.length===0?CRM_RD_ANALYTICS_OWNER_OPTIONS:CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED,[a.companyId,a.branchId,a.branchId,...crm.args],write)
   ]);return {branches:branches.results,properties:properties.results,campaigns:campaigns.results,owners:owners.results};
  },
  async baseRows(f){if(access&&!access.crm)return [];const write=await database(),crm=await crmLeadProjectionScope(write,a,'l'),hotel=hotelHistory(a,access,true),sales=salesHistory(a,access),touch=await marketingAnalyticsSource(write,a,'touch');
   return (await write.prepare(crmClockedReadSql(clock,`l.id,l.account_id,l.contact_id,l.created_at,l.owner_id,l.status,l.due_date,v.id opportunity_id,v.stage,v.expected_minor,v.currency,v.sales_id,v.reservation_id,v.win_source,v.won_at,orders.subtotal_minor sales_booked_minor,orders.state sales_state,r.state reservation_state,r.property_id,
    CASE WHEN v.win_source='pms' THEN r.id IS NOT NULL WHEN v.win_source='sales' THEN orders.id IS NOT NULL ELSE TRUE END source_visible,
    (SELECT MIN(stay.checked_in_at) FROM (${crmHotelAnalyticsStays}) stay WHERE stay.reservation_id=r.id AND stay.property_id=r.property_id AND stay.company_id=l.company_id AND stay.state IN ('in_house','checked_out')) checked_in_at
    FROM crm_leads l CROSS JOIN report_clock LEFT JOIN crm_opportunities v ON v.lead_id=l.id
    LEFT JOIN (${crmAnalyticsSalesOrders}) orders ON orders.id=v.sales_id AND orders.company_id=l.company_id AND ${sales.where}
    LEFT JOIN (${crmHotelAnalyticsReservations}) r ON r.id=v.reservation_id AND r.company_id=l.company_id AND r.branch_id=l.branch_id AND ${hotel.where}
    WHERE l.company_id=? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.department_id=?) AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.owner_id=?) AND (?::text IS NULL OR r.property_id=?)
    AND (?::text IS NULL OR EXISTS(${crmSelectOneSql(`(${touch.sql}) touch WHERE touch.lead_id=l.id AND touch.company_id=l.company_id AND touch.campaign_id=?`)})) AND ${crm.where} ORDER BY l.created_at,l.id`)).bind(...sales.args,...hotel.args,a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId,f.branchId??null,f.branchId??null,f.ownerId??null,f.ownerId??null,f.propertyId??null,f.propertyId??null,f.campaignId??null,...touch.args,f.campaignId??null,...crm.args).all<Row>()).results;
  },
  async revenue(f){if(access&&!access.crm)return new Map();const write=await database(),crm=await crmLeadProjectionScope(write,a,'l'),sales=salesHistory(a,access,true),hotel=hotelHistory(a,access,false);
   const rows=(await nativeCrmReadAll<Row>(!access?CRM_RD_ANALYTICS_REVENUE:crm.args.length===0?(hotel.args.length?CRM_RD_ANALYTICS_REVENUE_SHADOW:CRM_RD_ANALYTICS_REVENUE_SHADOW_HOTEL_DENIED):sales.args.length?(hotel.args.length?CRM_RD_ANALYTICS_REVENUE_SCOPED:CRM_RD_ANALYTICS_REVENUE_SCOPED_HOTEL_DENIED):hotel.args.length?CRM_RD_ANALYTICS_REVENUE_SCOPED_SALES_DENIED:CRM_RD_ANALYTICS_REVENUE_SCOPED_SALES_DENIED_HOTEL_DENIED,[a.companyId,f.from,f.to,...sales.args,...crm.args,a.companyId,f.from,f.to,...hotel.args,...crm.args],write)).results;return new Map(rows.map(row=>[s(row.lead_id),n(row.amount)]));
  },
  async events(_f,end){if(access&&!access.crm)return [];const write=await database(),crm=await crmLeadProjectionScope(write,a,'l');return (await nativeCrmReadAll<Row>(crm.args.length===0?CRM_RD_ANALYTICS_EVENTS:CRM_RD_ANALYTICS_EVENTS_SCOPED,[a.companyId,end,a.branchId,a.branchId,a.departmentId,a.departmentId,...crm.args],write)).results;},
  async overdue(f,today){if(access&&!access.crm)return [];const write=await database(),crm=await crmLeadProjectionScope(write,a,'l');return (await nativeCrmReadAll<Row>(crm.args.length===0?CRM_RD_ANALYTICS_OVERDUE:CRM_RD_ANALYTICS_OVERDUE_SCOPED,[a.companyId,today,a.branchId,a.branchId,f.ownerId??null,f.ownerId??null,...crm.args],write)).results;},
  async candidates(f,start,end){if(access&&!access.marketing)return [];const write=await database(),marketing=await marketingAnalyticsSource(write,a,'candidate');return (await nativeCrmReadAll<Row>(marketing.args.length===0?CRM_RD_ANALYTICS_CANDIDATES:CRM_RD_ANALYTICS_CANDIDATES_ENFORCED,[...marketing.args,a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId,f.branchId??null,f.branchId??null,start,end],write)).results;},
  async touches(){if(access&&(!access.marketing||!access.crm))return [];const write=await database(),crm=await crmLeadProjectionScope(write,a,'l'),marketing=await marketingAnalyticsSource(write,a,'touch');return (await nativeCrmReadAll<Row>(marketing.args.length===0?CRM_RD_ANALYTICS_TOUCHES:hasPermission(a,'pms.read')?CRM_RD_ANALYTICS_TOUCHES_ENFORCED:CRM_RD_ANALYTICS_TOUCHES_ENFORCED_PMS_DENIED,[...marketing.args,a.companyId,...crm.args],write)).results;},
  async qualificationEvents(_f,end){if(access&&!access.crm)return [];const write=await database(),crm=await crmLeadProjectionScope(write,a,'l');return (await nativeCrmReadAll<Row>(crm.args.length===0?CRM_RD_ANALYTICS_QUALIFICATION_EVENTS:CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED,[a.companyId,end,...crm.args],write)).results;},
  async costs(f){if(access&&!access.costs)return [];const write=await database(),marketing=await marketingAnalyticsSource(write,a,'cost');return (await nativeCrmReadAll<Row>(!access?CRM_RD_ANALYTICS_COSTS:marketing.args.length===0?CRM_RD_ANALYTICS_COSTS_SHADOW:CRM_RD_ANALYTICS_COSTS_ENFORCED,[...marketing.args,a.companyId,f.from,f.to,...(access?[a.branchId,a.departmentId,a.assignmentId,a.userId,a.role]:[])],write)).results;}
 };
 return createCRMAnalyticsApplication({actor:a,access,clock:{now:()=>Date.now()},repository,authorize(kind){requirePermission(a,kind==='crm'?'commerce.read':'records.read');if(kind==='marketing'&&!hasModuleAccess(a.modules,'marketing'))throw new ApiError(403,'MODULE_FORBIDDEN','Marketing access required.');}});
}
async function translated<Result>(action:()=>Promise<Result>){try{return await action();}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}}
export function defaultAnalyticsRange(){return analyticsRange(Date.now());}
export function analyticsOptions(a:WorkContext){return translated(async()=>{const access=await crmAnalyticsAccess((await holdingResources(a.holdingId)).write,a);requireCRMReportAccess(access,'options');const view=await application(a,access).analyticsOptions();return {...view,...(access?{access}: {})};});}
export function crmAnalytics(a:WorkContext,raw:unknown){return translated(async()=>{const access=await crmAnalyticsAccess((await holdingResources(a.holdingId)).write,a);requireCRMReportAccess(access,'crm');const filters=analyticsSchema.parse(raw);requireCRMReportAccess(access,'crm',filters);const report=await application(a,access).crmAnalytics(filters);return {...report,...(access?{access}: {})};});}
export function marketingAnalytics(a:WorkContext,raw:unknown){return translated(async()=>{const access=await crmAnalyticsAccess((await holdingResources(a.holdingId)).write,a);requireCRMReportAccess(access,'marketing');const filters=analyticsSchema.parse(raw);requireCRMReportAccess(access,'marketing',filters);const report=await application(a,access).marketingAnalytics(filters);return {...report,...(access?{access}: {})};});}
