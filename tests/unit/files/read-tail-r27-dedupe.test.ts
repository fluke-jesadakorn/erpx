import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { SELECT_ATTACHMENT_ID_SQL } from '../../../modules/files/server/src/adapters/read-tail-r27-source-sql';

const srcRoot = resolve(__dirname, '../../../modules/files/server/src');
const adapterDir = resolve(srcRoot, 'adapters');
const src = (name: string) => readFileSync(resolve(adapterDir, name), 'utf8');
const selectCount = (text: string) => (text.match(/SELECT\s/g) ?? []).length;

describe('Files read-tail r27 attachment-id retirement', () => {
  test('shared prefix is the exact byte-identical read-only literal', () => {
    expect(SELECT_ATTACHMENT_ID_SQL).toBe('SELECT a.id FROM attachments a');
    expect(Buffer.byteLength(SELECT_ATTACHMENT_ID_SQL, 'utf8')).toBe(30);
    expect(SELECT_ATTACHMENT_ID_SQL).not.toMatch(
      /INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE|pg_advisory|\bcount\s*\(/i,
    );
  });

  test('social and agent consumers are native; the remaining repository renderer composes the prefix once', () => {
    expect(src('read-tail-r27-source-sql.ts').split('SELECT_ATTACHMENT_ID_SQL =').length - 1).toBe(1);
    const home = src('collaboration-home-sources.ts');
    const agent = src('collaboration-agent-sources.ts');
    const sr = src('attachments/service-repository.ts');
    expect(home).not.toContain('${SELECT_ATTACHMENT_ID_SQL}');
    expect(agent).not.toContain('${SELECT_ATTACHMENT_ID_SQL}');
    expect(sr.match(/\$\{SELECT_ATTACHMENT_ID_SQL\}/g) ?? []).toHaveLength(1);
    for (const kind of ['RD_FILES_SOCIAL_IMAGES', 'RD_FILES_SOCIAL_PUBLISH_IMAGES', 'RD_FILES_SOCIAL_RETAINED_IMAGES'])
      expect(home).toContain(kind);
    for (const kind of ['RD_FILES_AGENT_IMAGE_SOURCE', 'RD_FILES_AGENT_LEGACY_POST_IMAGES'])
      expect(agent).toContain(kind);
  });

  test('remaining repository renderer keeps the exact read-only suffix', () => {
    const sr = src('attachments/service-repository.ts');
    expect(sr).toContain(
      `${'${SELECT_ATTACHMENT_ID_SQL}'} WHERE a.company_id IS NOT NULL AND a.legal_hold=0 AND a.source_state='available' AND NOT erpx_files_field_attachment_owned(a.id)`,
    );
  });

  test('locks, advisory statements and shared helpers remain native or defined', () => {
    expect(src('attachments/service-repository.ts')).toContain("nativeFilesRead('RD_FILES_ADVISORY'");
    const tail = src('read-tail-dedupe-sql.ts');
    for (const name of [
      'workforceActorScopeSql', 'scansAggSql', 'SCANS_WITNESS_SQL',
      'NO_ATTACHMENT_LINK_SQL', 'LINK_SET_ATTACHMENT_EXISTS_SQL', 'LINK_SET_ID_SELECT_SQL',
      'LINK_ATTACHMENT_SELECT_SQL', 'LINK_SET_WHERE_EXISTS_SQL', 'PACKAGE_OBLIGATION_SCOPE_SQL',
    ]) expect(tail).toContain(`export const ${name} =`);
    expect(src('commerce-delivery-dedupe-sql.ts')).toContain('export const COMMERCE_DELIVERY_GUARD_SQL =');
    expect(src('social-draft-image-guard-sql.ts')).toContain('export const socialDraftImageExistsSql =');
    const r26 = src('read-tail-r26-source-sql.ts');
    for (const name of ['preservedObjectExistsSql', 'imageSnapshotSql', 'orphanReconciliationSql', 'attachmentsByIdCompanySql'])
      expect(r26).toContain(`export const ${name} =`);
  });

  test('retirement:ts-statements is strictly below the r27 BEFORE=285 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += selectCount(readFileSync(path, 'utf8'));
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(285);
  });
});
