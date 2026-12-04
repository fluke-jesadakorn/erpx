import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFilesRead} from './native-files-command';
export function inventoryTransitSources(db:SqlDatabase){return {async attachmentTarget(value:string,companyId:string){return nativeFilesRead<{target_type:string}>('RD_FILES_SET_TARGET_TYPE',[value,companyId],db,companyId);}};}
