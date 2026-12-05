import { ASSET_DEPRECIATIONS_SQL, openingBalanceSql } from './finance-read-tail-r39-sql';
import "server-only";
import {nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_ASSET_CARRYING_RUNS,FINANCE_RD_ASSET_CARRYING_OPENING_RULE,FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING} from './native-finance-read';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { sha256 } from "@erpx/platform-runtime-server/public/crypto";

import {createAssetCarryingEvidence} from '@erpx/finance-server/application/asset-carrying';
import type {AssetCarryBook,AssetCarryingRow as Row} from '@erpx/finance-server/domain/asset-carrying';
export type {AssetCarryBasis,AssetCarryBook} from '@erpx/finance-server/domain/asset-carrying';
export const assetCarryingEvidence=(db:SqlDatabase,a:Row,books:AssetCarryBook[])=>createAssetCarryingEvidence({error:(...args)=>new ApiError(...args),hash:sha256,lines:async(ids)=>(await db
      .prepare(
        `SELECT j.id journal_id,j.chart_id,j.company_id,j.entry_date,j.status,j.source_type,j.source_id,j.currency,j.fx_rate_micros,l.account_id,l.ordinal,l.dimension_json,l.base_debit_minor,l.base_credit_minor FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id WHERE j.id IN (${ids.map(() => "?").join(",")}) ORDER BY j.id,l.ordinal`,
      )
      .bind(...ids)
      .all<Row>()).results,
legacy:async(assetId)=>(await db
      .prepare(
        ASSET_DEPRECIATIONS_SQL,
      )
      .bind(assetId)
      .all<Row>()).results,
runs:async(assetId)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_CARRYING_RUNS,[assetId],db)).results,
openingRule:async(companyId,primaryChartId,secondaryChartId)=>nativeFinanceReadFirst<Row>(FINANCE_RD_ASSET_CARRYING_OPENING_RULE,[companyId,primaryChartId,secondaryChartId],db),
primaryOpening:async(companyId,chartId,effectiveDate)=>(await db
          .prepare(
            openingBalanceSql(' '),
          )
          .bind(companyId, chartId, effectiveDate)
          .all<Row>()).results,
mappedOpening:async(ruleId,companyId)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING,[ruleId,`book-opening-${ruleId}`,companyId],db)).results,
projections:async(afterIds,chartId)=>(await db
              .prepare(
                `SELECT p.primary_journal_id,p.secondary_journal_id FROM finance_book_postings p JOIN finance_journals j ON j.id=p.secondary_journal_id WHERE p.primary_journal_id IN (${afterIds.map(() => "?").join(",")}) AND j.chart_id=? ORDER BY p.primary_journal_id`,
              )
              .bind(...afterIds, chartId)
              .all<Row>()).results,
adjustments:async(companyId,chartId,primaryIds)=>(await db
              .prepare(
                `SELECT id,status,journal_id,reversal_journal_id FROM finance_book_adjustments WHERE company_id=? AND chart_id=? AND primary_journal_id IN (${primaryIds.map(() => "?").join(",")}) AND status IN ('posted','reversed') ORDER BY id`,
              )
              .bind(companyId, chartId, ...primaryIds)
              .all<Row>()).results})(a,books);
