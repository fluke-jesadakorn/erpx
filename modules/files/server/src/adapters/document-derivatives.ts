import type {SqlDatabase,SqlStatement,FileStore} from '@erpx/platform-runtime-server/public/runtime/types';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {BusinessRuleError} from '@erpx/platform-shared-server/index';
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from '@erpx/workflow-server/public/commands';
import {nativeFilesCommandCommit} from './native-files-commit';
import {expenseAiSource,expenseAiAllowed} from '@erpx/people-payroll-server/public/expense-ai-source';
import {expenseAuthoritySnapshot} from '@erpx/people-payroll-server/public/expense-routing';
import {documentPageExpensePaymentSource} from '@erpx/people-payroll-server/public/document-page-payment-source';
import {documentPageStorageLimitSql} from '@erpx/manage-erpx-server/public/document-page-storage-limit';
import {sha256} from '@erpx/platform-runtime-server/public/crypto';
import {attachmentUploadsFrozen,attachmentsV2ReadOnly} from '@erpx/files-server/public/attachments/feature';
import {createDocumentDerivativeApplication,type DocumentDerivativeRepository} from '@erpx/files-server/application/document-derivatives';
import type {DocumentPageInput,DocumentPageSource} from '@erpx/files-server/domain/document-derivatives';
import { nativeDocumentDerivativeStatements } from '@erpx/collaboration-server/public/native/native-document-derivatives';
import {ATTACHMENT_STAR_ID_HEAD_SQL} from './read-tail-r44-source-sql';
import {SUM_BYTES_ATTACHMENT_HEAD_SQL} from './read-tail-r49-source-sql';
export async function saveDocumentPage(db:SqlDatabase,files:FileStore,actor:WorkContext,attachmentId:string,input:DocumentPageInput,key:string){
 const native=nativeDocumentDerivativeStatements(db,actor.userId);
 const repository:DocumentDerivativeRepository<SqlStatement>={attachment:(id,company)=>db.prepare(`${ATTACHMENT_STAR_ID_HEAD_SQL} AND company_id=? AND revoked_at IS NULL AND source_state='available' AND owner_type IN ('expense_claim','expense_payment')`).bind(id,company).first<DocumentPageSource>(),paymentExpense:(id,company)=>documentPageExpensePaymentSource(db,id,company),existing:(id,page,checksum)=>db.prepare('SELECT id,checksum_sha256 FROM attachment_derivatives WHERE attachment_id=? AND page_number=? AND original_checksum=?').bind(id,page,checksum).first<{id:string;checksum_sha256:string}>(),pageCountGuard:(key,id,checksum,pages)=>assertion(db,key,'page-count','NOT EXISTS(SELECT 1 FROM attachment_documents WHERE attachment_id=? AND (original_checksum!=? OR page_count!=?))',[id,checksum,pages]),storageGuard:(key,company,bytes)=>assertion(db,key,'page-storage',`COALESCE((${SUM_BYTES_ATTACHMENT_HEAD_SQL}storage_ledger WHERE company_id=? AND state IN ('reserved','stored')),0)+COALESCE((SELECT SUM(declared_bytes) FROM upload_intents WHERE company_id=? AND status='pending' AND expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint),0)+?<=${documentPageStorageLimitSql}`,[company,company,bytes,company]),document:(id,company,checksum,pages,now)=>native.document(id,company,checksum,pages,now),derivative:(id,attachment,company,page,key,checksum,original,bytes,user,now)=>native.derivative(id,attachment,company,page,key,checksum,original,bytes,user,now),storage:(id,company,attachment,key,bytes,now)=>native.storage(id,company,attachment,key,bytes,now)};
 try{return await createDocumentDerivativeApplication<SqlStatement>({repository,clock:{now:Date.now},identifiers:{next:()=>crypto.randomUUID()},commands:{replay:(...args)=>replayCommand(db,...args),commit:(...args)=>nativeFilesCommandCommit(db,...args)},readOnly:attachmentsV2ReadOnly,uploadsFrozen:attachmentUploadsFrozen,authority:id=>expenseAuthoritySnapshot(db,id),source:(...args)=>expenseAiSource(db,...args),allowed:(...args)=>expenseAiAllowed(db,...args),digest:sha256,put:async(key,bytes,checksum)=>{await files.put(key,bytes,{httpMetadata:{contentType:'image/jpeg'},customMetadata:{sha256:checksum}});},remove:async key=>{await files.delete(key);}}).saveDocumentPage(actor,attachmentId,input,key);}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}
}
