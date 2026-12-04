import { tableByIdSql } from './finance-read-tail-r49-sql';
import { withFinancePurchasedRead, withFinancePurchasedCommand, withFinanceConfigurationCommand } from "@erpx/finance-server/adapters/purchase-boundary";
import { FINANCE_ADVISORY_XACT_LOCK_SQL } from "./advisory-lock-dedupe-sql";
import { FINANCE_RD_BOOK_OPENING_BALANCES, FINANCE_RD_BOOK_SOURCE_POSTED_SINCE, FINANCE_RD_BOOK_SECONDARY_RULE_ACTIVE, FINANCE_RD_BOOK_POSTED_CHART, FINANCE_RD_BOOK_WORKSPACE_RULES, FINANCE_RD_BOOK_WORKSPACE_MAPPINGS, FINANCE_RD_BOOK_WORKSPACE_DEFINITIONS, FINANCE_RD_BOOK_WORKSPACE_VALUES, FINANCE_RD_BOOK_ACTIVE_CHARTS, FINANCE_RD_BOOK_WORKSPACE_ACCOUNTS, FINANCE_RD_BOOK_CHART_PAIR, FINANCE_RD_BOOK_CHAIN, FINANCE_RD_BOOK_PRIMARY_CHART_BY_RULE, FINANCE_RD_BOOK_OPEN_PERIOD, FINANCE_RD_BOOK_ACCOUNTS, FINANCE_RD_BOOK_MAPPING_CHANGED, FINANCE_RD_CONTRACT_WORKSPACE_PERIODS, nativeFinanceGuard, nativeFinanceReadAll, nativeFinanceReadFirst } from './native-finance-read';
import { nativeFinanceBooks } from '@erpx/collaboration-server/public/native/native-finance-books';
import {financeCommandReceipts} from "@erpx/workflow-server/public/finance-command-receipts";
import { financeTransaction } from "@erpx/finance-server/public/finance-transactions";
import type { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { isTransactionalSqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {nativeFinanceCommandCommit,nativeFinanceCommit} from "@erpx/finance-ui/public/native/native-finance-owner-envelope";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { samePerson } from "@erpx/identity-access-ui/lib/iam";
import { sha256 } from "@erpx/platform-runtime-server/public/crypto";
import { requireFinanceMoneyScale } from "@erpx/finance-server/public/finance-money-policy";

import {createFinanceBooks,type BookReviewRepository} from '@erpx/finance-server/application/books';
import type {OpeningRow,dimensionSchema,bookRuleSchema} from '@erpx/finance-server/domain/books';
import {financeReviewSchema} from '@erpx/finance-server/domain/review';
export {dimensionSchema,bookRuleSchema} from '@erpx/finance-server/domain/books';
export {financeReviewSchema} from '@erpx/finance-server/domain/review';
async function opening(
  db: SqlDatabase,
  company: string,
  chart: string,
  date: string,
) {
  return (
    await nativeFinanceReadAll<OpeningRow>(FINANCE_RD_BOOK_OPENING_BALANCES, [company, chart, date], db)
  ).results;
}
async function commandReplay<Result=Record<string,unknown>>(
  db: SqlDatabase,
  actor: WorkContext,
  key: string,
  op: string,
  input: unknown,
) {
  const receipt = await financeCommandReceipts(db).record(key);
  return receipt
    ? replayCommand<Result>(
        db,
        actor,
        key,
        op,
        receipt.record_id,
        input,
      )
    : null;
}
function nativeBookReview(db:SqlDatabase):BookReviewRepository{return {replay:(actor,key,op,id,input)=>replayCommand(db,actor,key,op,id,input),opening:(companyId,chartId,date)=>opening(db,companyId,chartId,date),rule:async(actor,id)=>db
      .prepare(
        tableByIdSql('finance_book_rules') + ' FOR UPDATE',
      )
      .bind(id, actor.companyId)
      .first<{
        status: string;
        version: number;
        primary_chart_id: string;
        secondary_chart_id: string;
        effective_date: string;
        opening_json: string;
        opening_hash: string;
        opening_period_id: string;
        prepared_by: string;
      }>(),
lockPrimary:async(chartId)=>db
      .prepare(FINANCE_ADVISORY_XACT_LOCK_SQL)
      .bind(`finance-book-${chartId}`)
      .run(),
sourcePostedSince:async(chartId,effectiveDate)=>nativeFinanceReadFirst<object>(FINANCE_RD_BOOK_SOURCE_POSTED_SINCE,[chartId,effectiveDate],db),
alreadyActive:async(chartId)=>nativeFinanceReadFirst<object>(FINANCE_RD_BOOK_SECONDARY_RULE_ACTIVE,[chartId],db),
targetPosted:async(chartId)=>nativeFinanceReadFirst<object>(FINANCE_RD_BOOK_POSTED_CHART,[chartId],db),
decisionCommit:async(facts)=>{const {actor,id,input,action,key,op,rule,now,rows,createOpening}=facts;const steps=[];if(action==='approve'){
      steps.push(
        nativeFinanceGuard('finance_guard_period_open_dates', key, "opening-period", [
          rule.opening_period_id,
          actor.companyId,
          rule.effective_date,
          rule.effective_date,
        ]),
      );
      if (createOpening) {
        const jid = `book-opening-${id}`;
        steps.push(
            await nativeFinanceBooks(db, actor.companyId).openingJournal([jid, rule.opening_period_id, jid, rule.effective_date, id, rule.prepared_by, actor.userId, now, now, now, rule.secondary_chart_id,]),
        );
        for (const [i, r] of rows.entries()) {
          steps.push(
              await nativeFinanceBooks(db, actor.companyId).openingJournalLines([`${jid}-${i}`, jid, Math.max(r.minor, 0), Math.max(-r.minor, 0), Math.max(r.minor, 0), Math.max(-r.minor, 0), r.dimensions, i, id, r.accountId,]),
          );
        }
      }}
    steps.push(
        await nativeFinanceBooks(db, actor.companyId).ruleDecision([action === "approve" ? "approved" : "rejected", actor.userId, input.reason, now, id,]),
    );
    return nativeFinanceCommandCommit(
      db,
      actor,
      key,
      op,
      input,
      id,
      rule.version + 1,
      {
        id,
        status: action === "approve" ? "approved" : "rejected",
        version: rule.version + 1,
      },
      steps,
    );}}}
function nativeBooks(provided?:SqlDatabase){let write:SqlDatabase;return createFinanceBooks({error:(...args)=>new ApiError(...args),permission:requirePermission,samePerson,ready:async actor=>{write=provided??(await holdingResources(actor.holdingId)).write},now:Date.now,id:()=>crypto.randomUUID(),hash:sha256,commandReplay:<Result>(actor:WorkContext,key:string,op:string,input:unknown)=>commandReplay<Result>(write,actor,key,op,input),moneyScale:(companyId,currency)=>requireFinanceMoneyScale(write,companyId,currency),opening:(companyId,chartId,date)=>opening(write,companyId,chartId,date),reviewTransaction:async(actor,run)=>{if(provided)return run(nativeBookReview(provided));if(!isTransactionalSqlDatabase(write))throw new ApiError(503,'TRANSACTION_REQUIRED','Book approval requires PostgreSQL transactions.');return financeTransaction(write,db=>run(nativeBookReview(db)))},workspace:async(actor)=>{  const [definitions, values, rules, mappings, charts, accounts, periods] =
    await Promise.all([
      nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_BOOK_WORKSPACE_DEFINITIONS, [actor.companyId], write),
      nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_BOOK_WORKSPACE_VALUES, [actor.companyId], write),
      nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_BOOK_WORKSPACE_RULES, [actor.companyId], write),
      nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_BOOK_WORKSPACE_MAPPINGS, [actor.companyId], write),
      nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_BOOK_ACTIVE_CHARTS, [actor.companyId], write),
      nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_BOOK_WORKSPACE_ACCOUNTS, [actor.companyId], write),
      nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_CONTRACT_WORKSPACE_PERIODS, [actor.companyId], write),
    ]);
  return {
    definitions: definitions.results,
    values: values.results,
    rules: rules.results,
    mappings: mappings.results,
    charts: charts.results,
    accounts: accounts.results,
    periods: periods.results,
  };},
dimensionCommit:async(facts)=>{const {actor,input,key,op,id,now,valueIds}=facts;return nativeFinanceCommit(write, actor, key, op, input, id, 1, { id, status: "active", version: 1 }, 'collab_books_dimension', [id, actor.companyId, input.code, input.name, input.required ? 1 : 0, actor.userId, now, input.values.length, ...input.values.flatMap((v, index) => [valueIds[index], id, actor.companyId, v.code, v.name, now])]);},
charts:async(actor,primaryChartId,secondaryChartId)=>(await nativeFinanceReadAll<{ id: string; base_currency: string }>(FINANCE_RD_BOOK_CHART_PAIR,[actor.companyId,primaryChartId,secondaryChartId],write)).results,
chain:async(actor,primaryChartId,secondaryChartId)=>nativeFinanceReadFirst<object>(FINANCE_RD_BOOK_CHAIN,[actor.companyId,primaryChartId,secondaryChartId],write),
existingRule:async(secondaryChartId)=>nativeFinanceReadFirst<{ primary_chart_id: string }>(FINANCE_RD_BOOK_PRIMARY_CHART_BY_RULE,[secondaryChartId],write),
targetPosted:async(secondaryChartId)=>nativeFinanceReadFirst<object>(FINANCE_RD_BOOK_POSTED_CHART,[secondaryChartId],write),
openingPeriod:async(actor,periodId,effectiveDate)=>nativeFinanceReadFirst<object>(FINANCE_RD_BOOK_OPEN_PERIOD,[actor.companyId,periodId,effectiveDate,effectiveDate],write),
accounts:async(actor,primaryChartId,secondaryChartId)=>(await nativeFinanceReadAll<{
        id: string;
        chart_id: string;
        category: string;
        control_kind: string;
        currency: string | null;
        status: string;
      }>(FINANCE_RD_BOOK_ACCOUNTS,[actor.companyId,primaryChartId,secondaryChartId],write)).results,
mappingChanged:async(secondaryChartId,primaryAccountId,secondaryAccountId)=>nativeFinanceReadFirst<object>(FINANCE_RD_BOOK_MAPPING_CHANGED,[secondaryChartId,primaryAccountId,secondaryAccountId],write),
prepareCommit:async(facts)=>{const {actor,input,key,op,id,now,openingHash,rows}=facts;return nativeFinanceCommit(write, actor, key, op, input, id, 1, { id, status: "draft", version: 1, openingHash, opening: rows }, 'collab_books_rule', [id, actor.companyId, input.primaryChartId, input.secondaryChartId, input.effectiveDate, actor.userId, input.reason, JSON.stringify(rows), openingHash, input.openingPeriodId, now, input.mappings.length, ...input.mappings.flatMap((m) => [id, m.primaryAccountId, m.secondaryAccountId])]);}})}
export const financeBookWorkspace=(actor:WorkContext,provided?:SqlDatabase)=>provided?nativeBooks(provided).financeBookWorkspace(actor):withFinancePurchasedRead(actor,db=>nativeBooks(db).financeBookWorkspace(actor));
export const createFinanceDimension=(actor:WorkContext,input:z.infer<typeof dimensionSchema>,key:string)=>withFinanceConfigurationCommand(actor,{key,operation:"finance.dimension.create",purpose:"new-work"},tx=>nativeBooks(tx).createFinanceDimension(actor,input,key));
export const prepareBookRule=(actor:WorkContext,input:z.infer<typeof bookRuleSchema>,key:string)=>withFinancePurchasedCommand(actor,{key,operation:"finance.book.prepare",purpose:"new-work"},tx=>nativeBooks(tx).prepareBookRule(actor,input,key));
export const decideBookRule=(actor:WorkContext,id:string,input:z.infer<typeof financeReviewSchema>,action:'approve'|'reject',key:string)=>withFinancePurchasedCommand(actor,{key,operation:`finance.book.${action}`,purpose:"settle-existing"},tx=>nativeBooks(tx).decideBookRule(actor,id,input,action,key));
export const financeBookRecord=(actor:WorkContext,id:string,provided?:SqlDatabase)=>provided?nativeBooks(provided).financeBookRecord(actor,id):withFinancePurchasedRead(actor,db=>nativeBooks(db).financeBookRecord(actor,id));
