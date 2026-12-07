import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {planIdentityStatement,PC_COMMERCIAL_SEAT_CANDIDATES} from './native-control-read-plan';

export function commercialSeatCandidates(db:SqlDatabase,asOf:number){return planIdentityStatement(db,PC_COMMERCIAL_SEAT_CANDIDATES,[asOf,asOf]).all<{user_id:string}>();}
/** One owner-local projection for the platform-identity seat account read. Both
 * exported callers plan the same fixed JSON-list statement so the projection
 * cannot drift. Only the already-authorized id list is accepted from a caller. */
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_COMMERCIAL_SEAT_ACCOUNTS_JSON, planIdentityControlRead } from './native-control-read-plan';
export async function commercialSeatAccounts(db:SqlDatabase,ids:string[]){return executeNativeAll<{user_id:string;status:string|null;platform_identity:boolean}>(db, await planIdentityControlRead(PC_COMMERCIAL_SEAT_ACCOUNTS_JSON, [JSON.stringify(ids)]));}
export async function commercialSeatProjectionAccounts(db:SqlDatabase,ids:string[]){return executeNativeAll<{user_id:string;status:string|null;platform_identity:boolean}>(db, await planIdentityControlRead(PC_COMMERCIAL_SEAT_ACCOUNTS_JSON, [JSON.stringify(ids)]));}
