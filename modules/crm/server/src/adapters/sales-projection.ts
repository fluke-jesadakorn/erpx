import {crmLeadProjectionScope} from "@erpx/crm-server/adapters/record-purchases";
import {nativeCrmReadAll,CRM_RD_SALES_OPEN_OPPORTUNITIES,CRM_RD_SALES_OPEN_OPPORTUNITIES_SCOPED,CRM_RD_SALES_OPEN_OPPORTUNITIES_DENIED,CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS,CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS_SCOPED,CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS_DENIED} from './native-crm-read';
import {hasPermission} from '@erpx/identity-access-ui/lib/permissions';
import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import type {Row} from '@erpx/commerce-server/public/commerce';
function orderScope(actor: WorkContext, alias = "o") {
  return { sql: `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?)`, args: [actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId] };
}
export async function salesOpportunityCounts(write:SqlDatabase,actor:WorkContext,ids:string[]){if(!ids.length)return [];const purchase=await crmLeadProjectionScope(write,actor,'l'),lead=orderScope(actor,'l'),kind=purchase.args.length===0?CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS:hasPermission(actor,'commerce.read')?CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS_SCOPED:CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS_DENIED;return (await nativeCrmReadAll<{ customer_id: string; count: number }>(kind,[...lead.args,...purchase.args,ids.join(',')],write)).results;}
export async function salesOpenOpportunities(write:SqlDatabase,actor:WorkContext,id:string){const purchase=await crmLeadProjectionScope(write,actor,'l'),lead=orderScope(actor,'l'),kind=purchase.args.length===0?CRM_RD_SALES_OPEN_OPPORTUNITIES:hasPermission(actor,'commerce.read')?CRM_RD_SALES_OPEN_OPPORTUNITIES_SCOPED:CRM_RD_SALES_OPEN_OPPORTUNITIES_DENIED;return (await nativeCrmReadAll<Row>(kind,[...lead.args,...purchase.args,id],write)).results;}
