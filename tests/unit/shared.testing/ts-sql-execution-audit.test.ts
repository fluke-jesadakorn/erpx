import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, test } from 'vitest';
import { audit } from '../../../scripts/testing/ts-sql-execution-audit';

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

function fixture() {
  const root = mkdtempSync(join(tmpdir(), 'erpx-ts-sql-audit-'));
  roots.push(root);
  const src = join(root, 'modules/demo/server/src');
  mkdirSync(src, { recursive: true });
  const write = (name: string, text: string) => writeFileSync(join(src, name), text);
  write('contract.json', JSON.stringify({ head: 'SELECT id FROM demo WHERE company_id=?' }));
  write('renderer.ts', "import contract from './contract.json' with { type: 'json' };\nexport const head = () => contract.head;\n");
  write('caller.ts', "import { head } from './renderer';\nexport const read = (db: { prepare(sql: string): unknown }) => db.prepare(head());\n");
  write('literal.ts', "export const lock = (db: { prepare(sql: string): unknown }) => db.prepare('LOCK TABLE demo IN SHARE MODE');\n");
  write('native.ts', "export const read = async () => (await fetch('/native')).json();\n");
  return root;
}

describe('TypeScript SQL execution audit', () => {
  test('flags JSON-rendered and literal prepare calls but not typed native clients', () => {
    const findings = audit(fixture());
    expect(findings.map(row => [row.path, row.kind])).toEqual([
      ['modules/demo/server/src/caller.ts', 'json-renderer'],
      ['modules/demo/server/src/literal.ts', 'literal'],
    ]);
    expect(findings[0].line).toBe(2);
  });

  test('comments and unrelated JSON imports do not become execution findings', () => {
    const root = fixture();
    writeFileSync(join(root, 'modules/demo/server/src/caller.ts'), "import { head } from './renderer';\n// db.prepare(head())\nexport const label = 'SELECT id FROM demo';\n");
    writeFileSync(join(root, 'modules/demo/server/src/literal.ts'), "import config from './config.json';\nexport const value = config.label;\n");
    writeFileSync(join(root, 'modules/demo/server/src/config.json'), JSON.stringify({ label: 'SELECT id FROM demo' }));
    expect(audit(root)).toEqual([]);
  });
});
