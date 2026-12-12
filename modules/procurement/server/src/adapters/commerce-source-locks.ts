import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeProcurementLockStatement} from './native-procurement-read';
/** This owner-local segment follows Commerce's native source leases and
 * precedes all shared references and the first Company advisory SELECT. The
 * synchronous Commerce lock chain prepares the owner contract entry directly. */
export function procurementCommerceSourceReadLocks(database:SqlDatabase){return [nativeProcurementLockStatement(database,'procurement_lock_commerce_source_read')];}
