import {nativeFinanceReadScalarFirst,FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE} from './native-finance-read';
import {nativeFinanceLockEffect,FINANCE_LOCK_PARTIES_SRE} from './native-finance-lock';
import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
/** Actual reviewed CRM FK only; the CRM owner retains its complete original
 * record policy. No Finance management capability or collection is exposed. */
export function crmAttachmentCustomerSourceLocks(database:SqlDatabase){return nativeFinanceLockEffect(FINANCE_LOCK_PARTIES_SRE,[],database);}
export function crmAttachmentCustomerSourceImage(database:SqlDatabase,companyId:string,id:string){return nativeFinanceReadScalarFirst<string>(FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE,[id,companyId],database,'image');}
