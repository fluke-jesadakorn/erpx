import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeWorkflowWrite} from './native-workflow-write';
export function assertion(db:SqlDatabase,id:string,step:string,query:string,args:(string|number|null)[]=[]){return nativeWorkflowWrite('wf_native_command_assertions_3', [id,step,...args, query]);}
/** Package an owner-planned caller-unit guard for the native assertion writer. */
export function assertionPlan(db:SqlDatabase,id:string,step:string,plan:{sql:string;values:readonly unknown[]}){return nativeWorkflowWrite('wf_native_command_assertions_3', [id,step,...plan.values, plan.sql]);}
