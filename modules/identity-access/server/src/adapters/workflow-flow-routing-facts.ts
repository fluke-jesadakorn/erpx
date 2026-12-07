import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {planIdentityStatement,PC_FLOW_ROUTING_MEMBERS} from './native-control-read-plan';
export function createFlowRoutingSourceRepository(database:SqlDatabase){return {readReadFlowMembers(companyId:string,now:number,now2:number){return planIdentityStatement(database,PC_FLOW_ROUTING_MEMBERS,[companyId,now,now2]).all<{user_id:string;name:string}>();}};}
