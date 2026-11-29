import {expect,it} from 'vitest';

/** The approval writer was retired when the native Legal command took over;
 * this registered suite now guards the cutover contract instead of the old TS
 * lock-ordering behaviour (owned by the native Rust approval tests). */
it('routes every approval write to native Legal and no longer exports a TS writer',async()=>{
  const approval=await import('@erpx/legal-server/public/legal/approval');
  expect(approval).not.toHaveProperty('legalApprovalCommand');
  const {nativeLegalCommandSelected}=await import('@erpx/legal-ui/lib/native-legal');
  for(const action of ['approval.open','approval.decide','approval.reroute'])
    expect(nativeLegalCommandSelected({action})).toBe(true);
});
