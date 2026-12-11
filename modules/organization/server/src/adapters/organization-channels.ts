import {organizationChannelEngagementSql} from '@erpx/people-payroll-server/public/organization-channel-member-projection';
/** The caller supplies a SQL identifier/expression, never end-user SQL. */
export function organizationMemberSql(node:string,user:string){return organizationChannelEngagementSql(node,user);}
