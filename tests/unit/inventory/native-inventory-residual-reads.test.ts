import {describe,it,expect,vi,beforeEach,afterEach} from 'vitest';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
vi.mock('server-only',()=>({}));
import {schemaReady,inventoryRecordExists} from '../../../modules/inventory/server/src/adapters/native-scoped-field';
import {inventoryAttachmentImage} from '../../../modules/inventory/server/src/adapters/attachment-read-sources';
import {transferPurchaseSource} from '../../../modules/inventory/server/src/adapters/transfer-purchases';
import {commerceEntrypointInventoryFacts} from '../../../modules/inventory/server/src/adapters/commerce-entrypoint-facts';
import {attachmentServiceInventoryFacts} from '../../../modules/inventory/server/src/adapters/attachments-service-facts';
import {
  INVENTORY_RD_SCHEMA_READY_INITIAL,INVENTORY_RD_SCHEMA_READY_MANUFACTURING,INVENTORY_RD_SCHEMA_READY_POS,
  INVENTORY_RD_RECORD_EXISTS_TRANSFER,INVENTORY_RD_RECORD_EXISTS_TRANSIT,INVENTORY_RD_RECORD_EXISTS_LANDED_COST,
  INVENTORY_RD_ATTACHMENT_IMAGE_STOCK_COUNT,INVENTORY_RD_ATTACHMENT_IMAGE_LANDED_COST,INVENTORY_RD_ATTACHMENT_IMAGE_LOT,
  INVENTORY_RD_ATTACHMENT_IMAGE_TRANSIT,INVENTORY_RD_ATTACHMENT_IMAGE_TRANSFER,
  INVENTORY_RD_TRANSFER_PURCHASE_SOURCE,INVENTORY_RD_TRANSIT_PURCHASE_SOURCE,INVENTORY_RD_COMMERCE_LOT_RECORDS,
  INVENTORY_GUARD_ATTACHMENT_OWNER_COUNTS,
} from '../../../modules/inventory/server/src/adapters/native-inventory-read';

const root=resolve(new URL('.',import.meta.url).pathname,'../../..');
const actor={companyId:'company',branchId:'branch',assignmentId:'assignment',userId:'user',role:'role',departmentId:null} as never;

describe('native Inventory fixed residual reads',()=>{
  const envKey='ERPX_NATIVE_INVENTORY_CONFIG';
  const original=process.env[envKey];
  beforeEach(()=>{
    process.env[envKey]=JSON.stringify({privateBaseUrl:'http://127.0.0.1:44991',timeoutMs:1000,
      holdings:[{origin:'https://acme.example.com',holdingSlug:'acme',holdingId:'h001',companyId:'company'}]});
  });
  afterEach(()=>{
    if(original===undefined)delete process.env[envKey]; else process.env[envKey]=original;
    vi.unstubAllGlobals();
  });
  const fakeDb=(rows:unknown[])=>{
    const bound:unknown[][]=[];
    const db={
      prepare(_sql:string){return {bind(...values:unknown[]){bound.push(values);return this;}};},
      async batch(){return [{results:rows,success:true,meta:{changes:0,duration:0}}];},
      async exec(){return {count:0,duration:0};},
    };
    return {db,bound};
  };
  const stub=(urls:string[]=[])=>{
    const bodies:{kind:string;values:unknown[];operation?:string}[]=[];
    vi.stubGlobal('fetch',vi.fn(async (url:URL,init:RequestInit)=>{
      const body=JSON.parse(String(init.body)) as {kind:string;values:unknown[];operation?:string};
      bodies.push(body);urls.push(String(url));
      return new Response(JSON.stringify({data:{statements:[{sql:'SELECT 1',values:body.values}]}}),{status:200,headers:{'content-type':'application/json'}});
    }));
    return bodies;
  };

  it('plans readiness, record existence and attachment images with the owner kinds',async()=>{
    const urls:string[]=[],bodies=stub(urls),{db,bound}=fakeDb([]);
    expect(await schemaReady(db as never,'initial')).toBe(false);
    expect(await schemaReady(db as never,'manufacturing')).toBe(false);
    expect(await schemaReady(db as never,'pos')).toBe(false);
    expect(await inventoryRecordExists(db as never,'transfer','t1')).toBe(false);
    expect(await inventoryRecordExists(db as never,'transit','t1')).toBe(false);
    expect(await inventoryRecordExists(db as never,'landed-cost','t1')).toBe(false);
    for(const target of ['stock_count','landed_cost','inventory_lot','inventory_transit','inventory_transfer'] as const)
      expect(await inventoryAttachmentImage(db as never,'company',target,'source-1')).toBeNull();
    expect(bodies.map(x=>x.kind)).toEqual([
      INVENTORY_RD_SCHEMA_READY_INITIAL,INVENTORY_RD_SCHEMA_READY_MANUFACTURING,INVENTORY_RD_SCHEMA_READY_POS,
      INVENTORY_RD_RECORD_EXISTS_TRANSFER,INVENTORY_RD_RECORD_EXISTS_TRANSIT,INVENTORY_RD_RECORD_EXISTS_LANDED_COST,
      INVENTORY_RD_ATTACHMENT_IMAGE_STOCK_COUNT,INVENTORY_RD_ATTACHMENT_IMAGE_LANDED_COST,INVENTORY_RD_ATTACHMENT_IMAGE_LOT,
      INVENTORY_RD_ATTACHMENT_IMAGE_TRANSIT,INVENTORY_RD_ATTACHMENT_IMAGE_TRANSFER,
    ]);
    expect(bodies.map(x=>x.values)).toEqual([
      [],[],[],['t1'],['t1'],['t1'],
      ['source-1','company'],['source-1','company'],['source-1','company'],['source-1','company'],['source-1','company'],
    ]);
    expect(bound.reduce((total,values)=>total+values.length,0)).toBe(13);
    expect(bodies.every(x=>!String(x).match(/SELECT|FROM inventory_/i))).toBe(true);
  });

  it('plans the transfer and transit purchase sources with the unchanged five binds',async()=>{
    const bodies=stub([]),{db}=fakeDb([{id:'t1'}]);
    await transferPurchaseSource(db as never,actor as never,{kind:'transfer',id:'t1'});
    await transferPurchaseSource(db as never,actor as never,{kind:'transit',id:'t1'});
    expect(bodies.map(x=>x.kind)).toEqual([INVENTORY_RD_TRANSFER_PURCHASE_SOURCE,INVENTORY_RD_TRANSIT_PURCHASE_SOURCE]);
    for(const body of bodies) expect(body.values).toEqual(['t1','company','branch','branch','branch']);
  });

  it('plans the commerce lot records read with the three owner binds',async()=>{
    const bodies=stub([]),{db}=fakeDb([{id:'lot-1'}]);
    const result=await commerceEntrypointInventoryFacts(db as never).lotRecords('company','branch');
    expect(result.results).toEqual([{id:'lot-1'}]);
    expect(bodies.map(x=>x.kind)).toEqual([INVENTORY_RD_COMMERCE_LOT_RECORDS]);
    expect(bodies.map(x=>x.values)).toEqual([['company','branch','branch']]);
  });

  it('executes the attachment owner guard through the native guard plan',async()=>{
    const urls:string[]=[],bodies=stub(urls),{db}=fakeDb([]);
    const guard=attachmentServiceInventoryFacts(db as never).versionGuard('command-key-1','stock_count','count-1',actor,7,2);
    expect(guard).not.toBeNull();
    await guard!.withContext({db:db as never,companyId:'company'}).run();
    expect(bodies.map(x=>x.kind)).toEqual([INVENTORY_GUARD_ATTACHMENT_OWNER_COUNTS]);
    expect(bodies.map(x=>x.values)).toEqual([['count-1','company',7]]);
    expect(bodies.map(x=>x.operation)).toEqual(['attachment-owner-2']);
    expect(urls[0]).toContain('/guard-plan');
  });

  it('deleted the fixed TS SQL and referenced the owner plans',()=>{
    const tails=readFileSync(`${root}/modules/inventory/server/src/adapters/read-tail-sql.ts`,'utf8');
    for(const retired of ['schemaReadySql','recordIdExistsSql','attachmentOwnerVersionGuardSql','jsonbImageSql','childLineOwnerExistsSql','attachmentLotIdsSql'])
      expect(tails,retired).not.toContain(retired);
    const attachment=readFileSync(`${root}/modules/inventory/server/src/adapters/attachment-read-sources.ts`,'utf8');
    expect(attachment).not.toContain('SELECT jsonb_build_object');
    expect(attachment).not.toContain('database.prepare(statement(target))');
    const transfer=readFileSync(`${root}/modules/inventory/server/src/adapters/transfer-purchases.ts`,'utf8');
    expect(transfer).not.toContain('FROM inventory_transfers\n  WHERE id=?');
    expect(transfer).toContain('INVENTORY_RD_TRANSFER_PURCHASE_SOURCE');
    const commerce=readFileSync(`${root}/modules/inventory/server/src/adapters/commerce-entrypoint-facts.ts`,'utf8');
    expect(commerce).not.toContain('SELECT DISTINCT l.id');
    expect(commerce).toContain('INVENTORY_RD_COMMERCE_LOT_RECORDS');
    const rust=readFileSync(`${root}/modules/inventory/server/src/adapters/native_command_sql.rs`,'utf8');
    for(const kind of [
      'inventory_rd_attachment_image_stock_count','inventory_rd_attachment_image_landed_cost','inventory_rd_attachment_image_lot',
      'inventory_rd_attachment_image_transit','inventory_rd_attachment_image_transfer','inventory_rd_schema_ready_initial',
      'inventory_rd_schema_ready_manufacturing','inventory_rd_schema_ready_pos','inventory_rd_transfer_purchase_source',
      'inventory_rd_transit_purchase_source','inventory_rd_record_exists_transfer','inventory_rd_record_exists_transit',
      'inventory_rd_record_exists_landed_cost','inventory_rd_commerce_lot_records','inventory_guard_attachment_owner_counts',
      'inventory_guard_attachment_owner_transfers','inventory_guard_attachment_owner_transit',
      'inventory_guard_attachment_owner_lots','inventory_guard_attachment_owner_landed_costs',
    ]) expect(rust).toContain(kind);
  });
});
