import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeMaintenanceLockEffect} from "./native-maintenance-plan";
export function maintenancePurchaseSourceReadLocks(database:SqlDatabase){return [nativeMaintenanceLockEffect(database,"maintenance_lk_purchase_sources",[])];}
