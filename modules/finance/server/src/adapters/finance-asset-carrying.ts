import { ASSET_DEPRECIATIONS_SQL, openingBalanceSql } from './finance-read-tail-r39-sql';
import "server-only";
import {nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_ASSET_CARRYING_RUNS,FINANCE_RD_ASSET_CARRYING_OPENING_RULE,FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING,FINANCE_RD_ASSET_DEPRECIATIONS,FINANCE_RD_ASSET_OPENING_BALANCE,FINANCE_RD_ASSET_CARRYING_JOURNAL_LINES,FINANCE_RD_ASSET_CARRYING_POSTINGS,FINANCE_RD_ASSET_CARRYING_ADJUSTMENTS} from './native-finance-read';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { sha256 } from "@erpx/platform-runtime-server/public/crypto";

import {createAssetCarryingEvidence} from '@erpx/finance-server/application/asset-carrying';
import type {AssetCarryBook,AssetCarryingRow as Row} from '@erpx/finance-server/domain/asset-carrying';
export type {AssetCarryBasis,AssetCarryBook} from '@erpx/finance-server/domain/asset-carrying';
export const assetCarryingEvidence=(db:SqlDatabase,a:Row,books:AssetCarryBook[])=>createAssetCarryingEvidence({error:(...args)=>new ApiError(...args),hash:sha256,lines:async(ids)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_CARRYING_JOURNAL_LINES,[ids.join(',')],db)).results,
legacy:async(assetId)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_DEPRECIATIONS,[assetId],db)).results,
runs:async(assetId)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_CARRYING_RUNS,[assetId],db)).results,
openingRule:async(companyId,primaryChartId,secondaryChartId)=>nativeFinanceReadFirst<Row>(FINANCE_RD_ASSET_CARRYING_OPENING_RULE,[companyId,primaryChartId,secondaryChartId],db),
primaryOpening:async(companyId,chartId,effectiveDate)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_OPENING_BALANCE,[companyId, chartId, effectiveDate],db)).results,
mappedOpening:async(ruleId,companyId)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING,[ruleId,`book-opening-${ruleId}`,companyId],db)).results,
projections:async(afterIds,chartId)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_CARRYING_POSTINGS,[afterIds.join(','),chartId],db)).results,
adjustments:async(companyId,chartId,primaryIds)=>(await nativeFinanceReadAll<Row>(FINANCE_RD_ASSET_CARRYING_ADJUSTMENTS,[companyId,chartId,primaryIds.join(',')],db)).results})(a,books);
