import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeFirst } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_PLATFORM_ASSIGNMENT_SHARE, PC_SESSION_LOCAL_SHARE, planIdentityControlRead } from "./native-control-read-plan";
export function workLayoutAuthorityFacts(db:SqlDatabase){return {currentSession:async (session:string,user:string)=>executeNativeFirst(db, await planIdentityControlRead(PC_SESSION_LOCAL_SHARE, [session, user])),currentPlatform:async (assignment:string,user:string,role:string,now:number,now2:number)=>executeNativeFirst(db, await planIdentityControlRead(PC_PLATFORM_ASSIGNMENT_SHARE, [assignment, user, role, now, now2]))};}
