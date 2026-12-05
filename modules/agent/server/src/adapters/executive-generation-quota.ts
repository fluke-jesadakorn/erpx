import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {AGENT_GUARD_EXECUTIVE_GENERATION_QUOTA,nativeAgentGuard} from './native-agent-read';
/** Executive-generation quota guard. The fixed composed condition is owned by
 * the native Agent guard registry; this adapter keeps only the closed kind and
 * the unchanged positional binds. */
export function executiveGenerationQuota(database:SqlDatabase){return {guard7(key:string,value:"executive-quota",companyId:string,start:number,companyId2:string,start2:number,companyId3:string,month:string,companyId4:string,month2:string,companyId5:string,month3:string,companyId6:string){return nativeAgentGuard(AGENT_GUARD_EXECUTIVE_GENERATION_QUOTA,key,value,[companyId,start,companyId2,start2,companyId3,month,companyId4,month2,companyId5,month3,companyId6],database,companyId);}};}
