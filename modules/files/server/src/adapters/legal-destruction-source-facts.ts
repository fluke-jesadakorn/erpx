import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeFilesRead,nativeFilesReadAll} from "./native-files-command";
/** Executes within the caller's preservation transaction and retains exact ledger ordering. */
export function legalDestructionSourceFacts(db:SqlDatabase){return {
canonicalSource:(facts:{id:string;companyId:string;itemId:string;})=>nativeFilesRead<{id:string;object_key:string;checksum_sha256:string;source_state:string;legal_hold:number}>('RD_FILES_LEGAL_CANONICAL_SOURCE',[facts.id,facts.companyId,facts.itemId],db,facts.companyId),
storedLedger:(facts:{id:string;})=>nativeFilesReadAll<{id:string;object_key:string;bytes:number;variant:string}>('RD_FILES_LEGAL_STORED_LEDGER',[facts.id],db),
lockedSource:(facts:{id:string;companyId:string;itemId:string;})=>nativeFilesRead<{object_key:string;checksum_sha256:string;source_state:string;legal_hold:number}>('RD_FILES_LEGAL_LOCKED_SOURCE',[facts.id,facts.companyId,facts.itemId],db,facts.companyId),
linkCurrent:(facts:{linkId:string;id:string;companyId:string;itemId:string;})=>nativeFilesRead<Record<string,unknown>>('RD_FILES_LEGAL_LINK_CURRENT',[facts.linkId,facts.id,facts.companyId,facts.itemId],db,facts.companyId),
sourceShared:(facts:{id:string;itemId:string;companyId:string;id2:string;itemId2:string;id3:string;itemId3:string;id4:string;})=>nativeFilesRead<Record<string,unknown>>('RD_FILES_LEGAL_SOURCE_SHARED',[facts.id,facts.itemId,facts.companyId,facts.id2,facts.itemId2,facts.id3,facts.itemId3,facts.id4],db,facts.companyId),
retainedLedger:(facts:{id:string;})=>nativeFilesReadAll<{id:string;object_key:string;bytes:number;variant:string}>('RD_FILES_LEGAL_RETAINED_LEDGER',[facts.id],db),
objectShared:(facts:{objectKey:string;id:string;})=>nativeFilesRead<Record<string,unknown>>('RD_FILES_LEGAL_OBJECT_SHARED',[facts.objectKey,facts.id],db)
};}
