import {describe,it,expect,vi,afterEach} from 'vitest';
import {readFileSync} from 'node:fs';
vi.mock('server-only',()=>({}));
import {scheduledFeaturePredicate} from '@erpx/pms-server/public/feature-availability';
import {engineeringVerificationContext} from '@erpx/platform-administration-server/public/engineering-verification';

const adapter=(name:string)=>readFileSync(new URL(`../../../modules/operations/server/src/adapters/${name}`,import.meta.url),'utf8');
const placeholders=(text:string)=>(text.match(/\?/g)??[]).length;
const previousNodeEnv=process.env.NODE_ENV;
const setNodeEnv=(value:string)=>{(process.env as Record<string,string|undefined>).NODE_ENV=value;};
afterEach(()=>{setNodeEnv(previousNodeEnv??'test');vi.restoreAllMocks();});

describe('work-task alert recipient production fallback retirement',()=>{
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
});
