import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';

const adapter = (name: string) =>
  new URL(`../../../modules/marketing/server/src/adapters/${name}`, import.meta.url);

describe('marketing FOR SHARE form-asset lock native read family', () => {
  it('plans both FOR SHARE locks on the native owner lock port', async () => {
    await expect(readFile(adapter('form-asset-lock-sql.ts'), 'utf8')).rejects.toThrow();
    const form = await readFile(adapter('public-form.ts'), 'utf8');
    const submission = await readFile(adapter('public-submission.ts'), 'utf8');
    expect(form).toContain('nativeMarketingLock(MARKETING_LK_FORM_CONTENT');
    expect(submission).toContain('nativeMarketingLock(MARKETING_LK_FORM_VERSIONED');
    expect(form).not.toContain('FOR SHARE');
    expect(submission).not.toContain('FOR SHARE');
    expect(form).not.toMatch(/FROM marketing_assets WHERE id=\? AND company_id=\?/);
    expect(submission).not.toMatch(/AND version=\? AND status='active' FOR SHARE/);
  });

  it('registers both closed lock kinds on the native transport', async () => {
    const transport = await readFile(adapter('native-marketing-read.ts'), 'utf8');
    expect(transport).toContain("export const MARKETING_LK_FORM_CONTENT = 'marketing-lock-form-content';");
    expect(transport).toContain("export const MARKETING_LK_FORM_VERSIONED = 'marketing-lock-form-versioned';");
    expect(transport).toContain('  MARKETING_LK_FORM_CONTENT,\n  MARKETING_LK_FORM_VERSIONED,');
  });

  it('preserves the bind order of both lock plans', async () => {
    const form = await readFile(adapter('public-form.ts'), 'utf8');
    const submission = await readFile(adapter('public-submission.ts'), 'utf8');
    expect(form).toContain('nativeMarketingLock(MARKETING_LK_FORM_CONTENT,{assetId:refs.contentAssetId,companyId},db)');
    expect(submission).toContain('nativeMarketingLock(MARKETING_LK_FORM_VERSIONED,{assetId:row.id,companyId:row.company_id,version:row.version},db)');
  });
});
