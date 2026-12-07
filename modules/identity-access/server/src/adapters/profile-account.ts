import "server-only";
import {runtimeEnv} from "../../../../../platform/runtime/server/src/public/runtime";
import {planIdentityStatement,PC_PROFILE_ACCOUNT_USER} from './native-control-read-plan';
export async function memberProfileAccount(userId:string){return planIdentityStatement((await runtimeEnv()).CONTROL_DB,PC_PROFILE_ACCOUNT_USER,[userId]).first<{id:string;name:string}>();}
