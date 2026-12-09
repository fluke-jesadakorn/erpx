import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {commerceAttachmentFinanceSourceLocks,commerceAttachmentFinanceSourceImage} from '@erpx/finance-server/public/commerce-attachment-sources';
import {commerceAttachmentStockSourceLocks,commerceAttachmentStockSourceImage} from '@erpx/inventory-server/public/commerce-attachment-sources';
import {commerceAttachmentPosSourceLocks,commerceAttachmentPosSourceImage} from '@erpx/pos-server/public/commerce-attachment-sources';
import { nativeCommerceReadFirst, RD_ATTACHMENT_PRODUCT_IMAGE, RD_ATTACHMENT_SOURCE_IMAGE_PURCHASE, RD_ATTACHMENT_SOURCE_IMAGE_ORDER, RD_ATTACHMENT_SOURCE_IMAGE_DELIVERY, RD_ATTACHMENT_SOURCE_IMAGE_FULFILLMENT, RD_ATTACHMENT_SOURCE_IMAGE_RETURN } from './native-commerce-read';
import { COMMERCE_LOCK_ATTACHMENT_SOURCES, nativeCommerceLockContract } from './native-commerce-lock';
const targets=['purchase_order','purchase_receipt','commerce_order','commerce_order_delivery','commerce_fulfillment','commerce_return','product'] as const;
export type CommerceAttachmentReadTarget=typeof targets[number];
export function isCommerceAttachmentReadTarget(target:string):target is CommerceAttachmentReadTarget{return (targets as readonly string[]).includes(target);}
/** Query-free source leases, never a Company advisory/data observation. */
export function commerceAttachmentReadSourceLocks(database:SqlDatabase){return [...nativeCommerceLockContract(COMMERCE_LOCK_ATTACHMENT_SOURCES,database),...commerceAttachmentFinanceSourceLocks(database),commerceAttachmentStockSourceLocks(database),commerceAttachmentPosSourceLocks(database)];}
type Native={image:string;order_id:string;party_id:string;invoice_ids:string[];journal_ids:(string|null)[];order_line_ids:string[];fulfillment_line_ids:string[];lot_ids:string[]};
/** Aliases select their actual original physical owner, not a claimed source
 * label. Every original kind/Company/record decision remains in the full policy. */
export async function commerceAttachmentReadSourceImage(database:SqlDatabase,companyId:string,target:CommerceAttachmentReadTarget,id:string):Promise<string|null>{
 if(target==='product'){
  const product=await nativeCommerceReadFirst<string>(RD_ATTACHMENT_PRODUCT_IMAGE,[id,companyId],database);
  return product?JSON.stringify([product,await commerceAttachmentPosSourceImage(database,companyId,id)]):null;
 }
 const kind=target==='purchase_order'||target==='purchase_receipt'?RD_ATTACHMENT_SOURCE_IMAGE_PURCHASE:target==='commerce_order'?RD_ATTACHMENT_SOURCE_IMAGE_ORDER:target==='commerce_order_delivery'?RD_ATTACHMENT_SOURCE_IMAGE_DELIVERY:target==='commerce_fulfillment'?RD_ATTACHMENT_SOURCE_IMAGE_FULFILLMENT:RD_ATTACHMENT_SOURCE_IMAGE_RETURN;
 const source=await nativeCommerceReadFirst<Native>(kind,[id,companyId],database);
 if(!source)return null;
 return JSON.stringify([source.image,await commerceAttachmentFinanceSourceImage(database,{companyId,partyIds:[source.party_id],invoiceIds:source.invoice_ids,journalIds:source.journal_ids.filter((value):value is string=>!!value)}),await commerceAttachmentStockSourceImage(database,{companyId,orderLineIds:source.order_line_ids,fulfillmentLineIds:source.fulfillment_line_ids,lotIds:source.lot_ids})]);
}
