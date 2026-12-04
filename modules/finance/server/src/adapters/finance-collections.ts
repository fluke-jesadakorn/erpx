import { versionStatusGuardSql } from './finance-read-tail-r52-sql';
import { primaryChartIdByRuleSql } from './finance-read-tail-r61-sql';
import {withFinancePurchasedCommand,withFinancePurchasedRead,requireFinancePurchasedRead} from "@erpx/finance-server/adapters/purchase-boundary";
import { COLLECTIONS_TOOL_GUARD_SQL } from './finance-read-tail-r18-sql';
import {nativeFinanceReadFirst,FINANCE_RD_COLLECTION_INVOICE_ROW,FINANCE_RD_COLLECTION_EXISTING_STAGE,FINANCE_RD_COLLECTION_CASE_BY_ID,FINANCE_RD_COLLECTION_CASE_CHILD,FINANCE_RD_COLLECTION_CASE_DELIVERY,FINANCE_RD_FIN5_CHART_CURRENCY} from './native-finance-read';
import { nativeFinanceCollections } from '@erpx/collaboration-server/public/native/native-finance-collections';
import {financeCommandReceipts} from "@erpx/workflow-server/public/finance-command-receipts";
import type { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {nativeFinanceCommit} from "@erpx/finance-ui/public/native/native-finance-owner-envelope";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { samePerson } from "@erpx/identity-access-ui/lib/iam";
import { sha256 } from "@erpx/platform-runtime-server/public/crypto";
import { invoiceHistoryCte } from "@erpx/finance-server/public/finance-history";
import type {financeReviewSchema} from "@erpx/finance-server/domain/review";
import { requireFinanceTool } from "@erpx/finance-server/public/finance-company-tools";
import { readListPage } from "@erpx/work-projection-server/public/list-page";
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {createFinanceCollections} from '@erpx/finance-server/application/collections';
import type {CollectionInvoice,CollectionQuery,collectionCaseSchema,reviseCollectionCaseSchema} from '@erpx/finance-server/domain/collections';
export {collectionCaseSchema,reviseCollectionCaseSchema} from '@erpx/finance-server/domain/collections';
export type {CollectionQuery} from '@erpx/finance-server/domain/collections';
function nativeCollections(provided?:SqlDatabase){let write:SqlDatabase;return createFinanceCollections({error:(...args)=>new ApiError(...args),permission:requirePermission,samePerson,ready:async actor=>{write=provided??(await holdingResources(actor.holdingId)).write},now:Date.now,id:()=>crypto.randomUUID(),hash:sha256,tool:actor=>requireFinanceTool(write,actor.companyId,'collections'),replay:async(actor,key,op,input)=>{const r=await financeCommandReceipts(write).record(key);return r?replayCommand(write,actor,key,op,r.record_id,input):null},reviewReplay:(actor,key,op,id,input)=>replayCommand(write,actor,key,op,id,input),invoice:async(actor,id)=>nativeFinanceReadFirst<CollectionInvoice>(FINANCE_RD_COLLECTION_INVOICE_ROW,[id,actor.companyId],write),
existingStage:async(actor,row,ageStage)=>nativeFinanceReadFirst(FINANCE_RD_COLLECTION_EXISTING_STAGE,[actor.companyId,row.id,row.version,ageStage],write),
prepareCommit:async(facts)=>{const {actor,key,op,input,id,row,ageStage,message,hash}=facts;return nativeFinanceCommit(write, actor, key, op, input, id, 1, { id, status: "draft", version: 1, message, stage: ageStage }, 'collab_finance_collection_prepare', [id, actor.companyId, row.id, row.version, input.asOf, ageStage, row.outstanding_minor, row.currency, message, hash, actor.userId, Date.now(), id], [
      assertion(
        write,
        key,
        "tool",
        COLLECTIONS_TOOL_GUARD_SQL,
        [actor.companyId],
      ),
      assertion(
        write,
        key,
        "invoice",
        "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status IN ('posted','partially_paid') AND p.version=?)",
        [
          row.id,
          actor.companyId,
          row.version,
          row.outstanding_minor,
          row.party_version,
        ],
      ),
    ]);},
parent:async(actor,parentId)=>nativeFinanceReadFirst<{
      id: string;
      root_id: string;
      revision_number: number;
      version: number;
      invoice_id: string;
      stage: string;
      status: string;
      as_of_date: string;
    }>(FINANCE_RD_COLLECTION_CASE_BY_ID,[parentId, actor.companyId],write),
hasChild:async(parentId)=>nativeFinanceReadFirst(FINANCE_RD_COLLECTION_CASE_CHILD,[parentId],write),
hasDelivery:async(rootId)=>nativeFinanceReadFirst(FINANCE_RD_COLLECTION_CASE_DELIVERY,[rootId],write),
reviseCommit:async(facts)=>{const {actor,key,op,parentId,input,id,parent,invoice,message,sourceHash,now}=facts;return nativeFinanceCommit(write, actor, key, op, { parentId, ...input }, id, 1, {
      id,
      rootId: parent.root_id,
      parentId,
      revision: parent.revision_number + 1,
      version: 1,
      status: "draft",
      message,
      stage: parent.stage,
    }, 'collab_finance_collection_revise', [parentId, id, actor.companyId, invoice.id, invoice.version, input.asOf, parent.stage, invoice.outstanding_minor, invoice.currency, message, sourceHash, actor.userId, now, parent.root_id, parent.revision_number + 1, parentId, parent.version + 1, input.reason], [
      assertion(write, key, "tool", COLLECTIONS_TOOL_GUARD_SQL, [actor.companyId]),
      assertion(write, key, "parent", versionStatusGuardSql('finance_collection_cases', '?', ') AND NOT EXISTS(SELECT 1 FROM finance_collection_cases WHERE parent_case_id=?) AND NOT EXISTS(SELECT 1 FROM finance_collection_deliveries d JOIN finance_collection_cases c ON c.id=d.case_id WHERE c.root_id=?)'), [parentId, actor.companyId, input.expectedVersion, parent.status, parentId, parent.root_id]),
      assertion(write, key, "invoice", "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status=? AND p.version=?)", [invoice.id, actor.companyId, invoice.version, invoice.outstanding_minor, invoice.status, invoice.party_version]),
    ]);},
case:async(actor,id)=>nativeFinanceReadFirst<{
      status: string;
      version: number;
      invoice_id: string;
      invoice_version: number;
      source_hash: string;
      message: string;
      prepared_by: string;
      reviewed_by: string | null;
    }>(FINANCE_RD_COLLECTION_CASE_BY_ID,[id, actor.companyId],write),
decisionCommit:async(facts)=>{const {actor,id,input,action,key,op,row,invoice,status,now,payloadHash}=facts;
  const effects = [];
  if (action !== "cancel") effects.push(assertion(write, key, "invoice", "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status=? AND p.version=?)", [invoice!.id, actor.companyId, invoice!.version, invoice!.outstanding_minor, invoice!.status, invoice!.party_version]));
  effects.push(assertion(write, key, "case-version", versionStatusGuardSql('finance_collection_cases', '?', ''), [id, actor.companyId, input.expectedVersion, row.status]));
  const deliver = action === "test-deliver";
  return nativeFinanceCommit(write, actor, key, op, input, id, row.version + 1, { id, status, version: row.version + 1, adapter: deliver ? "test" : null }, deliver ? 'collab_finance_collection_deliver' : 'collab_finance_collection_decide', deliver ? [id, actor.companyId, actor.userId, payloadHash, now, status, status, actor.userId, status, input.reason, status, now, id] : [status, status, actor.userId, status, input.reason, status, now, id], effects);},
picker:async(actor,asOf,query,search)=>{  const [invoices, cases] = await Promise.all([
    readListPage<Record<string, unknown> & { id: string; page_key: string }>(
      write,
      {
        sql: "SELECT i.id,i.invoice_number,i.due_date,i.currency,i.outstanding_minor,i.version,p.name party_name,i.due_date page_key FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.company_id=? AND i.kind='receivable' AND i.status IN ('posted','partially_paid') AND i.outstanding_minor>0 AND i.due_date<? AND (?='' OR strpos(lower(i.invoice_number||' '||p.name),lower(?))>0)",
        args: [actor.companyId, asOf, search, search],
        cursor: query.invoiceCursor,
        scope: [actor.companyId, "finance-collection-invoices", asOf, search],
      },
    ),
    readListPage<Record<string, unknown> & { id: string; page_key: string }>(
      write,
      {
        sql: "SELECT c.*,i.version current_invoice_version,CASE WHEN EXISTS(SELECT 1 FROM finance_collection_cases child WHERE child.parent_case_id=c.id) THEN 0 ELSE 1 END is_current,lpad(c.created_at::text,20,'0') page_key FROM finance_collection_cases c JOIN finance_invoices i ON i.id=c.invoice_id AND i.company_id=c.company_id JOIN finance_parties p ON p.id=i.party_id AND p.company_id=c.company_id WHERE c.company_id=? AND (?='' OR strpos(lower(c.message||' '||i.invoice_number||' '||p.name),lower(?))>0)",
        args: [actor.companyId, search, search],
        cursor: query.caseCursor,
        descending: true,
        scope: [actor.companyId, "finance-collection-cases", search],
      },
    ),
  ]);
return {invoices,cases};},
chart:async(actor,chartId)=>nativeFinanceReadFirst<{ base_currency: string }>(FINANCE_RD_FIN5_CHART_CURRENCY,[chartId,actor.companyId],write),
bookSource:async(actor,chartId,asOf)=>write
    .prepare(
      primaryChartIdByRuleSql("company_id=? AND secondary_chart_id=? AND status='approved' AND effective_date<=? ORDER BY effective_date DESC LIMIT 1"),
    )
    .bind(actor.companyId, chartId, asOf)
    .first<{ primary_chart_id: string }>(),
exposures:async(actor,asOf,chartId)=>(await write
      .prepare(
        `${invoiceHistoryCte} SELECT id,kind,due_date,currency,historical_outstanding_minor,historical_base_outstanding_minor FROM historical_invoice_balances WHERE chart_id=? AND historical_base_outstanding_minor<>0 ORDER BY due_date,id`,
      )
      .bind(
        actor.companyId,
        asOf,
        chartId,
      )
      .all<{
        id: string;
        kind: string;
        due_date: string;
        currency: string;
        historical_outstanding_minor: number;
        historical_base_outstanding_minor: number;
      }>()).results,
opening:async(actor,chartId,asOf)=>write
      .prepare(
        "SELECT COALESCE(SUM(l.base_debit_minor-l.base_credit_minor),0) value FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id JOIN finance_accounts a ON a.id=l.account_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? AND a.control_kind='bank'",
      )
      .bind(actor.companyId, chartId, asOf)
      .first("value")});}
export const prepareCollectionCase=(actor:WorkContext,input:z.infer<typeof collectionCaseSchema>,key:string)=>withFinancePurchasedCommand(actor,{key,operation:"finance.collection.prepare",purpose:"settle-existing",capability:"finance.receivables"},tx=>nativeCollections(tx).prepareCollectionCase(actor,input,key));
export const reviseCollectionCase=(actor:WorkContext,parentId:string,input:z.infer<typeof reviseCollectionCaseSchema>,key:string)=>withFinancePurchasedCommand(actor,{key,operation:"finance.collection.revise",purpose:"settle-existing",capability:"finance.receivables"},tx=>nativeCollections(tx).reviseCollectionCase(actor,parentId,input,key));
export const decideCollectionCase=(actor:WorkContext,id:string,input:z.infer<typeof financeReviewSchema>,action:'approve'|'cancel'|'test-deliver',key:string)=>withFinancePurchasedCommand(actor,{key,operation:`finance.collection.${action}`,purpose:"settle-existing",capability:"finance.receivables"},tx=>nativeCollections(tx).decideCollectionCase(actor,id,input,action,key));
export const collectionWorkspace=async(actor:WorkContext,asOf:string,query:CollectionQuery={},provided?:SqlDatabase)=>{if(provided){await requireFinancePurchasedRead(provided,actor,"finance.receivables");return nativeCollections(provided).collectionWorkspace(actor,asOf,query);}return withFinancePurchasedRead(actor,db=>nativeCollections(db).collectionWorkspace(actor,asOf,query),"finance.receivables");};
export const cashDueForecast=async(actor:WorkContext,input:{chartId:string;asOf:string},provided?:SqlDatabase)=>{if(provided){await requireFinancePurchasedRead(provided,actor,"finance.banking");return nativeCollections(provided).cashDueForecast(actor,input);}return withFinancePurchasedRead(actor,db=>nativeCollections(db).cashDueForecast(actor,input),"finance.banking");};
