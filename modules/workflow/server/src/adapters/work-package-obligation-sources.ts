import 'server-only';
import {nativeStatement} from '@erpx/platform-runtime-server/public/native-plan';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {approvalInstancesStarWhereSql,approvalStepsStarSql} from './approval-projection-sources';
import {fragments} from './read-fragments';
import contract from './native-workflow-read-sources.json' with { type: 'json' };
/** Byte-identical task-settlement source family: the closed key selects only a
 * fixed contract fragment; no caller supplies a table or predicate. Read-only. */
const workSettlementSourceSql = (key: 'decisions' | 'routineOutbox' | 'routineAudits'): string =>
  ({
    decisions: fragments.workSettlementDecisions,
    routineOutbox: fragments.workSettlementRoutineOutbox,
    routineAudits: fragments.workSettlementRoutineAudits,
  })[key];
/** Raw native approval history; Operations joins actual staff_task IDs before
 * treating any row as Work. Expense/Leave/other owners are never Work duties. */
export const workApprovalSettlementSources={instances:`${approvalInstancesStarWhereSql}record_type='task'`,steps:approvalStepsStarSql,decisions:workSettlementSourceSql('decisions'),routineOutbox:workSettlementSourceSql('routineOutbox'),routineAudits:workSettlementSourceSql('routineAudits')} as const;
export function lockWorkApprovalSettlementSources(database:SqlDatabase){return nativeStatement(database,{sql:contract.workSettlementReadLock,values:[]}).run();}

/** Task commands may write approval steps, so acquire writer leases directly. */
export function workTaskApprovalSourceLocks(database:SqlDatabase){return nativeStatement(database,{sql:contract.workTaskSourceLock,values:[]});}
