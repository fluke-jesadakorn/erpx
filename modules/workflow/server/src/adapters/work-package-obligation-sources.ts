import 'server-only';
import {nativeStatement} from '@erpx/platform-runtime-server/public/native-plan';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import contract from './native-workflow-read-sources.json' with { type: 'json' };
export function lockWorkApprovalSettlementSources(database:SqlDatabase){return nativeStatement(database,{sql:contract.workSettlementReadLock,values:[]}).run();}

/** Task commands may write approval steps, so acquire writer leases directly. */
export function workTaskApprovalSourceLocks(database:SqlDatabase){return nativeStatement(database,{sql:contract.workTaskSourceLock,values:[]});}
