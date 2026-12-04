import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFilesRead,nativeFilesReadAll} from './native-files-command';
/** Named Support owner calls this inside its ticket-binding leased unit. This
 * projection supplies no upload or internal/original-file route. */
export async function supportTicketPortalSharedFiles(database:SqlDatabase,companyId:string,ticketId:string){return (await nativeFilesReadAll<{linkId:string;label:string;previewAvailable:boolean}>('RD_FILES_SUPPORT_SHARED',[companyId,ticketId],database)).results;}
export async function supportTicketPortalPreviewSource(database:SqlDatabase,companyId:string,ticketId:string,linkId:string){return nativeFilesRead<{attachmentId:string;objectKey:string;mediaType:string;witness:string}>('RD_FILES_SUPPORT_PREVIEW',[companyId,ticketId,linkId],database);}
export async function supportTicketPortalFileAccessImage(database:SqlDatabase,id:string){return nativeFilesRead<string>('RD_FILES_SUPPORT_ACCESS_IMAGE',[id],database);}
