import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import { nativeCommerceGuard, nativeCommerceReadFirst, RD_GUARD_RETURN_VERSION, RD_RETURN_VERSION_BY_COMPANY } from "./native-commerce-read";
/** Tax register source reads and guards use the caller's existing connection. */
export function financeTaxSourceVersion(db:SqlDatabase){return {
 read:(id:string,companyId:string)=>nativeCommerceReadFirst<{version:number}>(RD_RETURN_VERSION_BY_COMPANY,[id,companyId],db),
 guard:(key:string,label:string,id:string,companyId:string,version:number)=>nativeCommerceGuard(db,key,label,RD_GUARD_RETURN_VERSION,[id,companyId,version]),
};}
