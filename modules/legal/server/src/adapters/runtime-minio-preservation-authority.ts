import {runtimeMinioMutationAuthority} from "@erpx/legal-server/adapters/runtime-minio-mutation-authority";
import {requireLegalRetentionDeletion} from "@erpx/legal-server/adapters/retention-execution";
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeLegalReadFirst,LEGAL_RD_RUNTIME_MINIO_PRESERVATION} from './native-legal-read';
/** Original remote-store authority; all facts join the supplied preservation transaction. */
export function runtimeMinioPreservationAuthority(db:SqlDatabase){return {...runtimeMinioMutationAuthority(db),destruction:async(id:string)=>{await requireLegalRetentionDeletion(db,id);return nativeLegalReadFirst<{manifest:string}>(LEGAL_RD_RUNTIME_MINIO_PRESERVATION,[id],db);}};}
