/** Collaboration read-tail fragments shared across owner adapters. Text only: binds and locks are unchanged. */
/** Byte-identical Task-origin existence guard shared by the queued read sources,
 * Task read policy and purchase source readers. Only the quantifier, origin alias
 * and joined tail vary; the fixed task-origin existence head, bind order and
 * lock semantics stay unchanged. */
export const socialTaskOriginGuard=(quantifier:string,alias:string,tail:string)=>`${quantifier}SELECT 1 FROM social_task_origins ${alias}${tail}`;
const workforceActorScopeColumns=`(SELECT ?::text company_id,?::text branch_id,?::text department_id)`;
export const workforceActorScopeExists=(where:string)=>`EXISTS(SELECT 1 FROM ${workforceActorScopeColumns} workforce_actor_scope WHERE ${where})`;
export const socialPurchaseActorFeature=(predicate:string)=>`SELECT 1 FROM social_purchase_actor WHERE ${predicate}`;
export const socialPurchaseActorExists=(predicate:string)=>`EXISTS(${socialPurchaseActorFeature(predicate)})`;
/** Byte-identical project-purchase source-absence guard shared across the two
 * read-policy call sites in work-social-read-policy.ts. Only the trailing
 * authorization predicate varies; binds and lock semantics are unchanged. */
export const projectPurchaseSourceAbsent=(sourceRows:string,purchaseSources:string,predicate:string)=>`SELECT 1 FROM (${sourceRows}) source JOIN (${purchaseSources}) social_project_source ON social_project_source.source_kind=source.kind AND social_project_source.source_id=source.id AND social_project_source.company_id=p.company_id WHERE NOT (${predicate})`;
/** Byte-identical PMS post-source absence guard shared by the collaboration
 * source-authorization predicate (pms-source-authorization.ts) and the Social
 * source-access policy (social-source-policy.ts). Only the post alias and the
 * trailing condition vary; the fixed `ps.post_id=<post>.id AND
 * ps.source_kind='pms_record'` head, bind order and lock semantics stay. */
export const socialPostSourcePmsGuard=(post:string,tail:string)=>`NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=${post}.id AND ps.source_kind='pms_record'${tail})`;
/** Byte-identical PMS source-record existence guard shared by the work social
 * source predicates, the product source entry and the draft capabilities reader.
 * Only the fact rows, alias and source/company references vary; the fixed `id`
 * fact column, bind order and lock semantics stay unchanged. */
export const socialPmsSourceFactExists=(rows:string,alias:string,sourceRef:string,companyRef:string)=>`EXISTS(SELECT 1 FROM (${rows}) ${alias} WHERE ${alias}.id=${sourceRef} AND ${alias}.company_id=${companyRef})`;
/** Byte-identical Social purchase actor CTE shared by the selected/current
 * scope readers and the queued reply authority reader. Callers pass only their
 * original body fragment; clock and authority predicates, binds and lock
 * semantics stay at the call sites. */
export const socialPurchaseActorCte=(body:string)=>`WITH social_purchase_actor AS MATERIALIZED(SELECT ${body}) `;
