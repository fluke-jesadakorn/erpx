import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFinanceReadFirst,FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE} from './native-finance-read';
import {nativeFinanceLockEffect,FINANCE_LOCK_INVENTORY_ATTACHMENT_SRE} from './native-finance-lock';
/** Exact posted-FK observations for Inventory private evidence. This reader
 * neither interprets caller source labels nor grants any Finance operation. */
export function inventoryAttachmentFinanceSourceLocks(database:SqlDatabase){return nativeFinanceLockEffect(FINANCE_LOCK_INVENTORY_ATTACHMENT_SRE,[],database);}
export function inventoryAttachmentFinanceSourceImage(database:SqlDatabase,companyId:string,journalIds:readonly string[]){return nativeFinanceReadFirst<string>(FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE,[companyId,JSON.stringify(journalIds)],database);}
