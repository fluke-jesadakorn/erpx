import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeSupportReadAll,nativeSupportReadFragment} from '@erpx/support-server/adapters/native-support-read';
import { readTailR43ColumnsFromSql } from './read-tail-r43-sql';
export async function supportTicketPortalInstalled(database:SqlDatabase){return Boolean((await nativeSupportReadAll<{installed:boolean}>('support_rd_ticket_portal_installed', [], database)).results[0]?.installed);}
/** Plan the native valid-binding fragment and append the remaining verified
 * customer tail. The server owns the subquery and the admitted shapes; the
 * caller owns only its closed tail and binds. Staff reads are full native kinds. */
export async function portalValidBindingRead(columns:string,tailBinds:1|4|9){
  const head=await nativeSupportReadFragment('support_rd_ticket_portal_valid_bindings',tailBinds);
  return readTailR43ColumnsFromSql(columns,`(${head}) binding`);
}
export async function supportTicketPortalTicketImage(database:SqlDatabase,ticketId:string){return nativeSupportReadAll<{image:string}>('support_rd_ticket_portal_ticket_image',[ticketId],database).then(result => result.results[0]?.image ?? null);}
/** The selected-bindings CTE and the image aggregate are fixed native SQL; the
 * caller supplies only the binding-id set as one scalar JSON bind. */
export async function supportTicketPortalImage(database:SqlDatabase,bindingIds:string[]){if(!bindingIds.length)return '[]';return nativeSupportReadAll<{image:string}>('support_rd_ticket_portal_image_full',[JSON.stringify(bindingIds)],database).then(result=>result.results[0]?.image??null);}
