import { getRuntime, closeRuntime } from "@erpx/platform-runtime-server/adapters/runtime/env";
import { resourceSlots, registeredResources } from "@erpx/platform-runtime-ui/lib/holding-registry";
import { backfillLegacyAttachments,backfillSpecializedAttachments, reconcileAttachmentStorage } from "@erpx/files-server/public/attachments/migration";
import { buildAttachmentAdjudicationManifest,holdingAttachmentReconciliationReady } from "@erpx/files-server/public/attachments/reconciliation-adjudication";
import { attachmentUploadsFrozen,attachmentsV2Enabled } from "@erpx/files-server/public/attachments/feature";
import { attachmentRuntimeReadiness } from "@erpx/files-server/public/attachments/readiness";
import { drainAttachmentScans } from "@erpx/files-server/public/attachments/service";
import { billingEvidenceReadiness,billingEvidenceReconciliationReady,billingEvidenceStore,reconcileBillingEvidenceStorage } from "@erpx/billing-server/public/billing-attachments";
import { nativeDrainBillingEvidenceScans } from "@erpx/billing-server/adapters/billing-attachments";
import { activeHoldingHosts } from "@erpx/platform-runtime-ui/lib/holding-hosts";
import { holdingBindingsSql } from "../../platform/runtime/server/src/adapters/read-tail-sql";
import { createBillingEvidence, type BillingEvidencePorts, type BillingEvidenceRepository, type ReconciliationInput } from "@erpx/billing-server/application/evidence";
import { nativeBillingOwnerBind, nativeBillingOwnerQuery } from "@erpx/billing-server/adapters/native-billing-owner-write";
import type { BillingEvidenceSource } from "@erpx/billing-server/domain/evidence";
import { detectedAttachmentMediaType } from "@erpx/files-server/public/attachments/preview";
import { scanAttachmentBytes } from "@erpx/files-server/public/attachments/scanner";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { createHash, randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { runtimeSourceFingerprint } from "./source-fingerprint";

type ReconciliationResult={holdingId:string;scanned:number;backfill:Awaited<ReturnType<typeof backfillLegacyAttachments>>;specialized:Awaited<ReturnType<typeof backfillSpecializedAttachments>>;reconciliation:Awaited<ReturnType<typeof reconcileAttachmentStorage>>};
const apply=process.argv.includes("--apply"),verifyChecksums=process.argv.includes("--checksum"),final=process.argv.includes("--final"),scan=process.argv.includes("--scan"),env=getRuntime(),results:ReconciliationResult[]=[];
// The retired adapter wrapper built these ports from the runtime env;
// keep the same owner kinds and store/scanner wiring for the application call.
function recordBillingEvidenceReconciliation(runtimeEnv: Parameters<typeof billingEvidenceStore>[0],input:ReconciliationInput){
  const db=runtimeEnv.CONTROL_DB as PostgresDatabase,store=billingEvidenceStore(runtimeEnv),scannerEnvironment={...process.env,ERPX_ATTACHMENTS_V2:"true"};
  const repository:BillingEvidenceRepository={
    readinessCounts:async()=>(await nativeBillingOwnerQuery(db.pool,"billing_rd_evidence_readiness_counts",[])).rows[0],
    latestFinalReconciliation:async()=>(await nativeBillingOwnerQuery(db.pool,"billing_rd_evidence_latest_final_reconciliation",[])).rows[0],
    sources:async()=>(await nativeBillingOwnerQuery(db.pool,"billing_rd_evidence_sources",[])).rows as BillingEvidenceSource[],
    sourceLedger:async row=>(await nativeBillingOwnerQuery(db.pool,"billing_rd_evidence_source_ledger",[row.id,row.holding_id,row.object_key])).rows[0],
    storedTotals:async()=>(await nativeBillingOwnerQuery(db.pool,"billing_rd_evidence_stored_totals",[])).rows[0],
    pendingScans:async()=>(await nativeBillingOwnerQuery(db.pool,"billing_rd_evidence_pending_scans",[])).rows[0],
    recordReconciliation:({id,input:facts,uploadFrozen,ready,report,pending,now})=>nativeBillingOwnerQuery(db.pool,"reconciliation_run",[id,facts.mode,uploadFrozen,facts.verifyChecksums,facts.scanner.engine,facts.scanner.definitionUpdatedAt,ready,JSON.stringify({scanPending:pending,...report}),now]),
    claimScan:async(now,lease)=>(await nativeBillingOwnerQuery(db.pool,"scan_claim",[now,now+60_000,lease])).rows[0],
    scanSource:async id=>(await nativeBillingOwnerQuery(db.pool,"scan_source",[id])).rows[0] as BillingEvidenceSource|undefined,
    markScanning:id=>nativeBillingOwnerQuery(db.pool,"scan_mark_scanning",[id]),
    completeScan:({job,source,lease,result,detected,completed,eventId})=>db.transaction(async tx=>tx.batch(await Promise.all(result.clean?[
      nativeBillingOwnerBind(tx,"scan_clean_attempt",[result.engine,result.definitionUpdatedAt,completed,job.id,lease]),
      nativeBillingOwnerBind(tx,"scan_clean_evidence",[detected,completed,result.definitionUpdatedAt,source.id]),
      nativeBillingOwnerBind(tx,"scan_clean_event",[eventId,source.id,source.holding_id,JSON.stringify({engine:result.engine,definitionUpdatedAt:result.definitionUpdatedAt}),completed])
    ]:[
      nativeBillingOwnerBind(tx,"scan_infected_attempt",[result.engine,result.signature,result.definitionUpdatedAt,completed,job.id,lease]),
      nativeBillingOwnerBind(tx,"scan_infected_evidence",[detected,completed,result.definitionUpdatedAt,source.id]),
      nativeBillingOwnerBind(tx,"scan_infected_event",[eventId,source.id,source.holding_id,JSON.stringify({signature:result.signature,engine:result.engine}),completed])
    ]))),
    retryScan:({job,source,lease,code,completed,eventId,retryId,retryAt})=>db.transaction(async tx=>{
      const statements=await Promise.all([
        nativeBillingOwnerBind(tx,"scan_error_attempt",[code,completed,job.id,lease]),
        nativeBillingOwnerBind(tx,"scan_error_evidence",[source.id]),
        nativeBillingOwnerBind(tx,"scan_error_event",[eventId,source.id,source.holding_id,JSON.stringify({attempt:Number(job.attempt),code}),completed]),
      ]);
      if(retryId)statements.push(await nativeBillingOwnerBind(tx,"scan_retry_attempt",[retryId,source.id,Number(job.attempt)+1,retryAt]));
      return tx.batch(statements);
    }),
  };
  const ports:BillingEvidencePorts={
    repository,
    uploadsFrozen:attachmentUploadsFrozen,
    now:Date.now,
    id:randomUUID,
    objectHead:key=>store.head(key),
    objectBytes:async key=>{const object=await store.get(key);return object?new Uint8Array(await object.arrayBuffer()):null;},
    listObjects:cursor=>store.list({cursor,limit:1000}),
    hash:bytes=>createHash("sha256").update(bytes).digest("hex"),
    detect:detectedAttachmentMediaType,
    scan:bytes=>scanAttachmentBytes(bytes,scannerEnvironment),
  };
  return createBillingEvidence(ports).recordBillingEvidenceReconciliation(input);
}
try{
  const releasePath=join(process.cwd(),'release.json');
  const sourceFingerprint=existsSync(releasePath)
    ?JSON.parse(await readFile(releasePath,'utf8')).sourceFingerprint as string
    :await runtimeSourceFingerprint(process.cwd());
  if(!/^[a-f0-9]{64}$/.test(sourceFingerprint)||process.env.ERPX_ENGINEERING_SOURCE_FINGERPRINT&&process.env.ERPX_ENGINEERING_SOURCE_FINGERPRINT!==sourceFingerprint)throw new Error('RECONCILIATION_SOURCE_IDENTITY_MISMATCH');
  if(final&&attachmentsV2Enabled())throw new Error("FINAL_RECONCILIATION_REQUIRES_GATE_DISABLED");
  if(final&&(!apply||!verifyChecksums||!attachmentUploadsFrozen()))throw new Error("FINAL_RECONCILIATION_REQUIRES_APPLY_CHECKSUM_AND_UPLOAD_FREEZE");
  if(scan&&(!apply||!attachmentUploadsFrozen()))throw new Error("OFFLINE_SCAN_REQUIRES_APPLY_AND_UPLOAD_FREEZE");
  for(const slot of resourceSlots(env)){
    const {write,files}=registeredResources(env,slot.id),backfill=await backfillLegacyAttachments(write,{apply}),specialized=await backfillSpecializedAttachments(write,{apply,files});let scanned=0;
    if(scan)while(await drainAttachmentScans(write,files,undefined,{offlineMigration:true}))scanned++;
    const reconciliation=await reconcileAttachmentStorage(write,files,{verifyChecksums});results.push({holdingId:slot.id,scanned,backfill,specialized,reconciliation});
  }
  let billingScanned=0;
  if(scan){
    const bindings=(await env.CONTROL_DB.prepare(holdingBindingsSql('holding_id id,slug'," WHERE status='active' ORDER BY holding_id")).all<{id:string;slug:string}>()).results.filter(binding=>resourceSlots(env).some(slot=>slot.id===binding.id));
    const hosts=new Map(activeHoldingHosts().map(host=>[host.holdingSlug,host.hostname]));
    for(const binding of bindings){
      const host=hosts.get(binding.slug); if(!host) continue;
      let batch=0; do{batch=(await nativeDrainBillingEvidenceScans(new Headers(),binding.slug,host,{limit:250,offlineMigration:true})).processed;billingScanned+=batch;}while(batch>0);
    }
  }
  const runtime=await attachmentRuntimeReadiness(),scanner=runtime.scanner,preview=runtime.preview,freezeConfirmed=!final||attachmentUploadsFrozen();
  const billingReconciliation=final
    ?await recordBillingEvidenceReconciliation(env,{mode:"final",verifyChecksums,scanner:{ready:scanner.ready,enabled:scanner.enabled,engine:scanner.engine,definitionUpdatedAt:scanner.definitionUpdatedAt}})
    :{id:null,ready:false,uploadFrozen:attachmentUploadsFrozen(),checksumsVerified:verifyChecksums,report:await reconcileBillingEvidenceStorage(env,{verifyChecksums})};
  if(!final)billingReconciliation.ready=billingEvidenceReconciliationReady(billingReconciliation.report);
  const billing=await billingEvidenceReadiness(env);
  const prerequisites=freezeConfirmed&&scanner.ready&&scanner.enabled&&preview.ready&&billing.ready;
  const gateReady=final&&prerequisites&&billingReconciliation.ready&&results.every(holdingAttachmentReconciliationReady);
  const snapshot={sourceFingerprint,reconciledAt:Date.now(),apply,verifyChecksums,final,scan,freezeConfirmed,scanner,preview,billing,billingReconciliation,billingScanned,gateReady,results};
  const adjudication=buildAttachmentAdjudicationManifest(snapshot);
  if(final)for(const result of results){const {write}=registeredResources(env,result.holdingId);await write.prepare(`INSERT INTO attachment_reconciliation_runs(id,mode,upload_frozen,checksums_verified,scanner_engine,scanner_definition_at,ready,report_json,created_at)
    VALUES(?,'final',true,true,?,?,?,?,?)`).bind(`attachment-reconciliation-${randomUUID()}`,scanner.engine,scanner.definitionUpdatedAt,prerequisites&&billingReconciliation.ready&&holdingAttachmentReconciliationReady(result),JSON.stringify({sourceFingerprint,scanned:result.scanned,backfill:result.backfill,specialized:result.specialized,reconciliation:result.reconciliation,billing,billingReconciliation,billingScanned,scanner,preview,adjudication}),Date.now()).run();}
  process.stdout.write(`${JSON.stringify({...snapshot,adjudication},null,2)}\n`);
}finally{await closeRuntime();}
