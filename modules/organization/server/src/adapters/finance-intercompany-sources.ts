import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeOrgOne} from './native-organization-owner-write';
export function financeIntercompanyActiveCompany(db:SqlDatabase,id:string){return nativeOrgOne<{id:string}>(db,id,'org_read_active_company_by_id',[id]);}
/** Organization owns this active-company source; Finance adds its own entity exclusion in the same supplied query. */
export const financeIntercompanyAvailableCompanySource="SELECT n.id AS company_id,n.display_name FROM organization_nodes n WHERE n.kind='company' AND n.status='active'";
