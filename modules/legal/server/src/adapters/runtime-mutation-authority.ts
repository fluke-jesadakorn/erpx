import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {runtimePreservationFileSources} from '@erpx/files-server/public/runtime-preservation-sources';
import {createRuntimeMutationAuthority} from '@erpx/legal-server/application/runtime-preservation-authority';
import {runNativeLegalLock,LEGAL_LOCK_FILES_ADVISORY} from './native-legal-lock';
import {nativeLegalReadFirst,LEGAL_RD_RUNTIME_MUTATION_HELD} from './native-legal-read';
/** Read ports for ordinary storage mutations; no destruction command dependency. */
export function runtimeMutationRepository(db:SqlDatabase){const files=runtimePreservationFileSources(db);return {lock:()=>runNativeLegalLock(db, LEGAL_LOCK_FILES_ADVISORY),pendingOwner:files.pendingOwner,held:async (key:string)=>!!await nativeLegalReadFirst(LEGAL_RD_RUNTIME_MUTATION_HELD,[key,key,key,key,key],db)};}
export function runtimeMutationAuthority(db:SqlDatabase){return createRuntimeMutationAuthority(runtimeMutationRepository(db));}
