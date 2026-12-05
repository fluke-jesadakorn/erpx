import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePosStartupSourceStateStatement} from './native-pos-core-statement';
import {nativePosLockContract,POS_LOCK_STARTUP_SOURCES} from './native-pos-lock';
export function posStartupSourceReadLocks(database:SqlDatabase){return nativePosLockContract(POS_LOCK_STARTUP_SOURCES,database);}
export async function posStartupSourceState(database:SqlDatabase,companyId:string){
 const state=await nativePosStartupSourceStateStatement<{economics:boolean;image:string}>(database,companyId);
 if(!state)throw Error('Original POS startup source unavailable');return state;
}
