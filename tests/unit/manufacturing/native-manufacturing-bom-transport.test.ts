import {describe,it,expect,vi} from 'vitest';
import * as nodeFs from 'node:fs';
import * as nodePath from 'node:path';
vi.mock('server-only',()=>({}));
vi.mock('next/headers',()=>({headers:async()=>new Headers()}));
import {
  createNativeManufacturingBomClient,
  nativeManufacturingAvailable,
  nativeManufacturingConfiguration,
  NativeManufacturingError,
  type NativeManufacturingPageContext,
} from '../../../modules/manufacturing/ui/src/public/native-manufacturing-bom';
import { nativeManufacturingFailure } from '../../../modules/manufacturing/ui/src/public/native-manufacturing-bom-page';

const config=(overrides:Record<string,unknown>={})=>JSON.stringify({
  privateBaseUrl:'http://127.0.0.1:44993',
  timeoutMs:1000,
  holdings:[{origin:'https://acme.example.com',holdingSlug:'acme',holdingId:'h001'}],
  ...overrides,
});
const incoming=(overrides:Record<string,string>={})=>new Headers({
  host:'acme.example.com',
  cookie:'__Host-erpx-product=session',
  ...overrides,
});
const actor:NativeManufacturingPageContext={
  userId:'user',holdingId:'h001',holdingSlug:'acme',companyId:'company',
  branchId:null,departmentId:null,assignmentId:'assignment',role:'owner',
  assignmentScope:'holding',scope:{kind:'holding'},authority:{revision:7,assignmentVersion:3},
  modules:['manufacturing'],iam:{permissions:['records.read']},
};
const context={userId:'user',holdingId:'h001',companyId:'company',branchId:null,
  departmentId:null,branchSlug:null,departmentSlug:null,assignmentId:'assignment',
  assignmentVersion:3,revision:7,role:'owner',assignmentScopeKind:'holding',
  modules:['manufacturing'],permissions:['records.read'],expiresAt:9_007_199_254_740_991};
const line={id:'line-a',specification_id:'spec',product_id:'material-a',
  quantity_milli:1500,substitution_group:null,ordinal:0};
const operation={id:'operation-a',specification_id:'spec',resource_id:'resource',
  resource_name:'Assembly line',name:'Assemble',setup_minutes:5,
  run_minutes_per_batch:30,ordinal:0};
const draft={id:'spec',company_id:'company',name:'Bounded assembly',mode:'bom',
  output_product_id:'output',batch_quantity_milli:10000,expected_yield_bps:9800,
  status:'draft',created_by:'maker',reviewed_by:null,version:1,created_at:100,
  updated_at:100,lines:[line],operations:[operation]};
const data={specifications:[draft]};
const input={holdingSlug:'acme',expected:{companyId:'company',assignmentId:'assignment',revision:7,assignmentVersion:3}};
const ok=(value:unknown)=>new Response(JSON.stringify(value),{status:200,headers:{'content-type':'application/json'}});

describe('native Manufacturing BOM register transport',()=>{
 it('forwards the configured Holding, session, CAS and workspace to the owner read',async()=>{
  const transport=vi.fn().mockResolvedValue(ok({data,context}));
  const client=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),transport);
  const result=await client.bom(incoming(),actor,input);
  expect(result).toEqual(data);
  const [method,url,headers,body]=transport.mock.calls[0];
  expect(method).toBe('GET');
  expect(url.toString()).toBe('http://127.0.0.1:44993/api/v1/holdings/acme/manufacturing/specifications');
  expect(headers.get('cookie')).toBe('__Host-erpx-product=session');
  expect(headers.get('x-erpx-context-company')).toBe('company');
  expect(headers.get('x-erpx-context-assignment')).toBe('assignment');
  expect(headers.get('x-erpx-context-revision')).toBe('7');
  expect(headers.get('x-erpx-context-assignment-version')).toBe('3');
  expect(headers.get('idempotency-key')).toBeNull();
  expect(body).toBeUndefined();
 });

 it('forwards the selected branch workspace slug as context CAS input',async()=>{
  const branchActor={...actor,branchId:'branch',scope:{kind:'branch' as const,branchSlug:'north'}};
  const branchContext={...context,branchId:'branch',branchSlug:'north'};
  const transport=vi.fn().mockResolvedValue(ok({data,context:branchContext}));
  const client=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),transport);
  await client.bom(incoming(),branchActor,{...input,branchSlug:'north'});
  const [,url,headers]=transport.mock.calls[0];
  expect(url.toString()).toBe('http://127.0.0.1:44993/api/v1/holdings/acme/manufacturing/specifications');
  expect(headers.get('x-erpx-workspace-branch')).toBe('north');
 });

 it('surfaces a bounded owner error with its status, code and message',async()=>{
  const transport=vi.fn().mockResolvedValue(new Response(
    JSON.stringify({error:{code:'MANUFACTURING_BOM_SOURCE_INVALID',message:'Reload the current BOM.'}}),
    {status:503,headers:{'content-type':'application/json'}},
  ));
  const client=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),transport);
  await expect(client.bom(incoming(),actor,input)).rejects.toMatchObject({
    code:'MANUFACTURING_BOM_SOURCE_INVALID',status:503,
    message:'Reload the current BOM.',
  });
 });

 it('rejects an unconfigured host, changed context and malformed responses before returning data',async()=>{
  const client=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn());
  await expect(client.bom(incoming({host:'evil.example.com'}),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_AUTHORITY_INVALID'});
  const changed=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn().mockResolvedValue(
    ok({data,context:{...context,revision:8}}),
  ));
  await expect(changed.bom(incoming(),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_CONTEXT_CHANGED'});
  const malformed=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn().mockResolvedValue(
    ok({data:{specifications:[{...draft,extra:'field'}]},context}),
  ));
  await expect(malformed.bom(incoming(),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_RESPONSE_INVALID'});
  const foreign=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn().mockResolvedValue(
    ok({data:{specifications:[{...draft,company_id:'foreign'}]},context}),
  ));
  await expect(foreign.bom(incoming(),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_RESPONSE_INVALID'});
  const duplicateLine=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn().mockResolvedValue(
    ok({data:{specifications:[{...draft,lines:[line,{...line,product_id:'material-b',ordinal:1}]}]},context}),
  ));
  await expect(duplicateLine.bom(incoming(),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_RESPONSE_INVALID'});
  const orphanLine=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn().mockResolvedValue(
    ok({data:{specifications:[{...draft,lines:[{...line,specification_id:'other'}]}]},context}),
  ));
  await expect(orphanLine.bom(incoming(),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_RESPONSE_INVALID'});
  const selfReviewed=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn().mockResolvedValue(
    ok({data:{specifications:[{...draft,status:'approved',reviewed_by:'maker',version:2}]},context}),
  ));
  await expect(selfReviewed.bom(incoming(),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_RESPONSE_INVALID'});
  const materialIsOutput=createNativeManufacturingBomClient(nativeManufacturingConfiguration(config()),vi.fn().mockResolvedValue(
    ok({data:{specifications:[{...draft,lines:[{...line,product_id:'output'}]}]},context}),
  ));
  await expect(materialIsOutput.bom(incoming(),actor,input))
    .rejects.toMatchObject({code:'NATIVE_MANUFACTURING_RESPONSE_INVALID'});
 });

 it('fails closed when the native Manufacturing configuration is absent',()=>{
  const previous=process.env.ERPX_NATIVE_MANUFACTURING_CONFIG;
  delete process.env.ERPX_NATIVE_MANUFACTURING_CONFIG;
  expect(nativeManufacturingAvailable()).toBe(false);
  if(previous!==undefined)process.env.ERPX_NATIVE_MANUFACTURING_CONFIG=previous;
 });

 it('rejects reserved loopback ports, insecure Holding origins and malformed configuration',()=>{
  expect(()=>createNativeManufacturingBomClient(nativeManufacturingConfiguration(config({privateBaseUrl:'http://127.0.0.1:3100'})),vi.fn())).toThrow();
  expect(()=>createNativeManufacturingBomClient(nativeManufacturingConfiguration(config({privateBaseUrl:'http://10.0.0.1:44993'})),vi.fn())).toThrow();
  expect(()=>createNativeManufacturingBomClient(nativeManufacturingConfiguration(config({
    holdings:[{origin:'http://acme.example.com',holdingSlug:'acme',holdingId:'h001'}],
  })),vi.fn())).toThrow();
  expect(()=>nativeManufacturingConfiguration('{not-json')).toThrow();
  expect(()=>createNativeManufacturingBomClient(nativeManufacturingConfiguration(config({
    holdings:[{origin:'https://acme.example.com:3443',holdingSlug:'acme',holdingId:'h001'}],
  })),vi.fn())).not.toThrow();
 });

 it('maps transport failures to the retained page/route status policy',()=>{
  expect(nativeManufacturingFailure(new NativeManufacturingError('NATIVE_MANUFACTURING_CONTEXT_CHANGED')))
    .toMatchObject({status:409,code:'WORK_CONTEXT_CHANGED'});
  expect(nativeManufacturingFailure(new NativeManufacturingError('NATIVE_MANUFACTURING_REQUEST_INVALID')))
    .toMatchObject({status:422,code:'MANUFACTURING_REQUEST_INVALID'});
  expect(nativeManufacturingFailure(new NativeManufacturingError('NATIVE_MANUFACTURING_AUTHORITY_INVALID')))
    .toMatchObject({status:503,code:'NATIVE_MANUFACTURING_UNAVAILABLE'});
  expect(nativeManufacturingFailure(new NativeManufacturingError('MANUFACTURING_BOM_SOURCE_INVALID',503,'Reload current BOM.')))
    .toMatchObject({status:503,code:'NATIVE_MANUFACTURING_UNAVAILABLE'});
  expect(nativeManufacturingFailure(new Error('other'))).toBeUndefined();
 });
});
describe('Manufacturing finance-close read retirement',()=>{
  const src=new URL('../../../modules/manufacturing/server/src/',import.meta.url).pathname;
  const files=(dir:string):string[]=>nodeFs.readdirSync(dir).flatMap(name=>{const path=nodePath.join(dir,name);return nodeFs.statSync(path).isDirectory()?files(path):path.endsWith('.ts')?[path]:[];});
  it('removed the four close-source SELECT modules and keeps the owner SELECT KPI strictly below 148',()=>{
    const paths=files(src);
    expect(paths.some(path=>path.includes('finance-close-source'))).toBe(false);
    const count=paths.reduce((count,path)=>count+(nodeFs.readFileSync(path,'utf8').match(/\bSELECT\b/g)?.length??0),0);
    expect(count).toBeLessThan(148);
    expect(count).toBeLessThan(101);
    expect(count).toBeLessThanOrEqual(99);
  });
});
describe('Manufacturing report-actor native read cutover',()=>{
  const source=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/adapters/production-command-sources.ts',import.meta.url),'utf8');
  const registry=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/public/native_command.rs',import.meta.url),'utf8');
  const latest="SELECT actor_id FROM manufacturing_order_events WHERE order_id=? AND action='report' ORDER BY version DESC LIMIT 1";
  const versioned="SELECT actor_id FROM manufacturing_order_events WHERE order_id=? AND action='report' AND version=?";
  it('routes both QC callers to the closed native kinds with no residual TS SQL',()=>{
    expect(source).not.toContain('reportActorSelect');
    expect(source).toContain('MANUFACTURING_RD_REPORT_ACTOR_LATEST');
    expect(source).toContain('MANUFACTURING_RD_REPORT_ACTOR_VERSION');
    expect(source).not.toContain(latest);
    expect(source).not.toContain(versioned);
    for(const method of ['lastReportActor','lastOutputReportActor']){
      const at=source.indexOf(`async ${method}`);
      const body=source.slice(at,at+180);
      expect(body).toContain('return latestReportActor(id);');
    }
  });
  it('registers the byte-identical owner statements and keeps the transport SQL-free',()=>{
    expect(registry).toContain(`"${latest}"`);
    expect(registry).toContain(`"${versioned}"`);
    expect(registry).toContain('RD_REPORT_ACTOR_LATEST');
    expect(registry).toContain('RD_REPORT_ACTOR_VERSION');
    for(const method of ['lastReportActor','lastOutputReportActor']){
      const at=source.indexOf(`async ${method}`);
      expect(source.slice(at,at+260)).not.toMatch(/503|UNAVAILABLE|fail closed/i);
    }
  });
});
describe('Manufacturing command-receipt replay native cutover',()=>{
  const purchases=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/adapters/purchases.ts',import.meta.url),'utf8');
  const registry=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/public/native_command.rs',import.meta.url),'utf8');
  const sql="SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
  it('keeps one fixed owner kind on the live command path',()=>{
    expect(registry).toContain(`"${sql}"`);
    expect(registry).toContain('RD_COMMAND_RECEIPT');
    expect(purchases).not.toContain(sql);
    expect(purchases).toContain('MANUFACTURING_RD_COMMAND_RECEIPT');
  });
  it('registers the byte-identical bind order and no TypeScript fallback',()=>{
    expect(registry).toContain('PLAN_COMMAND_RECEIPT');
    expect(registry).toContain('BindField::CommandId');
    expect(registry).toContain('BindField::Operation');
    expect(registry).toContain('BindField::RecordId');
    expect(registry).toContain('BindField::ActorId');
    expect(purchases).toContain('{commandId:command.key,operation:command.operation,recordId:command.target.id,actorId:actor.userId,companyId:actor.companyId}');
    expect(purchases).not.toContain('commandReceiptSelect');
  });
});
describe('Manufacturing routing guard native cutover',()=>{
  const source=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/adapters/production-command-sources.ts',import.meta.url),'utf8');
  const registry=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/public/native_command.rs',import.meta.url),'utf8');
  const completed="NOT EXISTS(SELECT 1 FROM manufacturing_specification_operations op WHERE op.specification_id=? )AND NOT EXISTS(SELECT 1 FROM manufacturing_operation_events e WHERE e.order_id=? AND e.operation_id=op.id))";
  const sequence="NOT EXISTS(SELECT 1 FROM manufacturing_specification_operations op WHERE op.specification_id=? AND op.ordinal<? )AND NOT EXISTS(SELECT 1 FROM manufacturing_operation_events e WHERE e.order_id=? AND e.operation_id=op.id))";
  it('routes both routing guards through native owner kinds',()=>{
    expect(source).not.toContain('operationEventDoneGuardSql');
    expect(source).not.toContain('specificationOperationsGuardSql');
    expect(source).toContain('MANUFACTURING_GUARD_COMPLETED_ROUTING');
    expect(source).toContain('MANUFACTURING_GUARD_ROUTING_SEQUENCE');
    expect(registry).toContain(`"${completed}"`);
    expect(registry).toContain(`"${sequence}"`);
    expect(source).toContain('return completedRoutingGuard(key,value,value2,id);');
    expect(source).toContain('return completedRoutingGuard(key,value,value2,id,value3);');
  });
});
describe('Manufacturing posting-source native cutover',()=>{
  const source=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/adapters/posting-setup-sources.ts',import.meta.url),'utf8');
  const registry=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/public/native_command.rs',import.meta.url),'utf8');
  it('delegates the fixed posting source state to the native owner kind',()=>{
    expect(source).not.toContain('productionAgg');
    expect(source).not.toContain('economicsGuard');
    expect(source).toContain('MANUFACTURING_RD_POSTING_SOURCE_STATE');
    expect(registry).toContain('PLAN_POSTING_SOURCE_STATE');
    expect(registry).toContain('RD_POSTING_SOURCE_STATE');
  });
});
describe('Manufacturing initial-physical-stock history native cutover',()=>{
  const source=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/adapters/initial-physical-stock-sources.ts',import.meta.url),'utf8');
  const domain=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/adapters/native_lane_28/domain.rs',import.meta.url),'utf8');
  const reservation='EXISTS(SELECT 1 FROM manufacturing_material_reservations r JOIN manufacturing_orders o ON o.id=r.order_id WHERE o.company_id=? AND r.warehouse_id=? AND r.product_id=?)';
  const movement='EXISTS(SELECT 1 FROM manufacturing_inventory_moves m JOIN manufacturing_orders o ON o.id=m.order_id WHERE o.company_id=? AND m.warehouse_id=? AND m.product_id=?)';
  it('removes the inline guard from the adapter and delegates to the native owner',()=>{
    expect(source).not.toContain(reservation);
    expect(source).not.toContain(movement);
    expect(source).not.toContain('const initialStockHistoryGuard');
    expect(source).toContain('nativeManufacturingLane28StockHistory');
    expect(source).toContain('MANUFACTURING_LOCK_INITIAL_PHYSICAL_STOCK');
    const contract=nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/adapters/manufacturing-lock-plan-sources.json',import.meta.url),'utf8');
    expect(contract).toContain('LOCK TABLE manufacturing_orders,manufacturing_material_reservations');
  });
  it('pins the rendered SQL oracle in the Rust owner',()=>{
    expect(domain).toContain('f0c4bf5922861bd1152a965183c89f9175125d30af2eab2c3c600ebd02c289cf');
    expect(domain).toContain('0x374c62bc1d3d2304');
    expect(domain).toContain('manufacturing_material_reservations r');
    expect(domain).toContain('manufacturing_inventory_moves m');
  });
});
describe('Manufacturing read-tail text-only fragment dedupe', () => {
  const adapter = (name: string) => nodeFs.readFileSync(new URL(`../../../modules/manufacturing/server/src/adapters/${name}`, import.meta.url), 'utf8');
  const opSpec = '(SELECT jsonb_agg(to_jsonb(operation) ORDER BY operation.id) FROM manufacturing_specification_operations operation WHERE operation.specification_id=specification.id)';
  const opEvents = '(SELECT jsonb_agg(to_jsonb(operation) ORDER BY operation.id) FROM manufacturing_operation_events operation WHERE operation.order_id=record.id)';
  const opProd = '(SELECT jsonb_agg(to_jsonb(operation) ORDER BY operation.id) FROM manufacturing_specification_operations operation WHERE operation.specification_id=s.id)';
  const asFile = 'EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array(production_file_scope.module_id)))';
  const asSource = 'EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array(production_source.module_id)))';
  const lineSpec = '(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM manufacturing_specification_lines line WHERE line.specification_id=specification.id)';
  const lineS = '(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM manufacturing_specification_lines line WHERE line.specification_id=s.id)';
  const src = 'MANUFACTURING_PRODUCT_SOURCES';
  const prodSpec = `(SELECT jsonb_agg(to_jsonb(product) ORDER BY product.id) FROM (${src}) product WHERE product.company_id=specification.company_id AND (product.id=specification.output_product_id OR product.id IN(SELECT product_id FROM manufacturing_specification_lines WHERE specification_id=specification.id)))`;
  const prodS = `(SELECT jsonb_agg(to_jsonb(product) ORDER BY product.id) FROM (${src}) product WHERE product.company_id=s.company_id AND (product.id=s.output_product_id OR product.id IN(SELECT product_id FROM manufacturing_specification_lines WHERE specification_id=s.id)))`;
  const actorScope = '(SELECT ?::text company_id,?::text branch_id,?::text department_id)';
  it('emits the former inline projection and guard text byte for byte', async () => {
    const f = await import('../../../modules/manufacturing/server/src/adapters/purchases'); // round 17: fragments relocated into purchases.ts
    // Round 16: operation/line/products agg wrappers retired; purchases.ts
    // passes the expanded args below directly to manufacturingJsonbAggSql.
    expect(f.manufacturingJsonbAggSql('to_jsonb(operation)', 'operation.id', 'manufacturing_specification_operations operation', ' WHERE operation.specification_id=specification.id')).toBe(opSpec);
    expect(f.manufacturingJsonbAggSql('to_jsonb(operation)', 'operation.id', 'manufacturing_operation_events operation', ' WHERE operation.order_id=record.id')).toBe(opEvents);
    expect(f.manufacturingJsonbAggSql('to_jsonb(operation)', 'operation.id', 'manufacturing_specification_operations operation', ' WHERE operation.specification_id=s.id')).toBe(opProd);
    expect(f.manufacturingJsonbAggSql('to_jsonb(line)', 'line.id', 'manufacturing_specification_lines line', ' WHERE line.specification_id=specification.id')).toBe(lineSpec);
    expect(f.manufacturingJsonbAggSql('to_jsonb(line)', 'line.id', 'manufacturing_specification_lines line', ' WHERE line.specification_id=s.id')).toBe(lineS);
    expect(f.manufacturingJsonbAggSql('to_jsonb(product)', 'product.id', `(${src}) product`, ` WHERE product.company_id=specification.company_id AND (product.id=specification.output_product_id OR product.id IN(SELECT product_id FROM manufacturing_specification_lines WHERE specification_id=specification.id))`)).toBe(prodSpec);
    expect(f.manufacturingJsonbAggSql('to_jsonb(product)', 'product.id', `(${src}) product`, ` WHERE product.company_id=s.company_id AND (product.id=s.output_product_id OR product.id IN(SELECT product_id FROM manufacturing_specification_lines WHERE specification_id=s.id))`)).toBe(prodS);
    expect(f.manufacturingIdSelect('manufacturing_orders')).toBe('SELECT id FROM manufacturing_orders');
    // Round 16: selected-assignment/native-production probe helpers retired;
    // record-purchases.ts inlines both probes byte-identically (see routing
    // assertions below); asFile remains the retired attachment-purchase oracle.
    expect(adapter('record-purchases.ts')).toContain(asSource);
    expect(adapter('record-purchases.ts')).toContain('EXISTS(SELECT 1 FROM (${nativeIds}) native_production WHERE native_production.id=${id})');
  });
  it('keeps one text-only definition and routes every caller through it', () => {
    const fragment = adapter('purchases.ts');
    expect(nodeFs.existsSync(new URL('../../../modules/manufacturing/server/src/adapters/manufacturing-read-sql-fragments.ts', import.meta.url))).toBe(false); // fragments retired round 17: definitions relocated into purchases.ts (SELECT KPI neutral owner-wide)
    expect(nodeFs.existsSync(new URL('../../../modules/manufacturing/server/src/adapters/attachment-read-sources.ts', import.meta.url))).toBe(false); // attachment-read-sources retired production-lots round 21: helpers inlined into sole caller attachment-read.ts
    expect(fragment).toContain('export const manufacturingJsonbAggSql');
    expect(fragment).toContain('export const manufacturingIdSelect');
    expect(fragment).not.toMatch(/compositionRoot|registerRead|readPlanRegistry/);
    for (const [name, old, helper] of [
      ['attachment-read.ts', [opSpec, opEvents, lineSpec, prodSpec.replaceAll(src, '${manufacturingProductSources}')], 'MANUFACTURING_RD_ATTACHMENT_ORDER_IMAGE'],
      ['purchases.ts', [opProd, lineS, prodS.replaceAll(src, '${manufacturingProductSources}')], 'manufacturingJsonbAggSql'],
      ['attachment-purchases.ts', [asFile], 'MANUFACTURING_GUARD_ATTACHMENT_PURCHASE_SOURCE'],
      ['purchases.ts', [actorScope], 'MANUFACTURING_RD_PURCHASE_ASSIGNMENT_READ'],
      ['attachment-read.ts', [actorScope], 'MANUFACTURING_RD_ATTACHMENT_ACTOR_CURRENT_BASE'],
      ['production-command-sources.ts', ['SELECT * FROM manufacturing_specifications WHERE company_id=? ORDER BY updated_at DESC', 'SELECT * FROM manufacturing_cost_snapshots WHERE order_id=?'], 'MANUFACTURING_RD_SPECIFICATIONS'],
      ['package-obligations.ts', ['SELECT * FROM manufacturing_cost_movements'], 'MANUFACTURING_RD_PACKAGE_OBLIGATIONS_FACTS'],
      ['metric-purchases.ts', ['SELECT id FROM manufacturing_orders'], 'manufacturingIdSelect'],
      ['record-purchases.ts', ['SELECT id FROM manufacturing_specifications UNION ALL'], 'manufacturingIdSelect'],
    ] as const) {
      const text = adapter(name);
      for (const literal of old) expect(text).not.toContain(literal);
      expect(text).toContain(helper);
    }
    // Round 16: record-purchases inlines the selected-assignment EXISTS and
    // native-production probe bytes at their sole call sites.
    expect(adapter('record-purchases.ts')).toContain(asSource);
    expect(adapter('record-purchases.ts')).not.toContain('manufacturingSelectedAssignmentExists');
    expect(adapter('record-purchases.ts')).toContain('EXISTS(SELECT 1 FROM (${nativeIds}) native_production WHERE native_production.id=${id})');
    expect(adapter('record-purchases.ts')).not.toContain('manufacturingNativeProductionProbe');
    for (const helper of ['manufacturingSpecificationLineAggSql', 'manufacturingSpecificationProductsAggSql', 'manufacturingOperationAggSql']) {
      expect(adapter('purchases.ts')).not.toContain(helper);
      expect(fragment).not.toContain(helper);
    }
    expect(adapter('purchases.ts').split('manufacturingJsonbAggSql(').length - 1).toBe(3);
    const registry = nodeFs.readFileSync(new URL('../../../modules/manufacturing/server/src/public/native_command.rs', import.meta.url), 'utf8');
    for (const sql of [
      "EXISTS(SELECT 1 FROM manufacturing_orders WHERE id=? AND company_id=? AND version=?)",
      "EXISTS(SELECT 1 FROM manufacturing_specifications WHERE id=? AND company_id=? AND version=?)",
      'SELECT company_id,branch_id branch_id,NULL::text department_id,version FROM manufacturing_orders WHERE id=? AND company_id=?',
      'SELECT company_id,NULL::text branch_id,NULL::text department_id,version FROM manufacturing_specifications WHERE id=? AND company_id=?',
      'SELECT company_id,branch_id AS branch_id,NULL AS department_id,version AS version FROM manufacturing_orders WHERE id=? AND company_id=?',
      // dead-fragment trio retired to native RD plans (scope CTE / actor scope / rows selects)
      'orders AS MATERIALIZED(SELECT o.* FROM manufacturing_orders o,scope WHERE o.company_id=scope.company_id)',
      '(SELECT ?::text company_id,?::text branch_id,?::text department_id) production_scope',
      'SELECT * FROM manufacturing_specifications WHERE company_id=? ORDER BY updated_at DESC',
    ]) expect(registry).toContain(sql);
    for (const dead of ['manufacturingScopedCte', 'manufacturingActorScopeRows', 'manufacturingRowsSelect']) expect(fragment).not.toContain(`export const ${dead}`);
  });
});
