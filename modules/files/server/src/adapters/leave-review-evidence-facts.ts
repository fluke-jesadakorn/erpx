import {NO_ATTACHMENT_LINK_SQL} from './read-tail-dedupe-sql';
import {LEAVE_LEGACY_SOURCE_ID_HEAD_SQL} from './read-tail-r47-source-sql';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {nativeFilesGuard} from "./native-files-command";export function leaveReviewEvidenceFacts(database:SqlDatabase){return {guard11(key:string,value:"leave-evidence-canonical-count",id:string,company_id:string,length:number){return nativeFilesGuard('files_guard_leave_canonical_count',key,'leave-evidence-canonical-count',[id, company_id, length]);},
guard12(key:string,value:string,id:string,company_id:string,linkId:string,sourceId:string,purposeKey:string,checksumSha256:string,mediaType:string,bytes:number){return nativeFilesGuard('files_guard_leave_canonical_evidence',key,'leave-evidence-canonical',[id, company_id, linkId, sourceId, purposeKey, checksumSha256, mediaType, bytes]);},
guard13(key:string,value:"leave-evidence-legacy-count",id:string,company_id:string,length:number){return nativeFilesGuard('files_guard_leave_legacy_count',key,'leave-evidence-legacy-count',[id, company_id, length]);},
guard14(key:string,value:string,sourceId:string,id:string,company_id:string,purposeKey:string,checksumSha256:string,mediaType:string,bytes:number){return nativeFilesGuard('files_guard_leave_legacy_evidence',key,'leave-evidence-legacy',[sourceId, id, company_id, purposeKey, checksumSha256, mediaType, bytes]);},
guard15(key:string,value:"leave-evidence-no-pending",id:string,company_id:string){return nativeFilesGuard('files_guard_leave_no_pending',key,'leave-evidence-no-pending',[id, company_id]);},
guard16(key:string,value:"leave-evidence-required-count",value2:(string | number)[],legacyIncluded:boolean){return assertion(database,
                      key,
                      value,
                      `(
                        SELECT count(DISTINCT evidence.source_id)
                        FROM (
                          ${LEAVE_LEGACY_SOURCE_ID_HEAD_SQL}attachment_sets set_row
                          JOIN attachment_links link ON link.set_id=set_row.id
                          JOIN attachments source ON source.id=link.attachment_id
                            AND source.company_id=set_row.company_id
                          WHERE set_row.target_type='leave_request' AND set_row.target_id=?
                            AND set_row.company_id=? AND set_row.purpose_key=?
                            AND set_row.state IN ('draft','bound')
                            AND link.state IN ('draft','bound')
                            AND source.source_state='available'
                          ${legacyIncluded ? `UNION ALL
                          ${LEAVE_LEGACY_SOURCE_ID_HEAD_SQL}attachments source
                          WHERE source.owner_type='leave_request' AND source.owner_id=?
                            AND source.company_id=? AND source.purpose=?
                            AND source.revoked_at IS NULL AND source.source_state='available'
                            AND NOT EXISTS(
                              ${NO_ATTACHMENT_LINK_SQL}
                            )` : ""}
                        ) evidence
                      )>=?`,
                      value2,
                    );}};}
