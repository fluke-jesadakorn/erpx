import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {runtimeMinioPreservationSources} from '@erpx/files-server/public/runtime-minio-preservation-sources';
import {runNativeLegalLock,LEGAL_LOCK_FILES_ADVISORY} from './native-legal-lock';
import {nativeLegalReadFirst,LEGAL_RD_RUNTIME_MINIO_HELD} from './native-legal-read';
/** The original remote-store hold reads stay on their supplied transaction. */
export function runtimeMinioMutationAuthority(db:SqlDatabase){const files=runtimeMinioPreservationSources(db);return {lock:()=>runNativeLegalLock(db, LEGAL_LOCK_FILES_ADVISORY),preservationReady:files.ready,pendingOwner:files.pendingOwner,held:(key:string)=>nativeLegalReadFirst(LEGAL_RD_RUNTIME_MINIO_HELD,[key,key],db)};}
