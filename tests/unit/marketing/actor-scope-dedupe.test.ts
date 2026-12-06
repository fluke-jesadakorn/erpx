import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';

const adapter = (name: string) =>
  new URL(`../../../modules/marketing/server/src/adapters/${name}`, import.meta.url);

const scope = '(SELECT ?::text company_id,?::text branch_id,?::text department_id)';

describe('marketing actor-scope subquery dedupe', () => {
  it('keeps one canonical scope literal and no inline copies in consumers', async () => {
    const canonical = await readFile(adapter('marketing-actor-scope-sql.ts'), 'utf8');
    expect(canonical.match(/SELECT/g) ?? []).toHaveLength(0);

    // r68 retires the purchase, metric and attachment actor-scope guards to
    // closed owner read kinds; the remaining attachment-read witness and the
    // shared guard renderer keep their canonical scope reference.
    const purchases = await readFile(adapter('purchases.ts'), 'utf8');
    const attachments = await readFile(adapter('attachment-purchases.ts'), 'utf8');
    const metric = await readFile(adapter('metric-purchases.ts'), 'utf8');
    for (const source of [purchases, attachments, metric]) {
      expect(source).not.toContain(scope);
      expect(source).not.toContain('marketingActorScopeSql');
      expect(source).not.toContain('actorScopeAssignmentSql');
    }
    expect(purchases).toContain('MARKETING_RD_SCOPE_RECORDS_READ');
    expect(attachments).toContain('MARKETING_GUARD_FILE_AUTHORITY');
    expect(attachments).toContain('MARKETING_RD_ATTACHMENT_REVIEWER');
    expect(metric).toContain('MARKETING_RD_METRIC_SCOPE');
    const guard = await readFile(adapter('marketing-actor-scope-guard.ts'), 'utf8');
    expect(guard.match(/SELECT /g) ?? []).toHaveLength(0);
    expect(guard).toContain('marketingSelectHeadSql(');
    expect(guard).toContain("from './marketing-actor-scope-sql'");

    // The private attachment witness left this owner: the actor-scope head is
    // now an Identity Access owner port and the image reads are native
    // Marketing read kinds, so no canonical scope reference remains here.
    const read = await readFile(adapter('attachment-read.ts'), 'utf8');
    expect(read).not.toContain(scope);
    expect(read).not.toContain('marketingActorScopeSql');
    expect(read).not.toContain('marketingPointExistsSql');
    expect(read).toContain("import {identityAccessWorkforceActorScope} from '@erpx/identity-access-server/public/record-source-authority';");
    expect(read).toContain('(await identityAccessWorkforceActorScope(database,actor)).first()');
  });

  it('emits the original byte-identical scope for the canonical const', async () => {
    const { marketingActorScopeSql } = await import(
      '../../../modules/marketing/server/src/adapters/marketing-actor-scope-sql.ts'
    );
    expect(marketingActorScopeSql).toBe(scope);
  });

  it('preserves the original emitted reviewer-guard suffix and alias spacing', async () => {
    const { attachmentReviewerGuardSql } = await import(
      '../../../modules/marketing/server/src/adapters/attachment-reviewer-guard.ts'
    );
    expect(attachmentReviewerGuardSql()).toContain(` FROM ${scope} marketing_file_review`);
    expect(attachmentReviewerGuardSql('allowed')).toContain(` allowed FROM ${scope} marketing_file_review`);
  });

  it('preserves every bind site next to the shared scope', async () => {
    const purchases = await readFile(adapter('purchases.ts'), 'utf8');
    const attachments = await readFile(adapter('attachment-purchases.ts'), 'utf8');
    const metric = await readFile(adapter('metric-purchases.ts'), 'utf8');
    const read = await readFile(adapter('attachment-read.ts'), 'utf8');
    expect(purchases).toContain('nativeMarketingReadFirst<{allowed:boolean}>(kind,{assignmentId:actor.assignmentId,userId:actor.userId,role:actor.role,companyId:actor.companyId,branchId:actor.branchId,departmentId:actor.departmentId},database)');
    expect(attachments).toContain('MARKETING_GUARD_FILE_AUTHORITY,[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId]');
    expect(attachments).toContain('MARKETING_RD_ATTACHMENT_REVIEWER,{assignmentId:actor.assignmentId,userId:actor.userId,role:actor.role,companyId:actor.companyId,branchId:actor.branchId,departmentId:actor.departmentId}');
    expect(attachments).toContain('MARKETING_GUARD_ATTACHMENT_REVIEWER,[actor.assignmentId,actor.userId,actor.role,actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId]');
    expect(metric).toContain('MARKETING_RD_METRIC_SCOPE,{assignmentId:actor.assignmentId,userId:actor.userId,role:actor.role,companyId:actor.companyId,branchId:actor.branchId,departmentId:actor.departmentId}');
    // The witness bind sites moved with the head: the actor scope is read
    // through the Identity Access port and the image bytes through the two
    // native Marketing read kinds, each carrying its own closed value list.
    expect(read).toContain("nativeMarketingReadFirst<{image:string}>(target==='marketing_asset'?MARKETING_RD_ATTACHMENT_IMAGE_ASSET:MARKETING_RD_ATTACHMENT_IMAGE_CAMPAIGN,{recordId:id,companyId},database)");
    expect(read).toContain('nativeMarketingLock(MARKETING_LK_ATTACHMENT_READ,{},database)');
    expect(read).not.toContain('.bind(');
  });
});
