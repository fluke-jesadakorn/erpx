import { describe, expect, test } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { preservedObjectExistsSql } from '../../../modules/files/server/src/adapters/read-tail-r26-source-sql';

const srcRoot = resolve(__dirname, '../../../modules/files/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const rust = () => readFileSync(resolve(srcRoot, 'domain', 'files_wave1b.rs'), 'utf8');
const selectCount = (text: string) => (text.match(/SELECT\s/g) ?? []).length;

describe('Files read-tail r26 source/snapshot families', () => {
  test('preservedObjectExistsSql reproduces all three original literals byte for byte', () => {
    expect(preservedObjectExistsSql('attachment_storage_ledger', 'storage', 'p.source_id'))
      .toBe('EXISTS(SELECT 1 FROM attachment_storage_ledger storage WHERE storage.attachment_id=p.source_id AND storage.object_key=?)');
    expect(preservedObjectExistsSql('attachment_storage_ledger', 'storage', 'source.id'))
      .toBe('EXISTS(SELECT 1 FROM attachment_storage_ledger storage WHERE storage.attachment_id=source.id AND storage.object_key=?)');
    expect(preservedObjectExistsSql('attachment_derivatives', 'd', 'p.source_id'))
      .toBe('EXISTS(SELECT 1 FROM attachment_derivatives d WHERE d.attachment_id=p.source_id AND d.object_key=?)');
  });

  test('the image snapshot, orphan reconciliation and attachment projection families are native', () => {
    expect(src('publication-content-read.ts')).toContain("nativeFilesRead<string>('RD_FILES_PUBLICATION_IMAGE'");
    expect(src('support-ticket-portal-files.ts')).toContain("'RD_FILES_SUPPORT_ACCESS_IMAGE'");
    expect(src('collaboration-message-sources.ts')).toContain("'RD_FILES_COLLABORATION_MESSAGE_SOURCE'");
    expect(src('attachments/migration.ts')).toContain("native('RD_FILES_RECONCILE_SOURCES').all");
    expect(src('attachments/service-repository.ts')).toContain("native('RD_FILES_ATTACHMENT_STAR'");
  });

  test('only the Legal-consumed preserved predicate remains, defined once', () => {
    const helper = src('read-tail-r26-source-sql.ts');
    expect(helper.split('export const preservedObjectExistsSql =').length - 1).toBe(1);
    expect(helper.match(/SELECT /g) ?? []).toHaveLength(1);
    for (const retired of ['imageSnapshotSql', 'orphanReconciliationSql', 'attachmentsByIdCompanySql'])
      expect(helper).not.toContain(`export const ${retired} =`);
    const rt = src('runtime-preservation-sources.ts');
    expect(rt.match(/preservedObjectExistsSql\(/g) ?? []).toHaveLength(2);
    const minio = src('runtime-minio-preservation-sources.ts');
    expect(minio.match(/preservedObjectExistsSql\(/g) ?? []).toHaveLength(1);
  });

  test('the fixed legal preservation and quality evidence reads are planned in Rust', () => {
    expect(rust()).toContain('pub const RD_FILES_LEGAL_PRESERVATION_SOURCE: &str =');
    expect(rust()).toContain('pub const RD_FILES_QUALITY_EVIDENCE_DESCRIPTORS: &str =');
    const legal = src('legal-preservation-source-facts.ts');
    expect(legal).toContain("nativeFilesRead<{");
    expect(legal).toContain("'RD_FILES_LEGAL_PRESERVATION_SOURCE',[attachmentId, companyId], db, companyId");
    expect(legal).not.toContain('.prepare(');
    expect(legal).not.toContain('SELECT ');
    const quality = src('quality-evidence-descriptors.ts');
    expect(quality).toContain("nativeFilesReadAll<Row>('RD_FILES_QUALITY_EVIDENCE_DESCRIPTORS',[id],write,actor.companyId)");
    expect(quality).not.toContain('.prepare(');
    expect(quality).not.toContain('qualityProjectionSources');
  });

  test('locks, advisory statements, native writes and r10-r25 helpers stay untouched', () => {
    expect(src('publication-content-read.ts'))
      .toContain("await nativeFilesReadAll('RD_FILES_PUBLICATION_CONTENT_LOCK',[],database)");
    const sr = src('attachments/service-repository.ts');
    expect(sr).toContain("nativeFilesRead('RD_FILES_ADVISORY'");
    expect(sr).toContain("nativeFilesRead<{ state: string }>('RD_FILES_SET_LOCK'");
    expect(sr).toContain("nativeFilesRead<SetRow>('RD_FILES_SET_BY_ID_FOR_UPDATE'");
    expect(rust()).toContain('SELECT count(DISTINCT candidate.id)');
    const mig = src('attachments/migration.ts');
    for (const kind of ['MIG_001', 'MIG_012', 'MIG_023']) expect(mig).toContain(`nativeWrite('${kind}'`);
    tail('read-tail-dedupe-sql.ts', [
      'workforceActorScopeSql', 'scansAggSql', 'SCANS_WITNESS_SQL',
      'NO_ATTACHMENT_LINK_SQL', 'LINK_SET_ATTACHMENT_EXISTS_SQL', 'LINK_SET_ID_SELECT_SQL',
      'LINK_ATTACHMENT_SELECT_SQL', 'LINK_SET_WHERE_EXISTS_SQL', 'PACKAGE_OBLIGATION_SCOPE_SQL',
    ]);
    tail('commerce-delivery-dedupe-sql.ts', ['COMMERCE_DELIVERY_GUARD_SQL']);
    tail('social-draft-image-guard-sql.ts', ['socialDraftImageExistsSql']);
  });

  test('retirement:ts-statements stays strictly below the r26 BEFORE=290 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += selectCount(readFileSync(path, 'utf8'));
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(290);
  });
});

function tail(file: string, exports: string[]) {
  const text = src(file);
  for (const name of exports) expect(text).toContain(`export const ${name} =`);
}
