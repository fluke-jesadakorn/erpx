import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePosStartupSourceStateStatement} from './native-pos-core-statement';
export function posStartupSourceReadLocks(database:SqlDatabase){return [database.prepare('LOCK TABLE pos_settings,pos_registers,pos_catalog,pos_register_catalog,pos_sales,pos_shifts,pos_payments,pos_refunds,pos_postings IN SHARE MODE')];}
export async function posStartupSourceState(database:SqlDatabase,companyId:string){
 const state=await nativePosStartupSourceStateStatement<{economics:boolean;image:string}>(database,companyId);
 if(!state)throw Error('Original POS startup source unavailable');return state;
}
