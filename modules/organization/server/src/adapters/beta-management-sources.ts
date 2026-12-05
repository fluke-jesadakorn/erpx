import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeOrgUnboundOne} from './native-organization-owner-write';
import {notExistsOrgNodeSql} from './organization-read-tail-sources-r56';
export function betaManagementOrganizationSources(db:SqlDatabase){return {
 invitationCompanySource:'JOIN organization_nodes b ON b.id=i.branch_id WHERE b.company_id=?',
 invitationCompanyPoolSource:'JOIN organization_nodes b ON b.id=i.branch_id WHERE b.company_id=$1',
 companyBranchCount:"(SELECT count(*) FROM organization_nodes WHERE kind='branch' AND company_id=?)",
 emptyBootstrapForest:notExistsOrgNodeSql(''),
 async branchCompany(branchId:string){return nativeOrgUnboundOne<{company_id:string}>(db,'org_read_system_branch_company',[branchId]);},
};}
