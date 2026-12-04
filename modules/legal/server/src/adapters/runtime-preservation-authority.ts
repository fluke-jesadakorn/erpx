import {runtimeMutationRepository} from "@erpx/legal-server/adapters/runtime-mutation-authority";
import {requireLegalRetentionDeletion} from "@erpx/legal-server/adapters/retention-execution";
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {validateLegalDestructionSources,type LegalDestructionManifest} from "@erpx/legal-server/public/legal/destruction-sources";
import {createRuntimePreservationAuthority} from "@erpx/legal-server/application/runtime-preservation-authority";
import {nativeLegalReadFirst,LEGAL_RD_RUNTIME_PRESERVATION} from './native-legal-read';
export function runtimePreservationAuthority(db:SqlDatabase){return createRuntimePreservationAuthority({...runtimeMutationRepository(db),destruction:async id=>{await requireLegalRetentionDeletion(db,id);return nativeLegalReadFirst<{manifest:string|LegalDestructionManifest;item_id:string;company_id:string}>(LEGAL_RD_RUNTIME_PRESERVATION,[id],db);},validate:(itemId,companyId,manifest)=>validateLegalDestructionSources(db,itemId,companyId,manifest)});}
