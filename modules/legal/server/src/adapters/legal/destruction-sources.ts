import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {legalDestructionSourceFacts} from "@erpx/files-server/public/legal-destruction-source-facts";
import type {DestructionDocument,DestructionUpload,LegalDestructionManifest} from "@erpx/legal-server/domain/destruction-sources";
import {createLegalDestructionApplication} from "@erpx/legal-server/application/destruction-sources";
import { legalDestructionStatements } from '@erpx/collaboration-server/public/native/native-legal-destruction-events';
import {legalDisposedGuardSql} from '../legal-read-tail-r39-sources';
import {legalItemKeyHeadSql} from '../legal-read-tail-r54-sources';
import {legalExternalUploadShareJoinHead} from '../legal-read-tail-r44-sources';
import {legalCleanDocumentGuardHead} from '../legal-read-tail-r49-sources';
import {nativeLegalReadAll,nativeLegalReadFirst,LEGAL_RD_DESTRUCTION_DOCUMENTS,LEGAL_RD_DESTRUCTION_UPLOADS,LEGAL_RD_DESTRUCTION_DOCUMENT_CURRENT,LEGAL_RD_DESTRUCTION_UPLOAD_CURRENT} from '../native-legal-read';
export type {LegalDestructionManifest} from "@erpx/legal-server/domain/destruction-sources";
function application(db:SqlDatabase){const files=legalDestructionSourceFacts(db),native=legalDestructionStatements(db);return createLegalDestructionApplication({clock:{now:()=>Date.now()},repository:{
documents:(facts:{itemId:string;})=>nativeLegalReadAll<DestructionDocument>(LEGAL_RD_DESTRUCTION_DOCUMENTS,[facts.itemId],db),
uploads:(facts:{itemId:string;})=>nativeLegalReadAll<DestructionUpload>(LEGAL_RD_DESTRUCTION_UPLOADS,[facts.itemId],db),
canonicalSource:facts=>files.canonicalSource(facts),
storedLedger:facts=>files.storedLedger(facts),
documentCurrent:(facts:{id:string;itemId:string;checksum:string;object_key:string | null;})=>nativeLegalReadFirst(LEGAL_RD_DESTRUCTION_DOCUMENT_CURRENT,[facts.id,facts.itemId,facts.checksum,facts.object_key],db),
uploadCurrent:(facts:{id:string;itemId:string;checksum:string;object_key:string;})=>nativeLegalReadFirst(LEGAL_RD_DESTRUCTION_UPLOAD_CURRENT,[facts.id,facts.itemId,facts.checksum,facts.object_key],db),
lockedSource:facts=>files.lockedSource(facts),
linkCurrent:facts=>files.linkCurrent(facts),
sourceShared:facts=>files.sourceShared(facts),
retainedLedger:facts=>files.retainedLedger(facts),
objectShared:facts=>files.objectShared(facts),
retireSource:async facts=>{await (await native.retireSource(facts)).run();},
retireLedger:async facts=>{await (await native.retireLedger(facts)).run();},
recordRetirement:async facts=>{await (await native.recordRetirement(facts)).run();}
}});}
export function legalDestructionManifest(db:SqlDatabase,itemId:string,companyId:string){return application(db).legalDestructionManifest(itemId,companyId);}
export function validateLegalDestructionSources(db:SqlDatabase,itemId:string,companyId:string,manifest:LegalDestructionManifest){return application(db).validateLegalDestructionSources(itemId,companyId,manifest);}
export function sealLegalDestructionSources(db:SqlDatabase,companyId:string,destructionId:string,manifest:LegalDestructionManifest){return application(db).sealLegalDestructionSources(companyId,destructionId,manifest);}
