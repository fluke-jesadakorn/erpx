import { OPEN_PERIOD_GUARD_SQL } from './finance-read-tail-r16-sql';
import {nativeFinanceReadAll,FINANCE_RD_OPEN_PERIOD_IDS} from './native-finance-read';
import {inventoryReadProjection as inventorycommerceProjection} from '@erpx/commerce-server/public/inventory-read-projections';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import {assertion} from "@erpx/workflow-server/public/command-assertions";
export function inventoryConsumptionSources(db:SqlDatabase){return {async servicePostingConfig(companyId:string){return db.prepare(`SELECT s.chart_id,c.base_currency currency,s.inventory_account_id,s.cogs_account_id,c.base_currency
  ${inventorycommerceProjection.postingSettings} JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id WHERE s.company_id=?`).bind(companyId)
  .first<{chart_id:string;currency:string;inventory_account_id:string;cogs_account_id:string;base_currency:string}>();},
async postingPeriods(companyId:string,entryDate:string,entryDate2:string){return (await nativeFinanceReadAll<{id:string}>(FINANCE_RD_OPEN_PERIOD_IDS,[companyId,entryDate,entryDate2],db)).results;},
guardFinanceMapping(key:string,value:"part-finance-mapping",companyId:string,inventory_account_id:string,cogs_account_id:string){return assertion(db,key,value,`EXISTS(SELECT 1 ${inventorycommerceProjection.postingSettings} JOIN finance_charts c ON c.id=s.chart_id
    JOIN finance_accounts inventory ON inventory.id=s.inventory_account_id AND inventory.company_id=s.company_id AND inventory.chart_id=s.chart_id AND inventory.category='asset' AND inventory.status='active'
    JOIN finance_accounts expense ON expense.id=s.cogs_account_id AND expense.company_id=s.company_id AND expense.chart_id=s.chart_id AND expense.category IN ('expense','other_expense') AND expense.status='active'
    WHERE s.company_id=? AND s.inventory_account_id=? AND s.cogs_account_id=? AND inventory.currency=c.base_currency AND expense.currency=c.base_currency AND inventory.id<>expense.id)`,[companyId,inventory_account_id,cogs_account_id]);}};}
