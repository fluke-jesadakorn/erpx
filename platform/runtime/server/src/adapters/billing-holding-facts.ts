import { hospitalityOwnerProjectionSources as billingProjectionSources } from "@erpx/billing-server/public/hospitality-owner-projection-sources";
import type {PoolClient,Pool} from 'pg';
import { holdingBindingsSql } from './read-tail-sql';
import { planRuntimeControlPlane } from './native-runtime-control-plane';
export function billingHoldingFacts(db:Pick<PoolClient|Pool,'query'>){return {
 holdingExists:async(id:string)=>{const plan=await planRuntimeControlPlane('runtime_rd_holding_exists',[id]);return db.query(plan.sql,[...plan.values]);},
 holdingSlug:async(id:string)=>{const plan=await planRuntimeControlPlane('runtime_rd_holding_slug_by_id',[id]);return db.query<{slug:string}>(plan.sql,[...plan.values]);},
 platformAccounts:()=>db.query<Record<string,unknown>>(holdingBindingsSql('h.holding_id,h.slug,h.display_name,a.version,a.payment_mode', ` h LEFT JOIN (${billingProjectionSources.billing_accounts}) a ON a.holding_id=h.holding_id WHERE h.holding_id <> 'h003' ORDER BY h.display_name`)),
}}
