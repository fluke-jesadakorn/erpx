import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(process.cwd(), 'modules/collaboration/server/src');

describe('Private Messaging attachment reader retirement', () => {
  it('removes both TypeScript entrypoints, package exports and plan-only kinds', () => {
    for (const directory of ['adapters', 'public'])
      expect(existsSync(resolve(root, directory, 'messaging-attachment-read.ts'))).toBe(false);

    const exports = JSON.parse(readFileSync(resolve(root, '../package.json'), 'utf8')).exports;
    expect(exports).not.toHaveProperty('./adapters/messaging-attachment-read');
    expect(exports).not.toHaveProperty('./public/messaging-attachment-read');
    const planner = readFileSync(resolve(root, 'adapters/notification_statement.rs'), 'utf8');
    expect(planner).not.toContain('"messaging_attachment_image_head" =>');
    expect(planner).not.toContain('"messaging_attachment_files" =>');
  });
});

describe('retirement:ts-statements', () => {
  it('drops 240 -> 237 with the attachment image projection retired', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const e of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, e.name);
        if (e.isDirectory()) walk(p);
        else if (e.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(root);
    expect(total).toBe(218);
    expect(total).toBeLessThan(240);
  });
});
