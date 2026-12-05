import 'server-only';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import {nativeCommerceGuard,RD_GUARD_RETURN_INVOICE_UNREJECTED} from "./native-commerce-read";
export function withholdingCreditGuard(db: SqlDatabase, actor: WorkContext, key: string, invoiceId: string) { return nativeCommerceGuard(db, key, `credit-${invoiceId}`, RD_GUARD_RETURN_INVOICE_UNREJECTED, [invoiceId]); }
