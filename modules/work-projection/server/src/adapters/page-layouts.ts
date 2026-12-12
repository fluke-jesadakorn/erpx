import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { nativeOwnerWrite } from "./native-owner-write";
import { nativeWorkAll, nativeWorkFirst, nativeWorkLock, WP_LOCK_PAGE_LAYOUT, WP_RD_PAGE_LAYOUT, WP_RD_PAGE_LAYOUT_RECEIPT } from "./native-work-plan";
import "server-only";
import { createHash } from "node:crypto";
import {
  currentSession,
  publicScope,
  requirePlatformContext,
  requireWorkContext,
} from "@erpx/identity-access-server/public/authorization";
import { holdingResources, runtimeEnv } from "../../../../../platform/runtime/server/src/public/runtime";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { navigationContext } from "@erpx/work-projection-server/public/navigation-context";
import { companyAuthority } from "@erpx/operations-server/public/staff-policy";
import {workContextGuards} from '@erpx/workflow-server/public/command-guards';
import { iamMutationGuards } from "@erpx/identity-access-server/public/iam-store";
import { workspaceBase } from "@erpx/work-projection-ui/lib/workspace";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { serviceCommandBody } from "@erpx/support-server/public/service-http";

import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {workLayoutAuthorityFacts} from "@erpx/identity-access-server/public/work-ui-layout-authority";
import {workLayoutClearAssertions} from "@erpx/workflow-server/public/work-ui-layout-effects";
import {createPageLayoutService,type PageLayoutUnit} from "@erpx/work-projection-server/application/page-layouts";
const keyOf=(...parts:(string|number)[])=>parts.join(":");
function unit(db:SqlDatabase):PageLayoutUnit<SqlStatement>{return {companyAuthority:actor=>companyAuthority(db,actor),layouts:async(company,page,user,base)=>(await nativeWorkAll<{owner_id:string;layout_json:string|null;version:number}>(WP_RD_PAGE_LAYOUT,[company,page,user,base,"organization","*"],db,company)).results,lock:async scope=>{await db.batch(await nativeWorkLock(WP_LOCK_PAGE_LAYOUT,[scope],db));},workGuards:(actor,key)=>workContextGuards(db,actor,key),iamGuards:(actor,key)=>iamMutationGuards(db,actor,key),clearAssertions:(key:string,companyId:string)=>workLayoutClearAssertions(db,key,companyId),batch:effects=>db.batch(effects),...workLayoutAuthorityFacts(db),receipt:key=>nativeWorkFirst<{request_hash:string;result_json:string}>(WP_RD_PAGE_LAYOUT_RECEIPT,[key],db),save:async(company,owner,base,page,value,version,now)=>nativeOwnerWrite('wp_page_layout_save',[company,owner,base,page,value,version,now],`wp-layout:${keyOf(company,page,owner,base,version)}`,{companyId:company,now}),saveReceipt:async(key,hash,result,user,company,base,page,action,now)=>nativeOwnerWrite('wp_page_layout_receipt_save',[key,hash,result,user,company,base,page,action,now],`wp-layout-receipt:${key}`,{companyId:company,now})};}
export async function pageLayoutRequest(request:Request,pageKey:string,holdingSlug?:string,account=false){let db:PostgresDatabase;const service=createPageLayoutService({error:(status,code,message)=>new ApiError(status,code,message),now:Date.now,hash:value=>createHash("sha256").update(value).digest("hex"),currentSession,requireWorkContext,requirePlatformContext,openUnit:async work=>{db=(work?(await holdingResources(work.holdingId)).write:(await runtimeEnv()).CONTROL_DB) as PostgresDatabase;},unit:()=>unit(db),navigation:navigationContext,base:actor=>workspaceBase(publicScope(actor)),transaction:action=>db.transaction(tx=>action(unit(tx)))});try{return Response.json(canonicalDestinationLinks({data:await service(request.method,()=>serviceCommandBody(request),pageKey,holdingSlug,account)}),{headers:{"Cache-Control":"private, no-store"}});}catch(error){return errorResponse(error);}}
