import { spawn, type ChildProcess } from "node:child_process";
import {fieldOutboxQuarantine as financeCustomerOutbox} from '@erpx/finance-server/public/field-outbox-predicate';
// Files predicate retired to its native owner
// (modules/files/server/src/public/field_outbox_quarantine.sql);
// keep this verbatim copy in lockstep with that .sql.
const filesOutbox="e.event_type IN ('attachment.set.create','attachment.record.bind')\nAND EXISTS(SELECT 1 FROM attachment_sets s WHERE erpx_files_native_target_owned(s.target_type,s.target_id)\n AND (s.bound_command_id=e.command_id\n  OR EXISTS(SELECT 1 FROM attachment_events origin WHERE origin.set_id=s.id AND origin.action='set.native-origin' AND origin.details_json::jsonb->>'commandId'=e.command_id)\n  OR EXISTS(SELECT 1 FROM command_receipts r WHERE r.command_id=e.command_id AND (CASE WHEN r.result_json IS JSON OBJECT THEN r.result_json::jsonb ELSE '{}'::jsonb END)->>'setId'=s.id)))\n";
// Field-service predicate retired to its native owner
// (modules/field-service/server/src/public/field_outbox.rs QUARANTINE =
// field_outbox_quarantine.sql); keep this verbatim copy in lockstep with that .sql.
const fieldOutbox="(e.event_type LIKE 'field.order.%' OR e.event_type LIKE 'field.agreement.%')\n";
import {fieldOutboxQuarantine as operationsOutbox} from '@erpx/operations-server/public/field-outbox-predicate';
// Collaboration predicate retired to its native owner
// (modules/collaboration/server/src/public/field_outbox.rs QUARANTINE =
// field_outbox_quarantine.sql); keep this verbatim copy in lockstep with that .sql.
const collaborationOutbox="(((e.event_type LIKE 'collaboration.action.%' AND EXISTS(SELECT 1 FROM collaboration_action_cards s WHERE s.id=e.aggregate_id AND s.source_type='field_service_order')) OR (e.event_type LIKE 'collaboration.relation.%' AND EXISTS(SELECT 1 FROM collaboration_record_relations s WHERE s.id=e.aggregate_id AND ((s.source_type='field_service_order' AND s.target_type IN ('field_service_order','support_ticket')) OR (s.source_type='support_ticket' AND s.target_type='field_service_order'))))) OR (e.event_type='inbox.delivery.state' AND (EXISTS(SELECT 1 FROM inbox_deliveries d JOIN inbox_events n ON n.id=d.event_id AND n.company_id=d.company_id WHERE d.id=e.aggregate_id AND n.source_type IN('field_service_order','operational_exception','collaboration_action','support_ticket','stock_count','invoice','journal') AND erpx_field_push_source(n.source_type,n.source_id,n.company_id)) OR EXISTS(SELECT 1 FROM command_receipts r WHERE r.command_id=e.command_id AND (CASE WHEN r.result_json IS JSON OBJECT THEN r.result_json::jsonb ELSE '{}'::jsonb END)->'_nativeFieldInbox'='true'::jsonb))))\n";
import {serviceCountOutboxQuarantine} from '@erpx/inventory-server/public/service-count-outbox-predicate';
import { getRuntime, closeRuntime } from "@erpx/platform-runtime-server/adapters/runtime/env";
import { activeSlots, maintenance, runOne, scheduledWork, expenseAiWork, directoryWork, billingWork, pmsWork, posQueueWork, legalWork,attachmentWork } from "@erpx/platform-runtime-server/adapters/runtime/jobs";
import { attachmentRuntimeReadiness } from "@erpx/files-server/public/attachments/readiness";
import { nativeProjectionPredicate } from "../../platform/runtime/server/src/domain/outbox-families";

const nativeBinary=process.env.ERPX_NATIVE_SERVER_BIN,manifest=process.env.ERPX_DATABASE_MANIFEST;
if(!nativeBinary||!manifest)throw new Error("NATIVE_JOBS_CONFIGURATION_REQUIRED");
const env=getRuntime();
// The native jobs supervisor owns every ported outbox family. This launcher
// keeps only the still-TypeScript drains below and must never claim a native
// family through the retained runOne loop.
let stopping=false;
const native: ChildProcess=spawn(nativeBinary,["jobs","--loop","--database-manifest",manifest],{stdio:["ignore","inherit","inherit"],env:process.env});
let nativeFailure=false;
const nativeExit=new Promise<void>(resolve=>{
  native.once("error",error=>{nativeFailure=true;console.error(JSON.stringify({event:"native_jobs_error",code:error.message}));resolve();});
  native.once("exit",(code,signal)=>{if(!stopping){nativeFailure=true;console.error(JSON.stringify({event:"native_jobs_exit",code:code??1,signal}));stopping=true;}resolve();});
});
const stop=()=>{stopping=true;if(native.exitCode===null&&native.signalCode===null)native.kill("SIGTERM");};
for(const signal of ['SIGINT','SIGTERM'] as const) process.on(signal,stop);
const nativeOutboxQuarantine=`(${serviceCountOutboxQuarantine}) OR (${fieldOutbox}) OR (${operationsOutbox}) OR (${collaborationOutbox}) OR (${filesOutbox}) OR (${financeCustomerOutbox}) OR (${nativeProjectionPredicate})`;
async function heartbeat() {
  const attachments=await attachmentRuntimeReadiness();
  await env.CONTROL_DB.prepare(`INSERT INTO runtime_health(service,heartbeat_at,details_json) VALUES('jobs',?,?)
    ON CONFLICT(service) DO UPDATE SET heartbeat_at=excluded.heartbeat_at,details_json=excluded.details_json`)
    .bind(Date.now(),JSON.stringify({maintenance:await maintenance(env.ERPX_DATA_DIR),attachments})).run();
}
let legalRunning:Promise<void>|null=null;
const legalPulse=setInterval(()=>{if(stopping||legalRunning)return;legalRunning=(async()=>{if(!await maintenance(env.ERPX_DATA_DIR))await legalWork(env)})().catch(error=>console.error(JSON.stringify({event:'legal_iteration_failed',code:error instanceof Error?error.message:String(error)}))).finally(()=>{legalRunning=null})},5000);
let posRunning: Promise<void> | null = null;
function posPulseWork() {
 if(stopping||posRunning)return;
 posRunning=(async()=>{if(!await maintenance(env.ERPX_DATA_DIR))await posQueueWork(env);})()
  .catch(error=>console.error(JSON.stringify({event:'pos_iteration_failed',code:error instanceof Error?error.message:String(error)}))).finally(()=>{posRunning=null;});
}
const posPulse=setInterval(posPulseWork,3000);
posPulseWork();
let attachmentRunning: Promise<void> | null = null;
function attachmentPulseWork() {
 if(stopping || attachmentRunning)return;
 attachmentRunning=(async()=>{if(!await maintenance(env.ERPX_DATA_DIR))await attachmentWork(env);})()
  .catch(error=>console.error(JSON.stringify({event:'attachment_iteration_failed',code:error instanceof Error?error.message:String(error)}))).finally(()=>{attachmentRunning=null;});
}
const attachmentPulse=setInterval(attachmentPulseWork,2000);
attachmentPulseWork();
// Billing must continue when another module's scheduled work fails.
let billingRunning: Promise<void> | null = null;
function billingPulseWork() {
 if(stopping || billingRunning)return;
 billingRunning=(async()=>{if(!await maintenance(env.ERPX_DATA_DIR))await billingWork(env);})()
  .catch(error=>console.error(JSON.stringify({event:'billing_iteration_failed',code:error instanceof Error?error.message:String(error),stack:error instanceof Error?(error.stack??'').split('\n').slice(0,5):[]}))).finally(()=>{billingRunning=null;});
}
const billingPulse=setInterval(billingPulseWork,30000);
billingPulseWork();
let pmsRunning: Promise<void> | null = null;
const pmsPulse = setInterval(() => {
 if (stopping || pmsRunning) return;
 pmsRunning=(async()=>{if(!await maintenance(env.ERPX_DATA_DIR))await pmsWork(env);})().catch(error=>console.error(JSON.stringify({event:'pms_iteration_failed',code:error instanceof Error?error.message:String(error)}))).finally(()=>{pmsRunning=null;});
},3000);
let directoryRunning: Promise<void> | null = null;
const directoryPulse = setInterval(() => {
 if(stopping || directoryRunning)return;
 directoryRunning=(async()=>{if(!await maintenance(env.ERPX_DATA_DIR))await directoryWork(env);})()
  .catch(error=>console.error(JSON.stringify({event:'directory_iteration_failed',code:error instanceof Error?error.message:String(error)}))).finally(()=>{directoryRunning=null;});
},10000);
let aiRunning: Promise<void> | null = null;
const aiPulse = setInterval(() => {
  if (stopping || aiRunning) return;
  aiRunning = (async () => { if (!await maintenance(env.ERPX_DATA_DIR)) await expenseAiWork(env); })()
    .catch(error => console.error(JSON.stringify({event:'expense_ai_iteration_failed',code:error instanceof Error?error.message:String(error)})))
    .finally(() => { aiRunning = null; });
}, 3000);
const pulse=setInterval(()=>void heartbeat().catch(error=>console.error(JSON.stringify({event:'jobs_heartbeat_failed',code:error instanceof Error?error.message:String(error)}))),10_000);
try {
  await heartbeat();let scheduledAt=0;
  while(!stopping) {
    try {
      if(!await maintenance(env.ERPX_DATA_DIR)) {
        // The sweep is isolated from the slot loop: a failed sweep warns by
        // name, keeps its 120s cadence, and never starves the claimed jobs.
        if(Date.now()-scheduledAt>=120_000){scheduledAt=Date.now();try{await scheduledWork(env);}catch(error){console.error(JSON.stringify({event:'scheduled_iteration_failed',code:error instanceof Error?error.message:String(error)}));}}
        // Each Holding is isolated: a claim/lease failure on one slot warns
        // by name and never aborts the remaining slots in this iteration.
        for(const slot of await activeSlots(env)){if(stopping)break;try{await runOne(env,slot.id,undefined,nativeOutboxQuarantine);}catch(error){console.error(JSON.stringify({event:'slot_iteration_failed',holdingId:slot.id,code:error instanceof Error?error.message:String(error)}));}}
      }
    } catch(error) {console.error(JSON.stringify({event:'jobs_iteration_failed',code:error instanceof Error?`${error.name}: ${error.message}`:String(error),stack:error instanceof Error?(error.stack??'').split('\n').slice(0,6):[]}));}
    if(!stopping)await new Promise(resolve=>setTimeout(resolve,1000));
  }
} finally {clearInterval(legalPulse);await legalRunning;clearInterval(pmsPulse);await pmsRunning;clearInterval(posPulse);await posRunning;clearInterval(attachmentPulse);await attachmentRunning;clearInterval(billingPulse);await billingRunning;clearInterval(directoryPulse);await directoryRunning;clearInterval(aiPulse);await aiRunning;clearInterval(pulse);stop();await nativeExit;await closeRuntime();}
if(nativeFailure)process.exitCode=1;
