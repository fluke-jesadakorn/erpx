import { describe, it, expect, vi } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
vi.mock('server-only', () => ({}));

const src = new URL('../../../modules/manage-erpx/server/src/', import.meta.url);
const source = (relative: string) => readFileSync(new URL(relative, src), 'utf8');
const callers = [
  'adapters/attachments-finance-facts.ts',
  'adapters/beta-api.ts',
  'adapters/beta-onboarding.ts',
  'adapters/beta-team.ts',
];
const tsSources = (dir: URL): string[] =>
  readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory()
      ? tsSources(new URL(`${entry.name}/`, dir))
      : entry.name.endsWith('.ts') ? [readFileSync(new URL(entry.name, dir), 'utf8')] : [],
  );

describe('manage_erpx native owner-write no-op dedupe', () => {
  it('keeps exactly one canonical inert no-op SELECT', () => {
    const transport = source('adapters/native-owner-write.ts');
    expect(transport).toContain('const NATIVE_OWNER_WRITE_NOOP_SQL = "SELECT 1"');
    expect(transport).not.toContain('export const NATIVE_OWNER_WRITE_NOOP_SQL');
    expect(transport.match(/SELECT 1/g)).toHaveLength(1);
  });

  it('centralizes the canonical no-op inside the native owner-write transport', () => {
    const transport = source('adapters/native-owner-write.ts');
    expect(transport).toContain(
      'nativeStatement(db, { sql: NATIVE_OWNER_WRITE_NOOP_SQL, values: [] })',
    );
    expect(transport).not.toMatch(/\.prepare\(/);
    for (const file of callers) {
      const text = source(file);
      expect(text).toContain('nativeOwnerWrite(');
      expect(text).not.toContain('NATIVE_OWNER_WRITE_NOOP_SQL');
      expect(text).not.toContain('db.prepare("SELECT 1")');
    }
  });

  it('lowers the owner TS SELECT count from the recorded BEFORE=23 baseline', () => {
    const total = tsSources(src).join('\n').match(/SELECT /g)?.length ?? 0;
    expect(total).toBe(1);
    expect(total).toBeLessThan(20);
  });
});
