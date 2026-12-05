import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeOrgLockStatement} from './native-organization-lock';
import {ownerProjection} from './organization-column-alias-families-r35';
/** Original Company placement identity, including retained inactive nodes. */
export const talentSettlementPlacements=ownerProjection('id,company_id,branch_id,kind,status','organization_nodes');
export function talentSettlementPlacementReadLocks(database:SqlDatabase){return [nativeOrgLockStatement(database,'org_lock_talent_settlement_placements')];}
