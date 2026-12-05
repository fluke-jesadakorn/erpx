import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeProcurementLockStatement,PROCUREMENT_LOCK_COMMERCE_SOURCE_READ} from './native-procurement-read';
/** This owner-local segment follows Commerce's native source leases and
 * precedes all shared references and the first Company advisory SELECT. The
 * synchronous Commerce lock chain prepares the owner contract entry directly. */
export function procurementCommerceSourceReadLocks(database:SqlDatabase){return [nativeProcurementLockStatement(database,PROCUREMENT_LOCK_COMMERCE_SOURCE_READ)];}
