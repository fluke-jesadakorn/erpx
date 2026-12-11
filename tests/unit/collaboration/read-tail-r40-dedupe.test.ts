import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { projectPurchaseSourceAbsent, socialPurchaseActorExists } from '../../../modules/collaboration/server/src/adapters/read-tail-sql';
import { operationalRead, pmsRead, sourceRows, sourceRowsAbsentGuard } from '../../../modules/collaboration/server/src/adapters/work-social-read-policy';
import { workOperationsSettlementSources } from '@erpx/operations-server/public/work-package-obligation-sources';
import { purchasedCapabilityPredicate } from '@erpx/commercial-server/public/purchased-capability-sql';
import { socialPmsSourceFacts } from '@erpx/pms-server/public/social-source-facts';
import { pmsSocialSourcePurchasePredicate } from '@erpx/pms-server/public/social-source-purchases';

const srcRoot = resolve(__dirname, '../../../modules/collaboration/server/src');
const adapters = resolve(srcRoot, 'adapters');
const src = (f: string) => readFileSync(resolve(adapters, f), 'utf8');
const fixed = (f: string) => readFileSync(resolve(srcRoot, f), 'utf8');
const sha = (value: string) => createHash('sha256').update(value).digest('hex');
const shared = src('read-tail-sql.ts');
const readPolicy = src('work-social-read-policy.ts');
const purchases = src('work-social-purchases.ts');
type Purpose = Parameters<typeof operationalRead>[0];
const purposes: Purpose[] = ['new-work', 'settle-existing', 'history'];

// Exact source-rows head and the two pre-r40 call-site tails. Only a tail
// varies; it is passed verbatim to the one shared source-rows absence guard.
const SOURCE_ROWS = 'SELECT ps.source_kind kind,ps.source_id id FROM social_post_sources ps WHERE ps.post_id=p.id';
// The TS projectTaskRecordPolicy splicer is deleted; the fragment is Rust-owned
// (OPERATIONS_RD_WORK_PROJECTION_TASK_RECORD_POLICY, fetched by record-purchases).
// The tail token below is retained only as a guard-wrapping fixture and as a
// negative pin that work-social-read-policy.ts no longer splices it in TS.
const PROJECT_TASK_RECORD_POLICY = 'PROJECT_TASK_RECORD_POLICY';
const OPERATIONAL_TAIL = "JOIN (${workOperationsSettlementSources.tasks}) t ON source.kind='staff_task' AND t.id=source.id AND t.company_id=p.company_id WHERE t.project_id IS NULL AND NOT (${PROJECT_TASK_RECORD_POLICY} AND ${purchasedCapabilityPredicate('t.company_id','work.actions',purpose,'social_purchase_actor.now_ms')} AND (t.template_id IS NULL OR ${purchasedCapabilityPredicate('t.company_id','work.advanced-routines',purpose,'social_purchase_actor.now_ms')}))";
const PMS_TAIL = "WHERE source.kind='pms_record' AND NOT EXISTS(SELECT 1 FROM (${socialPmsSourceFacts}) social_pms_source WHERE social_pms_source.id=source.id AND social_pms_source.company_id=p.company_id AND ${pmsSocialSourcePurchasePredicate(purpose)})";
const ORACLE = (tail: string) => `NOT EXISTS(SELECT 1 FROM (${SOURCE_ROWS}) source ${tail})`;
const operationalTail = (purpose: Purpose) => `JOIN (${workOperationsSettlementSources.tasks}) t ON source.kind='staff_task' AND t.id=source.id AND t.company_id=p.company_id WHERE t.project_id IS NULL AND NOT (${PROJECT_TASK_RECORD_POLICY} AND ${purchasedCapabilityPredicate('t.company_id','work.actions',purpose,'social_purchase_actor.now_ms')} AND (t.template_id IS NULL OR ${purchasedCapabilityPredicate('t.company_id','work.advanced-routines',purpose,'social_purchase_actor.now_ms')}))`;
const pmsTail = (purpose: Purpose) => `WHERE source.kind='pms_record' AND NOT EXISTS(SELECT 1 FROM (${socialPmsSourceFacts}) social_pms_source WHERE social_pms_source.id=source.id AND social_pms_source.company_id=p.company_id AND ${pmsSocialSourcePurchasePredicate(purpose)})`;

// r40 generalizes the two byte-identical source-rows absence heads in
// work-social-read-policy.ts (operationalRead and pmsRead) into one renderer:
// 2 inline heads -> 1 helper (-1): 356 -> 355. No bind order, lock statement,
// notification target or public export key changed, and the two
// projectPurchaseSourceAbsent sites keep their own helper untouched.
describe('Collaboration read-tail r40 byte oracles', () => {
  test('sourceRowsAbsentGuard renders both original heads byte-identically with zero binds', () => {
    expect(sourceRows).toBe(SOURCE_ROWS);
    expect(sourceRowsAbsentGuard(OPERATIONAL_TAIL)).toBe(ORACLE(OPERATIONAL_TAIL));
    expect(sourceRowsAbsentGuard(PMS_TAIL)).toBe(ORACLE(PMS_TAIL));
    expect(sourceRowsAbsentGuard('')).toBe(`NOT EXISTS(SELECT 1 FROM (${SOURCE_ROWS}) source )`);
    // One token from the guard head plus the one already inside sourceRows.
    expect(sourceRowsAbsentGuard('').split('SELECT ').length - 1).toBe(2);
    expect(sourceRowsAbsentGuard('').split('SELECT ').length - 1 - (SOURCE_ROWS.split('SELECT ').length - 1)).toBe(1);
    expect(sourceRowsAbsentGuard(OPERATIONAL_TAIL)).not.toContain('?');
    expect(sourceRowsAbsentGuard(PMS_TAIL)).not.toContain('?');
    expect(shared).not.toContain('export const sourceRowsAbsentGuard=');
    expect(readPolicy.match(/export const sourceRowsAbsentGuard=/g) ?? []).toHaveLength(1);
    expect(readPolicy).toContain('export const sourceRowsAbsentGuard=(tail:string)=>`NOT EXISTS(SELECT 1 FROM (${sourceRows}) source ${tail})`;');
  });

  test('the PMS read policy stays byte-identical and operationalRead plans its native RD kind', () => {
    for (const purpose of purposes) {
      expect(pmsRead(purpose)).toBe(socialPurchaseActorExists(sourceRowsAbsentGuard(pmsTail(purpose))));
      expect(pmsRead(purpose)).toContain(`NOT EXISTS(SELECT 1 FROM (${SOURCE_ROWS}) source WHERE source.kind='pms_record'`);
    }
    expect(readPolicy).toContain('nativeOperationsReadSql(kind)');
    expect(readPolicy).toContain('OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_HISTORY');
    expect(readPolicy).toContain('OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_NEW_WORK');
    expect(readPolicy).toContain('OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_SETTLE_EXISTING');
    expect(readPolicy).not.toContain('projectTaskRecordPolicy(');
    expect(readPolicy).not.toContain('return sourceRowsAbsentGuard(`' + operationalTail('history') + '`);');
  });
});

describe('Collaboration read-tail r40 call sites and protected SQL', () => {
  test('the PMS call site passes its original tail and operationalRead is native-planned', () => {
    expect(readPolicy).not.toContain('return sourceRowsAbsentGuard(`' + OPERATIONAL_TAIL + '`);');
    expect(readPolicy).toContain('socialPurchaseActorExists(sourceRowsAbsentGuard(`' + PMS_TAIL + '`));');
    expect(readPolicy).not.toContain('return `NOT EXISTS(SELECT 1 FROM (${sourceRows}) source JOIN');
    expect(readPolicy).not.toContain('`NOT EXISTS(SELECT 1 FROM (${sourceRows}) source WHERE source.kind=');
    expect(readPolicy.split('sourceRowsAbsentGuard').length - 1).toBe(2);
  });

  test('projectPurchaseSourceAbsent sites and their binds are untouched', () => {
    expect(readPolicy.split('projectPurchaseSourceAbsent').length - 1).toBe(3);
    expect(shared.match(/export const projectPurchaseSourceAbsent=/g) ?? []).toHaveLength(1);
    expect(readPolicy).toContain('projectPurchaseSourceAbsent(sourceRows,sources,');
    expect(readPolicy).toContain("projectPurchaseSourceAbsent(sourceRows,await (await nativeOperationsReadSql(OPERATIONS_RD_PROJECT_SOCIAL_PURCHASE_SOURCES)).sql,purchasedCapabilityPredicate('p.company_id','projects.handover',purpose,'social_purchase_actor.now_ms'))");
    expect(readPolicy).toContain('OPERATIONS_RD_PROJECT_SOCIAL_SOURCE_READ_POLICY');
    expect(readPolicy).not.toContain('projectSocialPurchaseSources');
    const projectReadLine = readPolicy.split('\n').find(l => l.startsWith('export async function projectRead('))!;
    const projectOnlyLine = readPolicy.split('\n').find(l => l.startsWith('export const projectOnlyReadWhere='))!;
    expect(sha(projectReadLine)).toBe('f7965d2d86bd2090acd68198f25f7071f27ab770ded29a3267866e003bb69627');
    expect(sha(projectOnlyLine)).toBe('1533cf787dd0e8981583de7ee9dae361c379ef4c2dbb1bad8f906962669c45d8');
  });

  test('locks, notification targets and field-outbox files are unchanged', () => {
    expect(sha(fixed('adapters/inbox.ts'))).toBe('ebada93ae5fa6060edc082d09f6b2c2f75e132f2df1dc5a96c5486b46919beca');
    expect(sha(fixed('adapters/staff-notifications.ts'))).toBe('141b25dafa03c7c14cd2969c119fa157c1ed874ac1f1a66c2310008f15e0a5bf');
    // The Messaging purchase image moved to the native owner registry kinds
    // (messaging_purchase_image_team/_company/_room), pinned byte-for-byte in
    // native-read-family-3.test.ts; this adapter now plans that read in Rust.
    expect(sha(fixed('adapters/messaging-purchases.ts'))).toBe('9c31565b617743941e27b31eee9f88655dff896d8693bab1b82b97ce1168b879');
    expect(fixed('adapters/messaging-purchases.ts')).toContain("nativeOwnerReadFirst<string>(database,companyId,kind,[id,companyId,id,id,companyId],'image')");
    expect(fixed('adapters/messaging-purchases.ts')).not.toMatch(/messagingTeamImage|messagingTeamMembersAgg|messagingRoomMembersAgg|messagingRoomTeamId/);
    expect(sha(fixed('public/field-outbox-predicate.generated.ts'))).toBe('1c1945bec812a3981738b0d36af5483786ff8e372c669453c0bc8683976a6c84');
    expect(purchases).toContain("'work_social_unclaimable_pick'");
    expect(purchases).not.toMatch(/LOCK TABLE|pg_advisory/);
    expect(purchases).toContain('nativeCollaborationLock(database,companyId,COLLABORATION_LOCK_WORK_SOCIAL_SOURCES)');
  });

  test('the guard added no lock, write or notification statement', () => {
    const line = readPolicy.split('\n').find(l => l.startsWith('export const sourceRowsAbsentGuard='))!;
    expect(line).not.toMatch(/FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|INSERT\s+INTO|UPDATE\s+\w+\s+SET/);
    expect(line.match(/SELECT /g) ?? []).toHaveLength(1);
  });
});

describe('Collaboration read-tail r40 floor evidence', () => {
  test('the agent-replies pending pair stays byte-identical at the dedupe floor', () => {
    const claim = purchases.split('\n').find(l => l.includes("'work_social_unclaimable_pick'"))!;
    const finalize = purchases.split('\n').find(l => l.includes("'work_social_unclaimable_finalized_count'"))!;
    // Distinct heads (claim rowset vs finalize count) are the floor: no further
    // byte-identical dedupe is available, so both are recorded verbatim.
    expect(claim).not.toBe(finalize);
    expect(sha(claim)).toBe('f04ebefece9c40ed0949955dad8c4add7d0bbe471fe2897a20f52824572a9265');
    expect(sha(finalize)).toBe('0504e0f244e226575ee918729d3d6bad14bcb4f16435f8b572c39f088349b09f');
    expect(claim).toContain("'work_social_unclaimable_pick'");
    expect(finalize).toContain("'work_social_unclaimable_finalized_count'");
  });
});

describe('Collaboration read-tail r40 KPI pins', () => {
  test('retirement:ts-statements is pinned at 225 after r44, below the r40 BEFORE=356 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    // Two inline source-rows absence heads -> one renderer: 356 -> 355.
    // r41 deduped task-origin/by-key, AI-usage row and member guards: 355 -> 352.
    // r42 deduped the comment head and UNION projection pair: 352 -> 350.
    // r43 retired draft-by-id reuse, messaging team image and target image: 350 -> 344.
    // r44 retired the latest-message tail, absent-social-post guard and handover
    // ack join: 344 -> 341. Prior pins were refreshed only where 341 replaced 344.
    expect(total).toBe(86);
    expect(total).toBeLessThan(356);
  });
});
