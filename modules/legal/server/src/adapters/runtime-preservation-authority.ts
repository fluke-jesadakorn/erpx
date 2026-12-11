import {runtimeMutationRepository} from "@erpx/legal-server/adapters/runtime-mutation-authority";
import {requireLegalRetentionDeletion} from "@erpx/legal-server/adapters/retention-execution";
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {execFile} from "node:child_process";
import {isAbsolute} from "node:path";
import {promisify} from "node:util";
import {runtimeResourcePath} from "@erpx/platform-runtime-server/public/runtime/resources";
import {createRuntimePreservationAuthority} from "@erpx/legal-server/application/runtime-preservation-authority";
import type {LegalDestructionManifest} from "@erpx/legal-server/application/retention";
import {nativeLegalReadFirst,LEGAL_RD_RUNTIME_PRESERVATION} from './native-legal-read';
const execDispatch=promisify(execFile);
/** Native `legal-destruction-dispatch` validate (`legal_rd_runtime_preservation`): the Rust serializable unit re-reads the destruction row, takes the retention lease, fences sources and asserts keys against the stored manifest. No TypeScript SQL fallback. Mirrors the `pdf-validation` execFile precedent. */
async function legalDestructionDispatchValidate(company:string,destruction:string,keys:string[]){
 if(!company||company.length>200||!destruction||destruction.length>200||keys.length>10000)throw new Error("LEGAL_DESTRUCTION_NOT_AUTHORIZED");
 const bin=process.env.ERPX_LEGAL_DESTRUCTION_DISPATCH_BIN??runtimeResourcePath("bin/erpx-server"),config=process.env.ERPX_LEGAL_DESTRUCTION_RUNTIME_CONFIG;
 if(!isAbsolute(bin)||!config||!isAbsolute(config))throw new Error("LEGAL_DESTRUCTION_DISPATCH_UNAVAILABLE");
 let stdout:string;
 try{({stdout}=await execDispatch(bin,["legal-destruction-dispatch","--once","--runtime-config",config,"--kind","legal_rd_runtime_preservation","--company",company,"--item","","--destruction",destruction,"--keys",keys.join(",")],{timeout:30000,maxBuffer:1024*1024}));}
 catch(error){const code=String((error as {stderr?:unknown})?.stderr??"").trim().split(/\s+/).pop();throw new Error(code&&/^[A-Z][A-Z0-9_]+$/.test(code)?code:"LEGAL_DESTRUCTION_DISPATCH_FAILED");}
 let value:{holdings?:{result?:{validated?:unknown}}[]};
 try{value=JSON.parse(stdout);}catch{throw new Error("LEGAL_DESTRUCTION_DISPATCH_FAILED");}
 if(value.holdings?.[0]?.result?.validated!==true)throw new Error("LEGAL_DESTRUCTION_DISPATCH_FAILED");
}
export function runtimePreservationAuthority(db:SqlDatabase){return createRuntimePreservationAuthority({...runtimeMutationRepository(db),destruction:async id=>{await requireLegalRetentionDeletion(db,id);return nativeLegalReadFirst<{manifest:string|LegalDestructionManifest;item_id:string;company_id:string}>(LEGAL_RD_RUNTIME_PRESERVATION,[id],db);},validate:(companyId,destructionId,keys)=>legalDestructionDispatchValidate(companyId,destructionId,keys)});}
