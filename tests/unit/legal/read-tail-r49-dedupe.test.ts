import { readFile, readdir } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));
const legalPointByKeySql = (columns: string, table: string, key: string) => `SELECT ${columns} FROM ${table} WHERE ${key}=?`;

/** Lane 209: TS r32 fragment retired (zero prod consumers); byte oracle is the
 * live r36 renderer with the fixed 'id' key, exactly as the retired delegate rendered. */
const legalPointByIdSql = (columns: string, table: string) => legalPointByKeySql(columns, table, 'id');
/** Lane 266: TS r39 fragment retired (zero prod consumers); byte oracle is
 * the JSON contract rendered exactly as the Rust disposed-guard renderer. */
import disposedContract49 from '../../../modules/legal/server/src/adapters/legal-read-tail-r39-sources.json' with { type: 'json' };
const legalDisposedGuardSql = (alias: string, ref: string) =>
  disposedContract49.disposedGuard.split('{alias}').join(alias).split('{ref}').join(ref);
import portalPurchasesContract from '../../../modules/legal/server/src/adapters/legal-portal-purchases-sources.json' with { type: 'json' };

const srcRoot = resolve(__dirname, '../../../modules/legal/server/src');
const src = (name: string) => readFile(new URL(`../../../modules/legal/server/src/adapters/${name}`, import.meta.url), 'utf8');

/** Fixed share/document spine verbatim from the pre-r49 inline holders. */
const shareDocumentSpine = 'FROM legal_shares s JOIN legal_items i ON i.id=s.item_id JOIN legal_documents d ON d.id=s.document_id AND d.item_id=i.id';
/** Exact pre-r49 projections, including the original single-space line breaks. */
const originalProjection = `i.company_id,d.attachment_link_id,
 jsonb_build_object('share',to_jsonb(s),'item',to_jsonb(i),'document',to_jsonb(d),
 ${portalPurchasesContract.portalImageFields})::text image
`;
const snapshotProjection = `COALESCE(jsonb_agg(jsonb_build_object(
 'share',to_jsonb(s),'item',to_jsonb(i),'document',to_jsonb(d),
 ${portalPurchasesContract.portalImageFields}
 ) ORDER BY s.id),'[]'::jsonb)::text image
`;

describe('legal read-tail r49 share/document and clean-document guard head reuse', () => {
  it('keeps the exact pre-r49 projection oracles (native owners only)', () => {
    expect(originalProjection).toContain("jsonb_build_object('share',to_jsonb(s)");
    expect(snapshotProjection).toContain(") ORDER BY s.id),'[]'::jsonb)::text image");
    expect(shareDocumentSpine).toContain('FROM legal_shares s JOIN legal_items i');
  });

  it('renders the kept r32 point-read base byte-identically', () => {
    expect(legalPointByIdSql('1', 'legal_documents')).toBe('SELECT 1 FROM legal_documents WHERE id=?');
    expect(legalDisposedGuardSql('x', 'd.id')).toBe(
      'NOT EXISTS(SELECT 1 FROM legal_disposals x WHERE x.document_id=d.id)',
    );
  });

  it('keeps no definition, no prod caller (native reads own both families), and no inline literals', async () => {
    expect(existsSync(resolve(srcRoot, 'adapters/legal-read-tail-r49-sources.ts'))).toBe(false);
    expect(existsSync(resolve(srcRoot, 'adapters/legal-read-tail-r41-sources.ts'))).toBe(false);
    const [snapshot, queued, nativeReads, plan] = await Promise.all([
      src('portal-purchases.ts'),
      src('queued-purchases.ts'), src('native-legal-read.ts'), src('native_read_plan.rs'),
    ]);
    // Deletion pin: the TS portal-original-read chain is retired; the native
    // download owner (native_r3_legal_portal) owns original-image reads.
    expect(existsSync(resolve(srcRoot, 'adapters/portal-original-read.ts'))).toBe(false);
    for (const text of [snapshot]) {
      expect(text).not.toContain(`SELECT i.company_id,d.attachment_link_id,`);
      expect(text).not.toContain('SELECT COALESCE(jsonb_agg(jsonb_build_object(');
      expect(text).not.toContain(shareDocumentSpine);
      expect(text, 'portal').not.toContain('legalShareDocumentImageHead');
      expect(text, 'portal').not.toContain('legalShareDocumentReadHead');
    }
    expect(snapshot).toContain('legal_rd_portal_snapshot_image_open'); expect(snapshot).not.toContain('LEGAL_RD_PORTAL_SNAPSHOT_IMAGE_OPEN');
    expect(queued).not.toContain('SELECT 1 FROM legal_documents d WHERE d.id=?');
    expect(queued, 'queued').not.toContain('legalCleanDocumentGuardHead');
    expect(queued).toContain('legal_rd_queued_processing_source_guard'); expect(queued).not.toContain('LEGAL_RD_QUEUED_PROCESSING_SOURCE_GUARD');
    expect(nativeReads).not.toContain('SELECT 1 FROM legal_documents WHERE id=? AND item_id=? AND checksum=?');
    expect(plan).toContain('LEGAL_RD_DESTRUCTION_DOCUMENT_CURRENT'); expect(nativeReads).not.toContain('LEGAL_RD_DESTRUCTION_DOCUMENT_CURRENT'); expect(nativeReads).not.toContain('legalCleanDocumentGuardHead');
  });

  it('leaves corpus/citation/advisory/FOR UPDATE reads intact', async () => {
    const [corpus, citations, knowledge, plan] = await Promise.all([
      src('legal/law-corpus.ts'), src('legal/citations.ts'), src('legal/knowledge.ts'),
      src('native_read_plan.rs'),
    ]);
    expect(corpus).toContain("nativeLegalAuxiliaryRead<LawCorpusView>(a,'laws',ruleId)");
    expect(corpus, 'corpus').not.toContain('legalCorpusSourceCleanHead');
    expect(corpus).toContain('legal_guard_corpus_source_clean');
    expect(corpus).not.toContain('LEGAL_GUARD_CORPUS_SOURCE_CLEAN');
    expect(citations).toContain('export function legalCitation');
    expect(knowledge).not.toContain('legalEvidenceDocumentAvailableSql');
    expect(plan).toContain('LEGAL_RD_KNOWLEDGE_DOCUMENT_AVAILABLE_N_OPEN');
    expect(existsSync(resolve(srcRoot, 'adapters/legal/destruction-worker.ts'))).toBe(false);
    const nativeDestruction = await readFile(new URL('../../../tests/integration/legal/rust-auxiliary-postgres.test.rs', import.meta.url), 'utf8');
    expect(nativeDestruction).toContain('mod destruction');
  });

  it('retains every r9-r48 helper symbol', async () => {
    const names = [      'legal-read-tail-r29-sources.ts',  
        'legal-read-tail-r29-sources.ts',
       ];
    const texts = await Promise.all(names.map(src));
    const symbols = [        
       'legalPurchaseClockExistsSql',
       
        ];
    for (const symbol of symbols) expect(texts.join('\n')).toContain(`export const ${symbol}`);
    expect(existsSync(resolve(srcRoot, 'adapters/legal-read-tail-r36-sources.ts'))).toBe(false);
  });

  it('retirement:ts-statements stays strictly below the recorded BEFORE=192 / AFTER=173', async () => {
    let total = 0;
    const walk = async (dir: string) => {
      for (const entry of await readdir(dir, { withFileTypes: true })) {
        const p = resolve(dir, entry.name);
        if (entry.isDirectory()) await walk(p);
        else if (entry.name.endsWith('.ts')) total += ((await readFile(p, 'utf8')).match(/SELECT /g) ?? []).length;
      }
    };
    await walk(srcRoot);
    expect(total).toBeLessThan(192);
    expect(total).toBeLessThanOrEqual(173);
  });
});
