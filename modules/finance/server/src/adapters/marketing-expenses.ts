import { lastAuditOwnerProjectionSources as marketingLastAuditProjectionSources } from "@erpx/marketing-server/public/last-audit-owner-projection-sources";
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {nativeFinanceGuard,nativeFinanceReadAll,FINANCE_GUARD_MARKETING_POSTED_EXPENSE,FINANCE_RD_MARKETING_EXPENSE_SOURCES} from './native-finance-read';
import {nativeFinanceLockEffect,FINANCE_LOCK_MARKETING_EXPENSE_JOURNALS_SHARE} from './native-finance-lock';
export type MarketingExpenseSource={source_line_id:string;journal_number:string;entry_date:string;currency:string;account_code:string;account_name:string;description:string;debit_minor:string};
export function marketingExpenseSourceReadLocks(database:SqlDatabase){return [nativeFinanceLockEffect(FINANCE_LOCK_MARKETING_EXPENSE_JOURNALS_SHARE,[],database)];}
export async function marketingExpenseSources(write:SqlDatabase,companyId:string){ return (await nativeFinanceReadAll<MarketingExpenseSource>(FINANCE_RD_MARKETING_EXPENSE_SOURCES,[companyId],write)).results;}
export function prepareMarketingExpenseGuard(write:SqlDatabase,key:string,companyId:string,lineId:string){return nativeFinanceGuard(FINANCE_GUARD_MARKETING_POSTED_EXPENSE,key,'posted-expense',[lineId,companyId]);}
