import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { PosWorkspace } from '@erpx/pos-server/public/pos';
import { Agent, request } from 'node:http';
import { Readable } from 'node:stream';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import {
  NativePosCashError,
  nativePosCashConfiguration,
  resolveNativePosCashConfiguration,
} from './native-pos-cash';

export function nativePosWorkspaceConfigured(): boolean {
  return process.env.ERPX_NATIVE_POS_CASH_CONFIG !== undefined;
}

/** Query parameters the bounded native workspace read cannot serve. History
 * pagination (`cursor`) and finance-source mode (`finance`) stay on the
 * retained work-projection read until their own native ports exist. The native
 * cutover must never silently drop them and present a different payload. */
const WORKSPACE_UNSUPPORTED_QUERY = ['cursor', 'finance'] as const;

export function nativePosWorkspaceEligible(query: URLSearchParams): boolean {
  return (
    nativePosWorkspaceConfigured() &&
    WORKSPACE_UNSUPPORTED_QUERY.every((key) => query.get(key) === null)
  );
}

/** Bounded native POS workspace read. Returns `undefined` only when the native
 * transport is not configured; a configured failure never falls back. */
async function readNativePosWorkspace(
  actor: WorkContext,
  incoming: Pick<Headers, 'get'>,
  query: URLSearchParams,
  signal?: AbortSignal,
  front = false,
): Promise<unknown | undefined> {
  const raw = process.env.ERPX_NATIVE_POS_CASH_CONFIG;
  if (raw === undefined) {
    if (front) throw new NativePosCashError('NATIVE_POS_FRONT_WORKSPACE_UNAVAILABLE',503,'The front POS workspace is unavailable.');
    return undefined;
  }
  if (WORKSPACE_UNSUPPORTED_QUERY.some((key) => query.get(key) !== null))
    throw new NativePosCashError('NATIVE_POS_WORKSPACE_UNSUPPORTED_QUERY', 422);
  const config = resolveNativePosCashConfiguration(nativePosCashConfiguration(raw));
  const host = incoming.get('host');
  const target = host ? config.holdings.get(host) : undefined;
  if (
    !target ||
    target.holdingSlug !== actor.holdingSlug ||
    target.holdingId !== actor.holdingId
  )
    throw new NativePosCashError('NATIVE_POS_CASH_AUTHORITY_INVALID');
  const origin = incoming.get('origin');
  if (origin && origin !== target.origin)
    throw new NativePosCashError('ORIGIN_FORBIDDEN', 403);
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(actor.holdingSlug)}/pos/${front ? 'front-workspace' : 'workspace'}`,
    config.base,
  );
  for (const key of ['sale', 'q', 'tab', 'limit']) {
    const value = query.get(key);
    if (value !== null) url.searchParams.set(key, value);
  }
  const headers = new Headers({
    host: host!,
    accept: 'application/json',
    'cache-control': 'no-cache',
    'x-erpx-context-user': actor.userId,
    'x-erpx-context-holding': actor.holdingId,
    'x-erpx-context-company': actor.companyId,
    'x-erpx-context-assignment': actor.assignmentId,
    'x-erpx-context-revision': String(actor.authority?.revision ?? ''),
    'x-erpx-context-assignment-version': String(actor.authority?.assignmentVersion ?? ''),
  });
  if (origin) headers.set('origin', origin);
  const cookie = incoming.get('cookie');
  if (cookie) {
    if (new TextEncoder().encode(cookie).length > 8192)
      throw new NativePosCashError('NATIVE_POS_CASH_COOKIE_LIMIT');
    headers.set('cookie', cookie);
  }
  if (actor.scope.kind !== 'holding' && actor.scope.branchSlug)
    headers.set('x-erpx-workspace-branch', actor.scope.branchSlug);
  if (actor.scope.kind === 'department' && actor.scope.departmentSlug)
    headers.set('x-erpx-workspace-department', actor.scope.departmentSlug);
  const controller = new AbortController();
  const cancel = () => controller.abort();
  signal?.addEventListener('abort', cancel, { once: true });
  if (signal?.aborted) controller.abort();
  const timer = setTimeout(cancel, config.timeout);
  const response = await directGet(url, headers, controller.signal).finally(() => {
    clearTimeout(timer);
    signal?.removeEventListener('abort', cancel);
  });
  if (response.status !== 200) {
    let code = 'NATIVE_POS_WORKSPACE_UNAVAILABLE';
    let message = 'The POS workspace is unavailable.';
    try {
      const body = (await response.json()) as { error?: { code?: unknown; message?: unknown } };
      if (typeof body.error?.code === 'string') code = body.error.code;
      if(typeof body.error?.message==='string'&&body.error.message.length<=500)message=body.error.message;
    } catch {}
    throw new NativePosCashError(code, response.status,message);
  }
  const value = (await response.json()) as { data?: unknown; context?: unknown };
  if (
    !value ||
    typeof value !== 'object' ||
    typeof value.data !== 'object' ||
    value.data === null ||
    typeof value.context !== 'object' ||
    value.context === null
  )
    throw new NativePosCashError('NATIVE_POS_WORKSPACE_RESPONSE_INVALID');
  const context = value.context as Record<string, unknown>;
  if (
    context.userId !== actor.userId ||
    context.holdingId !== actor.holdingId ||
    context.companyId !== actor.companyId ||
    context.assignmentId !== actor.assignmentId ||
    context.revision !== actor.authority?.revision ||
    context.assignmentVersion !== actor.authority?.assignmentVersion
  )
    throw new NativePosCashError('NATIVE_POS_WORKSPACE_CONTEXT_CHANGED', 409,'Your work role changed. Reload and review before retrying.');
  return value.data;
}

function directGet(
  url: URL,
  headers: Headers,
  signal: AbortSignal,
): Promise<Response> {
  return new Promise((resolve, reject) => {
    const agent = new Agent({
      keepAlive: false,
      maxSockets: 1,
      maxTotalSockets: 1,
      proxyEnv: {} as import('node:http').ProxyEnv,
    });
    const outgoing = request(
      url,
      { method: 'GET', agent, headers: { ...Object.fromEntries(headers) }, signal, maxHeaderSize: 8192 },
      (incoming) => {
        incoming.once('close', () => agent.destroy());
        try {
          const status = incoming.statusCode ?? 502;
          const values = new Headers();
          for (let index = 0; index < incoming.rawHeaders.length; index += 2)
            values.append(incoming.rawHeaders[index]!, incoming.rawHeaders[index + 1]!);
          resolve(
            new Response(Readable.toWeb(incoming) as unknown as ReadableStream<Uint8Array>, {
              status: status >= 200 && status <= 599 ? status : 502,
              headers: values,
            }),
          );
        } catch (error) {
          reject(error);
        }
      },
    );
    outgoing.on('error', reject);
    outgoing.end();
  });
}


export function nativePosWorkspace(actor: WorkContext,incoming: Pick<Headers,'get'>,query:URLSearchParams,signal?:AbortSignal):Promise<unknown|undefined> {
  return readNativePosWorkspace(actor,incoming,query,signal);
}

export type PosFrontWorkspace = PosWorkspace & {
  frontReady: boolean;
  frontSetup: NonNullable<PosWorkspace['frontSetup']> & { accountingReady: boolean };
};
const FRONT_ARRAYS = ['hotelLinks','registers','products','warehouses','shifts','tables','sales','lines','payments','transferEvidence','roomChargeStays','kitchen','refunds','cashMovements','stock','jobs','reports','paymentMix','bankTransactions','customers','branches','dayCloses','accounts','charts','bankAccounts','settlements'] as const;
const FRONT_NULLS = ['salesPage','commerce','roomCharge','settlementConnection','connection'] as const;
const FRONT_REDACTED_ARRAYS = ['hotelLinks','transferEvidence','roomChargeStays','jobs','reports','paymentMix','bankTransactions','branches','dayCloses','accounts','charts','bankAccounts','settlements'] as const;
const FRONT_PRIVATE = new Set(['accounts_json','chart_id','account_id','bank_account','journal_id','finance_payment_id','invoice_id','debit_account_id','credit_account_id','tax_account_id','provider_id','provider_customer_id','provider_payment_intent','provider_received_at','secret_json','payload_json','recipe_json','cost_minor','cost_price','unit_cost_minor','fulfillment_cost','margin_minor','gross_profit_minor','source_key','external_id','bank_transaction_id','returned_cost_minor','stripe_account']);
function record(value:unknown):value is Record<string,unknown> {return value!==null && typeof value==='object' && !Array.isArray(value);}
function publicValue(value:unknown):boolean {
  if(typeof value==='number')return Number.isSafeInteger(value);
  if(Array.isArray(value))return value.every(publicValue);
  if(record(value))return Object.entries(value).every(([key,child])=>!FRONT_PRIVATE.has(key)&&publicValue(child));
  return value===null || typeof value==='string' || typeof value==='boolean';
}
/** Validate a complete front payload before narrowing it to the UI contract.
 * A configured partial native response is never filled from the TS backend. */
export function validPosFrontWorkspace(value:unknown):value is PosFrontWorkspace {
  if(!record(value)||!FRONT_ARRAYS.every(key=>Array.isArray(value[key])&&(value[key] as unknown[]).length<=1000&&(value[key] as unknown[]).every(row=>record(row)&&publicValue(row)))||!FRONT_NULLS.every(key=>value[key]===null))return false;
  if(!FRONT_REDACTED_ARRAYS.every(key=>(value[key] as unknown[]).length===0))return false;
  if(typeof value.companyId!=='string'||typeof value.userId!=='string'||typeof value.companyName!=='string'||!value.companyName||(value.branchId!==null&&typeof value.branchId!=='string')||(value.currency!==null&&!(typeof value.currency==='string'&&/^[A-Z]{3}$/.test(value.currency)))||typeof value.frontReady!=='boolean'||value.roomChargeEnabled!==false)return false;
  const permissions=value.permissions;
  if(!record(permissions)||!['pos.read','pos.sell','pos.kitchen','pos.approve'].every(key=>typeof permissions[key]==='boolean')||Object.keys(permissions).length!==4)return false;
  if(!record(value.frontSetup)||typeof value.frontSetup.hasProducts!=='boolean'||typeof value.frontSetup.accountingReady!=='boolean'||!Array.isArray(value.frontSetup.blockedRegisters)||value.frontSetup.blockedRegisters.length!==0)return false;
  if(value.settings!==null&&(!record(value.settings)||typeof value.settings.enabled!=='boolean'||typeof value.settings.currency!=='string'||typeof value.settings.timezone!=='string'||!publicValue(value.settings)))return false;
  if(!Array.isArray(value.availableTenderMethods)||!value.availableTenderMethods.every(method=>typeof method==='string'&&['cash','transfer','edc','stripe_card','stripe_promptpay'].includes(method)))return false;
  if(value.sale!==null&&(!record(value.sale)||!publicValue(value.sale)))return false;
  if(value.taxDocumentInvoiceId!==null&&typeof value.taxDocumentInvoiceId!=='string')return false;
  if(value.purchases!==null&&!record(value.purchases))return false;
  if(value.receipt!==null) {
    const r=value.receipt;
    if(!record(r)||r.schema!==1||!['saleId','number','currency','businessDate'].every(key=>typeof r[key]==='string')||!record(r.issuer)||!['subtotalMinor','discountMinor','taxMinor','totalMinor'].every(key=>typeof r[key]==='number'&&Number.isSafeInteger(r[key]))||!Array.isArray(r.lines)||!Array.isArray(r.payments)||!publicValue(r))return false;
  }
  return true;
}
export async function nativePosFrontWorkspace(actor:WorkContext,incoming:Pick<Headers,'get'>,query:URLSearchParams,signal?:AbortSignal):Promise<PosFrontWorkspace> {
  let value:unknown;
  try {
    const selected=new URLSearchParams(query);
    if(selected.get('cursor')==='')selected.delete('cursor');
    value=await readNativePosWorkspace(actor,incoming,selected,signal,true);
  }
  catch(error){if(error instanceof NativePosCashError)throw new ApiError(error.status??503,error.code,error.message);throw new ApiError(503,'NATIVE_POS_FRONT_WORKSPACE_UNAVAILABLE','The front POS workspace is unavailable.');}
  if(!validPosFrontWorkspace(value)||value.companyId!==actor.companyId||value.userId!==actor.userId||value.branchId!==actor.branchId)throw new ApiError(503,'NATIVE_POS_FRONT_WORKSPACE_RESPONSE_INVALID','The front POS response is incomplete.');
  return value;
}
