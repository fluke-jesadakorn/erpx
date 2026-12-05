import "server-only";

import { createHash,randomUUID } from "node:crypto";
import { join } from "node:path";
import type { RuntimeEnv } from "@erpx/platform-runtime-server/public/runtime/env";
import type { FileStore } from "@erpx/platform-runtime-server/public/runtime/types";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { LocalFileStore } from "@erpx/platform-runtime-server/public/runtime/filesystem";
import { MinioFileStore } from "@erpx/platform-runtime-server/public/runtime/minio";
import { attachmentUploadsFrozen } from "@erpx/files-server/public/attachments/feature";
import { detectedAttachmentMediaType } from "@erpx/files-server/public/attachments/preview";
import { scanAttachmentBytes } from "@erpx/files-server/public/attachments/scanner";

export function billingEvidenceStore(env: RuntimeEnv): FileStore {
  const local = new LocalFileStore(join(env.ERPX_DATA_DIR, "files", "platform-billing"));
  return process.env.ERPX_MINIO_ENDPOINT && process.env.ERPX_MINIO_BUCKET
    ? new MinioFileStore(process.env.ERPX_MINIO_BUCKET, `environments/${env.ERPX_ENVIRONMENT}/platform-billing`, process.env.ERPX_MINIO_ENDPOINT, process.env.ERPX_MINIO_ACCESS_KEY ?? "", process.env.ERPX_MINIO_SECRET_KEY ?? "", process.env.ERPX_MINIO_REGION ?? "us-east-1", undefined, local)
    : local;
}

import {createBillingEvidence,type BillingEvidenceRepository} from '@erpx/billing-server/application/evidence';
import {nativeBillingOwnerQuery,nativeBillingOwnerBind} from '@erpx/billing-server/adapters/native-billing-owner-write';
import type {BillingEvidenceSource,BillingScanJob} from '@erpx/billing-server/domain/evidence';
export {billingEvidenceReconciliationReady} from '@erpx/billing-server/domain/evidence';
function nativeEvidence(env:RuntimeEnv){const db=env.CONTROL_DB as PostgresDatabase,store=billingEvidenceStore(env),scannerEnvironment={...process.env,ERPX_ATTACHMENTS_V2:'true'};const repository:BillingEvidenceRepository={
readinessCounts:async()=>(await nativeBillingOwnerQuery(db.pool,'billing_rd_evidence_readiness_counts',[])).rows[0],
latestFinalReconciliation:async()=>(await nativeBillingOwnerQuery(db.pool,'billing_rd_evidence_latest_final_reconciliation',[])).rows[0],
sources:async()=>(await nativeBillingOwnerQuery(db.pool,'billing_rd_evidence_sources',[])).rows as BillingEvidenceSource[],
sourceLedger:async row=>(await nativeBillingOwnerQuery(db.pool,'billing_rd_evidence_source_ledger',[row.id,row.holding_id,row.object_key])).rows[0],
storedTotals:async()=>(await nativeBillingOwnerQuery(db.pool,'billing_rd_evidence_stored_totals',[])).rows[0],
pendingScans:async()=>(await nativeBillingOwnerQuery(db.pool,'billing_rd_evidence_pending_scans',[])).rows[0],
recordReconciliation:({id,input,uploadFrozen,ready,report,pending,now})=>nativeBillingOwnerQuery(db.pool, 'reconciliation_run', [id,input.mode,uploadFrozen,input.verifyChecksums,input.scanner.engine,input.scanner.definitionUpdatedAt,ready,JSON.stringify({scanPending:pending,...report}),now]),
claimScan:async(now,lease)=>(await nativeBillingOwnerQuery(db.pool, 'scan_claim', [now,now+60_000,lease])).rows[0],
scanSource:async id=>(await nativeBillingOwnerQuery(db.pool, 'scan_source', [id])).rows[0] as BillingEvidenceSource | undefined,
markScanning:id=>nativeBillingOwnerQuery(db.pool, 'scan_mark_scanning', [id]),
completeScan:({job,source,lease,result,detected,completed,eventId})=>db.transaction(async tx=>tx.batch(await Promise.all(result.clean?[
  nativeBillingOwnerBind(tx,'scan_clean_attempt',[result.engine,result.definitionUpdatedAt,completed,job.id,lease]),
  nativeBillingOwnerBind(tx,'scan_clean_evidence',[detected,completed,result.definitionUpdatedAt,source.id]),
  nativeBillingOwnerBind(tx,'scan_clean_event',[eventId,source.id,source.holding_id,JSON.stringify({engine:result.engine,definitionUpdatedAt:result.definitionUpdatedAt}),completed])
]:[
  nativeBillingOwnerBind(tx,'scan_infected_attempt',[result.engine,result.signature,result.definitionUpdatedAt,completed,job.id,lease]),
  nativeBillingOwnerBind(tx,'scan_infected_evidence',[detected,completed,result.definitionUpdatedAt,source.id]),
  nativeBillingOwnerBind(tx,'scan_infected_event',[eventId,source.id,source.holding_id,JSON.stringify({signature:result.signature,engine:result.engine}),completed])
]))),
retryScan:({job,source,lease,code,completed,eventId,retryId,retryAt})=>db.transaction(async tx=>{const statements=await Promise.all([
  nativeBillingOwnerBind(tx,'scan_error_attempt',[code,completed,job.id,lease]),
  nativeBillingOwnerBind(tx,'scan_error_evidence',[source.id]),
  nativeBillingOwnerBind(tx,'scan_error_event',[eventId,source.id,source.holding_id,JSON.stringify({attempt:Number(job.attempt),code}),completed])
]);if(retryId)statements.push(await nativeBillingOwnerBind(tx,'scan_retry_attempt',[retryId,source.id,Number(job.attempt)+1,retryAt]));return tx.batch(statements);})
};return createBillingEvidence({repository,uploadsFrozen:attachmentUploadsFrozen,now:Date.now,id:randomUUID,objectHead:key=>store.head(key),objectBytes:async key=>{const object=await store.get(key);return object?new Uint8Array(await object.arrayBuffer()):null},listObjects:cursor=>store.list({cursor,limit:1000}),hash:bytes=>createHash('sha256').update(bytes).digest('hex'),detect:detectedAttachmentMediaType,scan:bytes=>scanAttachmentBytes(bytes,scannerEnvironment)})}
export const billingEvidenceReadiness=(env:RuntimeEnv)=>nativeEvidence(env).billingEvidenceReadiness();
export const reconcileBillingEvidenceStorage=(env:RuntimeEnv,options:{verifyChecksums?:boolean}={})=>nativeEvidence(env).reconcileBillingEvidenceStorage(options);
export const recordBillingEvidenceReconciliation=(env:RuntimeEnv,input:Parameters<ReturnType<typeof createBillingEvidence>['recordBillingEvidenceReconciliation']>[0])=>nativeEvidence(env).recordBillingEvidenceReconciliation(input);
export const drainBillingEvidenceScans=(env:RuntimeEnv,limit=25,options:{offlineMigration?:boolean}={})=>nativeEvidence(env).drainBillingEvidenceScans(limit,options);
