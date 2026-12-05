import { describe, expect, test } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const src = (name: string) => readFileSync(resolve(__dirname, '../../../modules/commercial/server/src/adapters', name), 'utf8');
const domain = () => readFileSync(resolve(__dirname, '../../../modules/commercial/server/src/domain/owner_read.rs'), 'utf8');

describe('Commercial read-tail r5 receipt probe retirement', () => {
  test('every receipt/existence probe now names a native owner read kind', () => {
    expect(() => src('commercial-read-tail-r5-sources.ts')).toThrow();
    const grants = src('package-grants.ts');
    expect(grants).toContain('COMMERCIAL_RD_CHANGE_SET_EXISTS');
    expect(grants).toContain('COMMERCIAL_RD_GRANT_RECEIPT');
    expect(grants).toContain('COMMERCIAL_RD_CHANGE_SET_RECEIPT');
    expect(grants).not.toContain('receiptProbe');
    const lifecycle = src('company-package-lifecycle.ts');
    expect(lifecycle).not.toContain('receiptProbe');
    expect(lifecycle.match(/COMMERCIAL_RD_CHANGE_SET_EXISTS/g)).toHaveLength(3); // 2 calls + import
  });

  test('the retired bytes stay in the native plan registry', () => {
    expect(domain()).toContain('"package-grants.grant-receipt"');
    const rust = src('../public/native_read.rs');
    for (const sql of [
      'SELECT request_hash,after_json FROM company_package_grant_events WHERE id=?',
      'SELECT request_hash,result_json FROM company_package_change_sets WHERE id=?',
      'SELECT 1 FROM company_package_change_sets WHERE id=?',
    ]) expect(rust).toContain(sql);
  });
});
