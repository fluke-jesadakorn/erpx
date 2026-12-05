import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {createHash} from 'node:crypto';
import {nativeFilesGuard} from "./native-files-command";
import {PUBLICATION_EXISTS_SQL} from './read-tail-r29-source-sql';
import {nativeFilesRead} from './native-files-command';
import {FILES_LOCK_MARKETING_CREATIVE_SOURCES,FILES_LOCK_MARKETING_PUBLICATION_SHARE,nativeFilesLock,nativeFilesLockContract} from './native-files-lock';
const mediaPredicate=`${PUBLICATION_EXISTS_SQL} p
 JOIN attachment_links l ON l.id=p.source_link_id AND l.state='bound'
 JOIN attachment_sets s ON s.id=l.set_id AND s.company_id=p.company_id AND s.state='bound'
 JOIN attachments a ON a.id=l.attachment_id AND a.company_id=p.company_id AND a.source_state='available'
 WHERE p.id=? AND p.company_id=? AND p.state='approved' AND p.target_type='marketing_asset' AND p.target_id=?
 AND s.target_type=p.target_type AND s.target_id=p.target_id AND s.purpose_key='creative')`;
export function prepareMarketingCreativeGuards(db:SqlDatabase,key:string,companyId:string,publicationId:string,assetId:string):SqlStatement[]{return [nativeFilesLock(FILES_LOCK_MARKETING_PUBLICATION_SHARE,db,[publicationId,companyId]),nativeFilesGuard('files_guard_marketing_media',key,'form-media',[publicationId,companyId,assetId])];}
export function approvedMarketingCreative(db:SqlDatabase,companyId:string,publicationId:string,assetId:string){return nativeFilesRead<{id:string;alt_text:string;revision:number;derivative_media_type:string}>('RD_FILES_MARKETING_CREATIVE',[publicationId,publicationId,companyId,assetId],db,companyId);}
/** Form presentation is a read of the actual reviewed public creative, not a
 * staff file authorization. Lease its complete native relation before the
 * form reader's first snapshot; the private image never leaves the server. */
export function marketingCreativeSourceReadLocks(db:SqlDatabase):SqlStatement[]{return nativeFilesLockContract(FILES_LOCK_MARKETING_CREATIVE_SOURCES,db);}
export async function marketingCreativeSourceImage(db:SqlDatabase,companyId:string,publicationId:string,assetId:string){
 const image=await nativeFilesRead<string>('RD_FILES_MARKETING_IMAGE',[publicationId,companyId,assetId],db,companyId);
 return image===null?null:createHash('sha256').update(image).digest('hex');
}
