import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {talentSettlementPlacements,talentSettlementPlacementReadLocks} from "@erpx/organization-server/public/talent-settlement-sources";
import {existsGuardPrefix} from "./talent-read-tail-r27-sources";
import {selectProjection} from "./talent-read-tail-r37-sources";
import {nativeTalentReadAll} from "./native-talent-read";
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
/** Owner-local EXISTS-row family retained by the exported settlement source.
 * The native package facts plan carries its own byte-identical copy. */
const existsRow=(source:string,where:string)=>`${existsGuardPrefix(source)}${where})`;
const requisitions=`${selectProjection(`r.*,${existsRow(`(${talentSettlementPlacements}) branch`,`branch.id=r.branch_id AND branch.company_id=r.company_id AND branch.kind IN ('branch','headquarters')`)} AND (r.department_id IS NULL OR ${existsRow(`(${talentSettlementPlacements}) department`,`department.id=r.department_id AND department.company_id=r.company_id AND department.branch_id=r.branch_id AND department.kind='department'`)}) source_valid`)} FROM talent_requisitions r`;
const applications=`${selectProjection(`a.*,COALESCE(r.source_valid AND a.requisition_version<=r.version AND c.id IS NOT NULL,false) source_valid`)} FROM talent_applications a LEFT JOIN (${requisitions}) r ON r.id=a.requisition_id AND r.company_id=a.company_id LEFT JOIN talent_candidates c ON c.id=a.candidate_id AND c.company_id=a.company_id`;
const offerEventPrefix=`EXISTS(${selectProjection('1')} FROM talent_offer_events event WHERE event.offer_id=o.id AND event.version`;
const offers=`${selectProjection(`o.*,COALESCE(a.source_valid AND o.application_version<=a.version,false) source_valid,${offerEventPrefix}<=o.version AND event.status=o.status AND event.action=CASE o.status WHEN 'declined' THEN 'decline' WHEN 'withdrawn' THEN 'withdraw' WHEN 'accepted' THEN 'accept-offer' ELSE '' END) terminal_evidence`)} FROM talent_offers o LEFT JOIN (${applications}) a ON a.id=o.application_id AND a.company_id=o.company_id`;
/** Raw owned rows remain present when lineage is broken. Included People
 * settlement consumes these facts; valid-only projections cannot produce zero. */
export const talentPackageSettlementSources={requisitions,applications,offers,
 handoffs:`${selectProjection(`h.*,o.status offer_status,o.version offer_version,o.currency,o.base_amount_minor,o.start_date,c.version candidate_version,COALESCE(o.source_valid AND o.status='accepted' AND a.status='accepted' AND h.candidate_id=a.candidate_id AND h.branch_id=r.branch_id AND h.department_id IS NOT DISTINCT FROM r.department_id AND h.source_offer_version<=o.version AND ${offerEventPrefix}=h.source_offer_version AND event.action='accept-offer' AND event.status='accepted'),false) source_valid`)} FROM talent_hire_handoffs h LEFT JOIN (${offers}) o ON o.id=h.offer_id AND o.company_id=h.company_id LEFT JOIN talent_applications a ON a.id=o.application_id AND a.company_id=h.company_id LEFT JOIN talent_requisitions r ON r.id=a.requisition_id AND r.company_id=h.company_id LEFT JOIN talent_candidates c ON c.id=h.candidate_id AND c.company_id=h.company_id`,
 receipts:`${selectProjection('*')} FROM talent_hire_consumption_receipts`,
} as const;
export async function lockTalentPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){
 const {database,companyId}=packageSettlementSource(owner,lock);await nativeTalentReadAll("talent_rd_package_obligation_locks",[],database);await database.batch(talentSettlementPlacementReadLocks(database));sources.set(database,companyId);
}
export function assertTalentPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error("TALENT_PACKAGE_OBLIGATION_SOURCE_REQUIRED");}
export async function talentPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertTalentPackageObligationSources(owner,database,input.companyId);if(input.moduleId!=="talent"||input.packageId!=="recruit"||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("TALENT_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=await nativeTalentReadAll<{kind:string;id:string;version:number;state:string;pending:boolean}>("talent_rd_package_obligation_facts",[input.companyId],database);
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"talent",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.filter(fact=>fact.pending).length};
}
