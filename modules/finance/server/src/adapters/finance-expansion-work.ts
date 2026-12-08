import {FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS,FINANCE_RD_EXPANSION_WORK_ROWS,FINANCE_RD_EXPANSION_WORK_ROWS_OPEN,FINANCE_RD_EXPANSION_WORK_DUE,FINANCE_RD_EXPANSION_WORK_DUE_OPEN,nativeFinanceReadAll} from './native-finance-read';
import {financeSourceAccess} from "@erpx/finance-server/adapters/source-purchases";
import {financePackageEnforcementMode} from "@erpx/commercial-server/public/purchase-command-boundary";
import { createFinanceExpansionWork, type DueWorkRow, type CloseWorkPeriod } from '@erpx/finance-server/application/expansion-work';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { requirePermission } from '@erpx/identity-access-server/public/iam-permissions';
import { holdingResources } from '../../../../../platform/runtime/server/src/public/runtime';
import { financeExpansionClosePending } from '@erpx/finance-server/public/native-expansion-close';
export async function financeExpansionWork(actor: WorkContext) {
    actor=requirePermission(actor,"finance.read");
    const write=(await holdingResources(actor.holdingId)).write,mode=await financePackageEnforcementMode();
    const access=await financeSourceAccess(write,actor,["finance.accounting","finance.banking","finance.close","finance.advanced","finance.receivables"]);
    if(!access["finance.accounting"].history)return [];
const actionAllowed=(kind:string)=>access[["instrument","instrument-run","instrument_payment","calculation","book-adjustment","group-edition","ownership","acquisition","intercompany-pair"].includes(kind)||kind.includes("financing")?"finance.advanced":kind==="collection"?"finance.receivables":kind==="bank"?"finance.banking":"finance.accounting"].settleExisting;
    return createFinanceExpansionWork({actionAllowed, permission: requirePermission, ready: async () => {}, today: () => new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Bangkok', year: 'numeric', month: '2-digit', day: '2-digit' }).format(new Date()), rows: async (actor) => (await nativeFinanceReadAll<{id:string;title:string;kind:string;chart_id:string|null;status:string;prepared_by:string;updated_at:number}>(mode==="enforced"?FINANCE_RD_EXPANSION_WORK_ROWS:FINANCE_RD_EXPANSION_WORK_ROWS_OPEN,Array(18).fill(actor.companyId),write)).results, due: async (actor) => (await nativeFinanceReadAll<DueWorkRow>(mode==="enforced"?FINANCE_RD_EXPANSION_WORK_DUE:FINANCE_RD_EXPANSION_WORK_DUE_OPEN,[actor.companyId],write)).results, periods: async (actor, today) => !access["finance.close"].history?[]:(await nativeFinanceReadAll<CloseWorkPeriod>(FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS, [actor.companyId, today], write)).results, pending: async (company, start, end) => (await financeExpansionClosePending(write,company,start,end)).filter(row=>!row.kind.includes("financing")||access["finance.advanced"].history) })(actor);
}
