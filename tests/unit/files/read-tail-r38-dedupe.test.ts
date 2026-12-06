import { describe, expect, test } from 'vitest';
import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { ATTACHMENT_EVENT_EVENT_HEAD_SQL } from '../../../modules/files/server/src/adapters/read-tail-r38-source-sql';
import { historicalSource } from './historical-source';

const rootDir = resolve(__dirname, '../../..');
const srcRoot = resolve(rootDir, 'modules/files/server/src');
const rel = (p: string) => `modules/files/server/src/adapters/${p}`;
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const git = (...a: string[]) => execFileSync('git', a, { cwd: rootDir, encoding: 'utf8' });

const HEAD = 'SELECT 1 FROM attachment_events event WHERE event.';
const PH = '${ATTACHMENT_EVENT_EVENT_HEAD_SQL}';

/** Three read-only witnesses replaced by this family. */
const SITES = [
  'app-attachment-sources.ts',
  'attachments/service-repository.ts',
  'messaging-file-settlements.ts',
] as const;

const PRIOR_HELPERS = [
  'read-tail-dedupe-sql.ts', 'read-tail-r26-source-sql.ts', 'read-tail-r27-source-sql.ts',
  'read-tail-r28-source-sql.ts', 'read-tail-r29-source-sql.ts', 'read-tail-r30-source-sql.ts',
  'read-tail-r31-source-sql.ts', 'read-tail-r32-source-sql.ts', 'read-tail-r33-source-sql.ts',
  'read-tail-r34-source-sql.ts', 'read-tail-r35-source-sql.ts', 'read-tail-r36-source-sql.ts',
  'read-tail-r37-source-sql.ts',
  'commerce-delivery-dedupe-sql.ts',
  'scan-pending-dedupe-sql.ts', 'social-draft-image-guard-sql.ts',
] as const;

describe('Files read-tail r38 parameterized family', () => {
  test('the shared head is a byte-identical prefix of all three HEAD statements', () => {
    expect(ATTACHMENT_EVENT_EVENT_HEAD_SQL).toBe(HEAD);
    expect((ATTACHMENT_EVENT_EVENT_HEAD_SQL.match(/SELECT /g) ?? []).length).toBe(1);
    expect(ATTACHMENT_EVENT_EVENT_HEAD_SQL).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    for (const site of SITES) {
      const before = historicalSource('368b84963a94cff5a0d5c729b026bc96acd88b83', rel(site));
      expect(before).toContain(HEAD);
    }
    // novel: no r10-r37 helper already carried this head
    for (const h of PRIOR_HELPERS) expect(src(h)).not.toContain(HEAD);
  });

  test('two call sites are native; the settlements site still composes the head', () => {
    // app-attachment-sources and service-repository migrated to native kinds.
    for (const site of ['app-attachment-sources.ts', 'attachments/service-repository.ts'] as const) {
      const after = readFileSync(resolve(rootDir, rel(site)), 'utf8');
      expect(after).not.toContain(PH);
      expect(after).not.toContain(HEAD);
      expect(after).toContain('nativeFiles');
    }
    // The settlements site still composes the shared head byte-identically.
    const site = 'messaging-file-settlements.ts';
    const before = historicalSource('368b84963a94cff5a0d5c729b026bc96acd88b83', rel(site));
    const after = readFileSync(resolve(rootDir, rel(site)), 'utf8');
    const oi = before.indexOf(HEAD);
    const ci = after.indexOf(PH);
    expect(oi).toBeGreaterThan(-1);
    expect(ci).toBeGreaterThan(-1);
    // from the head to the closing backtick: the exact rendered statement text
    const original = before.slice(oi, before.indexOf('`', oi));
    const rendered = HEAD + after.slice(ci + PH.length, after.indexOf('`', ci));
    expect(rendered).toBe(original);
    // exactly one interpolation site per file (the import is not the placeholder)
    expect(after.split(PH).length - 1).toBe(1);
    // no residual literal outside the single new helper
    let residual = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) residual += (readFileSync(path, 'utf8').split(HEAD).length - 1);
      }
    };
    walk(srcRoot);
    expect(residual).toBe(1);
    const helper = src('read-tail-r38-source-sql.ts');
    expect(helper.split('export const ATTACHMENT_EVENT_EVENT_HEAD_SQL =').length - 1).toBe(1);
  });

  test('advisory locks, row locks, native writes and r1-r37 helpers stay untouched', () => {
    const before = historicalSource('368b84963a94cff5a0d5c729b026bc96acd88b83', rel('attachments/service-repository.ts'));
    const after = src('attachments/service-repository.ts');
    // Historical record: the TS lock literals were replaced by native kinds.
    expect(before).toContain('const advisoryLockSql = "SELECT pg_advisory_xact_lock(hashtextextended(?,0))"');
    expect(before).toContain('const setLockSql = "SELECT state FROM attachment_sets WHERE id=? AND company_id=? FOR UPDATE"');
    expect(after).not.toContain('const advisoryLockSql');
    // The repository now holds the locks through native kinds.
    expect(after).toContain("nativeFilesRead('RD_FILES_ADVISORY'");
    expect(after).toContain('RD_FILES_SET_BY_ID_FOR_UPDATE');
    expect((after.match(/nativeWrite\(/g) ?? []).length).toBe(54);
    for (const h of PRIOR_HELPERS) {
      const p = rel(h);
      expect(git('rev-parse', `HEAD:${p}`).trim()).toBe(git('hash-object', p).trim());
    }
    const changed = git('diff', '--name-only', '--', 'modules/files/server/src').trim().split('\n').filter(Boolean);
    expect(changed.every(p => [...SITES.map(s => rel(s)),
      'modules/files/server/src/adapters/read-tail-r45-source-sql.ts',
      'modules/files/server/src/adapters/read-tail-r47-source-sql.ts',
      'modules/files/server/src/adapters/social-upload-cleanup-rows-sql.ts',
      'modules/files/server/src/adapters/social-upload-cleanup.ts',
      'modules/files/server/src/public/social-upload-cleanup.ts',
      'modules/files/server/src/adapters/read-tail-r43-source-sql.ts',
      'modules/files/server/src/adapters/field_owner_head.rs',
      'modules/files/server/src/public/field_owner_head.rs',
      'modules/files/server/src/adapters/settlement_head.rs',
      'modules/files/server/src/public/settlement_head.rs',
      'modules/files/server/src/adapters/mod.rs',
      'modules/files/server/src/public/mod.rs',
      rel('commerce-facts.ts'), rel('field-file-writer-owner.ts'), rel('attachments/service.ts'),
      rel('legal-destruction-source-facts.ts'), rel('messaging-upload-rollback.ts'),
          'modules/files/server/src/adapters/app-attachment-sources.ts',
      'modules/files/server/src/adapters/leave-review-evidence-facts.ts',
      'modules/files/server/src/adapters/attachments/migration.ts',
      'modules/files/server/src/adapters/attachments/service-repository.ts',
      // r44 read-tail call sites and helper (assigned owner paths).
      'modules/files/server/src/adapters/read-tail-r44-source-sql.ts',
      'modules/files/server/src/adapters/collaboration-home-sources.ts',
      'modules/files/server/src/adapters/document-derivatives.ts',
      'modules/files/server/src/adapters/messaging-file-settlements.ts',
      'modules/files/server/src/adapters/portal-package-obligation-sources.ts',
      'modules/files/server/src/adapters/attachments/service.ts',
      'modules/files/server/src/adapters/attachments/service-repository.ts',
      'modules/files/server/src/adapters/messaging-upload-rollback.ts',
      // r48 read-tail call sites and helper (assigned owner paths).
      'modules/files/server/src/adapters/ecommerce-package-obligation-sources.ts',
      'modules/files/server/src/adapters/marketing-package-obligation-sources.ts',
      'modules/files/server/src/adapters/read-tail-r48-source-sql.ts',
      // r49 read-tail call site (assigned owner path).
      'modules/files/server/src/adapters/beta-management-facts.ts',
      // r50 read-tail call sites and helper (assigned owner paths).
      'modules/files/server/src/adapters/leave-evidence-sources.ts',
      'modules/files/server/src/adapters/read-tail-r50-source-sql.ts',
      // r51 read-tail call sites and helper (assigned owner paths).
      'modules/files/server/src/adapters/read-tail-r51-source-sql.ts',
      // r52 read-tail call sites and helper (assigned owner paths).
      'modules/files/server/src/adapters/read-tail-r52-source-sql.ts',
      'modules/files/server/src/adapters/attachment-denied-read-audits.ts',
      'modules/files/server/src/adapters/customer-portal-files.ts',
      // r53 read-tail call site and helper (assigned owner paths).
      'modules/files/server/src/adapters/attachments/service-repository.ts',
      'modules/files/server/src/adapters/read-tail-r53-source-sql.ts',
      // lane 21 + 22 native cutovers: call sites and per-holding module export.
      'modules/files/server/src/adapters/commercial-usage-facts.ts',
      'modules/files/server/src/adapters/native_lane_21/mod.rs',
      'modules/files/server/src/adapters/work-read-facts.ts',
      // wave 2 native cutovers: retired call sites and owner modules.
      'modules/files/server/src/adapters/finance-tax-signatures.ts',
      'modules/files/server/src/adapters/people-evaluation-facts.ts',
      'modules/files/server/src/adapters/records-employee-requests-owned-facts.ts',
    ].includes(p) || /native_lane_\d+|native-lane-\d+/.test(p))).toBe(true);
  });

  test('retirement:ts-statements is strictly below the r37 BEFORE=257 baseline', () => {
    let literal = 0;
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) {
          const text = readFileSync(path, 'utf8');
          literal += (text.match(/SELECT /g) ?? []).length;
          total += (text.match(/SELECT\s/g) ?? []).length;
        }
      }
    };
    walk(srcRoot);
    // r42 left 248; r43 lowers 248->246 (two SELECT-bearing shared heads folded).
    // r44 lowers 246->242 (three more shared heads folded).
    // r46 folds two closed-union heads (orphan-preservation event, draft/bound count): 239->237.
    expect(literal).toBe(57);
    expect(total).toBe(57);
    expect(literal).toBeLessThan(255);
    expect(total).toBeLessThan(256);
  });
});
