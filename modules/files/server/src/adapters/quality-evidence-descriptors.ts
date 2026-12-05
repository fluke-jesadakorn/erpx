import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import { holdingResources } from '@erpx/platform-runtime-server/public/native/runtime';
import { nativeFilesReadAll } from './native-files-command';
type Row=Record<string,string|number|null>;
export function qualityEvidenceDescriptors(write:SqlDatabase,actor:WorkContext,id:string){return nativeFilesReadAll<Row>('RD_FILES_QUALITY_EVIDENCE_DESCRIPTORS',[id],write,actor.companyId);}

export async function qualityEvidenceForActor(actor:WorkContext,id:string){const {write}=await holdingResources(actor.holdingId);return qualityEvidenceDescriptors(write,actor,id);}
