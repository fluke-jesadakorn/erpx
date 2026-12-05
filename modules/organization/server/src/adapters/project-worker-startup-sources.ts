import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeOrgAll,nativeOrgOne} from './native-organization-owner-write';
/** Fixed Organization references for a real HR placement, never automatic
 * creation of a Branch, Level, Position, manager or authority seat. */
export function projectWorkerOrganizationSourceLocks(database:SqlDatabase,writer=false){return [database.prepare('LOCK TABLE organization_nodes,organization_positions,staff_levels,authority_seats IN SHARE MODE'),database.prepare(`LOCK TABLE staff_organization_history,staff_level_history IN ${writer?'SHARE ROW EXCLUSIVE':'SHARE'} MODE`)];}
export async function projectWorkerOrganizationSource(database:SqlDatabase,companyId:string){
 const [nodes,positions,levels,image]=await Promise.all([
  nativeOrgAll<{id:string;kind:string;display_name:string;branch_id:string|null}>(database,companyId,'project_worker_nodes',[companyId]),
  nativeOrgAll<{id:string;title:string;branch_id:string|null;department_id:string|null;level_id:string;is_ceo:boolean|number}>(database,companyId,'project_worker_positions',[companyId]),
  nativeOrgAll<{id:string;name:string}>(database,companyId,'project_worker_levels',[companyId]),
  nativeOrgOne<{image:string}>(database,companyId,'project_worker_source_image',[companyId,companyId,companyId,companyId]).then(row=>row?.image??null),
 ]);
 return {nodes,positions,levels,image};
}
