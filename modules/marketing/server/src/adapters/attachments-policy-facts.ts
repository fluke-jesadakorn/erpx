import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {MARKETING_RD_ATTACHMENT_FACT_CAMPAIGN,nativeMarketingReadFirst} from "./native-marketing-read";
export function policyMarketingFacts(db:SqlDatabase){return {readMarketingCampaign:(facts:{targetId:string;companyId:string;})=>{return nativeMarketingReadFirst<{ company_id: string; version: number; }>(MARKETING_RD_ATTACHMENT_FACT_CAMPAIGN,{recordId:facts.targetId,companyId:facts.companyId},db);}};}
