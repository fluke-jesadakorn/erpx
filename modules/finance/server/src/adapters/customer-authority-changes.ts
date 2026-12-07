import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from '@erpx/commerce-server/public/commerce';
import {nativeFinanceReadAll,FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY,FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES} from './native-finance-read';
export async function customerAuthorityCandidates(write:SqlDatabase,companyId:string,kind:'identity'|'duplicates') { return (await nativeFinanceReadAll<Row>(kind==='identity'?FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY:FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES,[companyId],write)).results; }
