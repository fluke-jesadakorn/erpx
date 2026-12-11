import {describe,it,expect,vi,afterEach} from 'vitest';
import {readFileSync} from 'node:fs';
vi.mock('server-only',()=>({}));
import {nativeOperationsFragment2ReadSql,OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT_FRAG2} from '../../../modules/operations/server/src/adapters/native-operations-read';
import {scheduledFeaturePredicate} from '@erpx/pms-server/public/feature-availability';
import {engineeringVerificationContext} from '@erpx/platform-administration-server/public/engineering-verification';

const adapter=(name:string)=>readFileSync(new URL(`../../../modules/operations/server/src/adapters/${name}`,import.meta.url),'utf8');
const placeholders=(text:string)=>(text.match(/\?/g)??[]).length;
const previousNodeEnv=process.env.NODE_ENV;
const setNodeEnv=(value:string)=>{(process.env as Record<string,string|undefined>).NODE_ENV=value;};
afterEach(()=>{setNodeEnv(previousNodeEnv??'test');vi.restoreAllMocks();});

describe('work-task alert recipient production fallback retirement',()=>{
  it('removes the TS prepare, the empty-kind planner fallback and the local fragment gate from the caller',()=>{
    const queued=adapter('work-task-alert-purchases.ts');
    expect(queued).not.toContain('.prepare(');
    expect(queued).not.toContain('recipientSql');
    expect(queued).not.toContain("nativeOperationsFragment2ReadAll<{id:string;version:number}>(''");
    expect(queued).not.toContain("throw new ApiError(503,'OPERATIONS_NATIVE_READ_UNAVAILABLE','The native Operations read service is unavailable.')");
    expect(queued).not.toContain('fragmentPlaceholders');
    expect(queued).not.toContain('engineeringVerificationContext');
    // Flat census kinds stay first outside production; every other shape —
    // including all production scheduled forms — uses frag2 unconditionally,
    // with fail-closed classes enforced by the bridge and the Rust planner.
    expect(queued).toContain("process.env.NODE_ENV!=='production'");
    expect(queued).toContain('OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT_FRAG2');
    expect(queued).toContain('nativeOperationsFragment2ReadAll');
    expect(queued).toContain("scheduledFeaturePredicate('t.company_id','operations')");
  });
  it('keeps the frag2 kind registered in Rust with its three markers',()=>{
    const rust=adapter('native_operations_read_sql.rs');
    expect(rust).toContain('pub const RD_WORK_TASK_ALERT_RECIPIENT_FRAG2');
    expect(rust).toContain('READ_WORK_TASK_ALERT_RECIPIENT_FRAG2,');
    expect(rust).toContain('operations_rd_work_task_alert_recipient_frag2');
  });
  it('renders production scheduled segments fixed, semicolon-free and zero-bind',()=>{
    setNodeEnv('production');
    for(const [company,module] of [['t.company_id','operations'],['social_purchase_actor.company_id','collaboration']] as const){
      const scheduled=scheduledFeaturePredicate(company,module);
      expect(scheduled).toBeTruthy();
      expect(scheduled).not.toContain(';');
      expect(placeholders(scheduled)).toBe(0);
      // An engineering_subject segment exists only with a context present:
      // the producer invariant is now the sole admission path (the caller
      // local gate is deleted; the planner covers the remaining classes).
      if(scheduled.includes('engineering_subject'))expect(engineeringVerificationContext()).toBeTruthy();
    }
    setNodeEnv('test');
    expect(scheduledFeaturePredicate('t.company_id','operations')).toBe('TRUE');
  });
  it('sends the production scheduled segment on the frag2 wire unchanged',async()=>{
    setNodeEnv('production');
    const scheduled=scheduledFeaturePredicate('t.company_id','operations');
    const previous=process.env.ERPX_NATIVE_OPERATIONS_READ_CONFIG;
    process.env.ERPX_NATIVE_OPERATIONS_READ_CONFIG=JSON.stringify({privateBaseUrl:'http://127.0.0.1:3999',timeoutMs:1000,holdings:[{origin:'https://acme.jesadakorn.com',holdingSlug:'acme',holdingId:'h1',companyId:'company-1'}]});
    const bodies:any[]=[];
    const fetchMock=vi.spyOn(globalThis,'fetch').mockImplementation(async(_url:any,init:any)=>{
      const body=JSON.parse(String(init.body));
      bodies.push(body);
      return new Response(JSON.stringify({data:{statements:[{sql:'SELECT 1',values:body.values}]}}),{status:200,headers:{'content-type':'application/json'}});
    });
    try{
      const planned=await nativeOperationsFragment2ReadSql(OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT_FRAG2,['task-1','company-1','user-1','company-1','task-1'],'(y=?)','WITH x AS (SELECT ?)',scheduled);
      expect(planned.sql).toBe('SELECT 1');
      expect(bodies).toHaveLength(1);
      expect(bodies[0].kind).toBe('operations_rd_work_task_alert_recipient_frag2');
      expect(bodies[0].runtimeScheduled).toBe(scheduled);
      expect(bodies[0].runtimePrefix).toBe('WITH x AS (SELECT ?)');
      expect(bodies[0].runtimePredicate).toBe('(y=?)');
      // Unsafe fragments fail closed at the bridge with no planner fetch.
      await expect(nativeOperationsFragment2ReadSql(OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT_FRAG2,[],'w','p','x;y')).rejects.toMatchObject({status:503,code:'OPERATIONS_NATIVE_READ_UNAVAILABLE'});
      await expect(nativeOperationsFragment2ReadSql(OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT_FRAG2,[],'','p','TRUE')).rejects.toMatchObject({status:503,code:'OPERATIONS_NATIVE_READ_UNAVAILABLE'});
      expect(bodies).toHaveLength(1);
      // Placeholder/bind mismatch is planner-authoritative: the bridge
      // forwards the values and the Rust planner's bind-count check
      // (template binds + fragment placeholders vs values length) rejects
      // 422 OPERATIONS_REQUEST_INVALID with no statement executed; the
      // bridge surfaces the planner 4xx status (its generic code fallback
      // applies because plan() cancels the error body before reading it).
      fetchMock.mockImplementation(async(_url:any,init:any)=>{
        const body=JSON.parse(String(init.body));
        bodies.push(body);
        return new Response(JSON.stringify({error:{code:'OPERATIONS_REQUEST_INVALID',message:'Use one Operations queue read.'}}),{status:422,headers:{'content-type':'application/json'}});
      });
      await expect(nativeOperationsFragment2ReadSql(OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT_FRAG2,['only-one','two'],'(y=?)','WITH x AS (SELECT ?)','TRUE')).rejects.toMatchObject({status:422});
      expect(bodies).toHaveLength(2);
      expect(bodies[1].values).toEqual(['only-one','two']);
    }finally{
      fetchMock.mockRestore();
      if(previous===undefined)delete process.env.ERPX_NATIVE_OPERATIONS_READ_CONFIG;else process.env.ERPX_NATIVE_OPERATIONS_READ_CONFIG=previous;
    }
  });
});
