import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {runtimeMinioPreservationSources} from '@erpx/files-server/public/runtime-minio-preservation-sources';
import {runNativeLegalLock,LEGAL_LOCK_FILES_ADVISORY} from './native-legal-lock';
import {legalFilePreservationHoldTargetHead} from './legal-read-tail-r44-sources';
/** The original remote-store hold reads stay on their supplied transaction. */
export function runtimeMinioMutationAuthority(db:SqlDatabase){const files=runtimeMinioPreservationSources(db);return {lock:()=>runNativeLegalLock(db, LEGAL_LOCK_FILES_ADVISORY),preservationReady:files.ready,pendingOwner:files.pendingOwner,held:(key:string)=>db.prepare(`${legalFilePreservationHoldTargetHead('1','t','h','!=')} AND (p.object_key=? OR (p.source_type='attachment' AND ${files.preservedDerivativeObject}))`).bind(key,key).first()};}
