import "server-only";
import contract from './read-head-sources.json' with { type: 'json' };
/** Closed owner read projections rendered from the native read-head contract
 * (`read_head.rs` `render_select` over `read-head-sources.json`); consumers
 * retain original filters, aliases and binds in their supplied
 * statement/transaction. No SQL literal remains in TypeScript. */
const heads = contract as { readonly selectHead: string };
const ownerColumnProjection = (columns: string, table: string) =>
  `${heads.selectHead.replace('{projection}', () => columns).replace('{tail}', () => '')} FROM ${table}`;
export const lastAuditOwnerProjectionSources = {
  customer_access_bindings: ownerColumnProjection('"id","company_id","order_id","customer_id","email","expires_at","status","reason","created_by","approved_by","reviewed_at","version","created_at","updated_at"', 'customer_access_bindings'),
  customer_access_identities: ownerColumnProjection('"binding_id","user_id","email","bound_at"', 'customer_access_identities'),
} as const;
