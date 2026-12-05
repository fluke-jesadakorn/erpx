import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeManufacturingReadFirst,MANUFACTURING_RD_ATTACHMENT_ORDER_DESCRIPTOR_ALIASED} from "./native-manufacturing-read";
const descriptors:Record<string,{kind:string;readPermission:string;writePermission:string}>={"production_run": {"kind": MANUFACTURING_RD_ATTACHMENT_ORDER_DESCRIPTOR_ALIASED, "readPermission": "records.read", "writePermission": "records.write"}};
export function policyManufacturingFacts(db:SqlDatabase){return {readDescriptor:(facts:{targetId:string;companyId:string;targetType:string;})=>{const descriptor=descriptors[facts.targetType];if(!descriptor)return Promise.resolve(null);return nativeManufacturingReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(descriptor.kind,{id:facts.targetId,companyId:facts.companyId},db);}};}
