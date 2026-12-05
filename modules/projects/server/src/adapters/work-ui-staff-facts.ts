import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeProjectReadAll,PROJECTS_RD_PROJECT_MEMBER_ROWS} from './native-projects-read';
/** Single fixed-SQL read of Project member ids, shared by the Work UI, People entrypoint and purchase command consumers. */
export function projectMemberRows(db:SqlDatabase,projectId:string){return nativeProjectReadAll<{user_id:string}>(PROJECTS_RD_PROJECT_MEMBER_ROWS,[projectId],db);}
export function workUiStaffFacts(db:SqlDatabase){return {
async projectMembers(value:string){return projectMemberRows(db,value);}
};}
