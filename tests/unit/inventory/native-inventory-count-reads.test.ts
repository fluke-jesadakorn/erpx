import {describe,it,expect,vi,beforeEach,afterEach} from 'vitest';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
vi.mock('server-only',()=>({}));
import {readScopedCount} from '../../../modules/inventory/server/src/adapters/inventory-counts';
import {INVENTORY_RD_COUNT_SCOPED,INVENTORY_RD_COUNT_LINES,INVENTORY_RD_COUNT_DECISIONS} from '../../../modules/inventory/server/src/adapters/native-inventory-read';

const root=resolve(new URL('.',import.meta.url).pathname,'../../..');
const actor={companyId:'company',branchId:'b1'} as never;

describe('native Inventory count repository reads',()=>{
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

  it('reads the scoped count through the owner kind and caller-unit binds',async()=>{
    const bodies:{kind:string;values:unknown[]}[]=[];
    vi.stubGlobal('fetch',vi.fn(async (_url:URL,init:RequestInit)=>{
      const body=JSON.parse(String(init.body)) as {kind:string;values:unknown[]};
      bodies.push(body);
      return new Response(JSON.stringify({data:{statements:[{sql:'SELECT 1',values:body.values}]}}),{status:200,headers:{'content-type':'application/json'}});
    }));
    const row={id:'count-1',status:'draft'},{db,bound}=fakeDb([row]);
    expect(await readScopedCount(db as never,actor,'count-1')).toEqual(row);
    expect(bodies.map(x=>x.kind)).toEqual([INVENTORY_RD_COUNT_SCOPED]);
    expect(bodies.map(x=>x.values)).toEqual([['count-1','company','b1','b1']]);
    expect(bound).toEqual([['count-1','company','b1','b1']]);
  });

  it('fails closed when the native read service is unavailable',async()=>{
    vi.stubGlobal('fetch',vi.fn(async ()=>new Response('down',{status:503})));
    const {db}=fakeDb([]);
    await expect(readScopedCount(db as never,actor,'count-1')).rejects.toMatchObject({status:503});
  });

  it('deleted the replaced count-line and decision SQL and kept the dynamic list read',()=>{
    const source=readFileSync(`${root}/modules/inventory/server/src/adapters/inventory-counts.ts`,'utf8');
    expect(source).not.toContain('decisionActorRowsSql');
    expect(source).not.toContain('countLineStockHeadSql');
    expect(source).toContain('INVENTORY_RD_COUNT_SCOPED');
    expect(source).toContain('INVENTORY_RD_COUNT_LINES');
    expect(source).toContain('INVENTORY_RD_COUNT_DECISIONS');
    expect(source).toContain('countListScope');
    const rust=readFileSync(`${root}/modules/inventory/server/src/adapters/native_command_sql.rs`,'utf8');
    for(const kind of [INVENTORY_RD_COUNT_SCOPED,INVENTORY_RD_COUNT_LINES,INVENTORY_RD_COUNT_DECISIONS]) expect(rust).toContain(kind);
  });
});
