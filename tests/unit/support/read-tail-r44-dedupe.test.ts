import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';

const srcRoot = resolve(__dirname, '../../../modules/support/server/src');
const src = (name: string) => readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
const totalSelects = () => {
  let total = 0;
  for (const rel of readdirSync(srcRoot, { recursive: true })) {
    if (!String(rel).endsWith('.ts')) continue;
    total += readFileSync(resolve(srcRoot, String(rel)), 'utf8').match(/SELECT /g)?.length ?? 0;
  }
  return total;
};

describe('Support read-tail r44 bound-row image aggregate retirement', () => {
  test('the retired renderer file is gone and no source imports it', () => {
    expect(existsSync(resolve(srcRoot, 'adapters/read-tail-r44-sql.ts'))).toBe(false);
    for (const name of readdirSync(resolve(srcRoot, 'adapters'))) {
      if (!name.endsWith('.ts')) continue;
      const text = readFileSync(resolve(srcRoot, 'adapters', name), 'utf8');
      expect(text, name).not.toContain('read-tail-r44-sql');
      expect(text, name).not.toContain('readTailR44ImageAggregateSql');
    }
  });

  test('the image aggregate is now a complete native read kind', () => {
    const registry = src('native_support_read_sql.rs');
    expect(registry).toContain('pub const RD_TICKET_PORTAL_IMAGE_FULL: &str = "support_rd_ticket_portal_image_full";');
    expect(registry).toContain('pub const RD_TICKET_PORTAL_IMAGE_CORE: &str = "support_rd_ticket_portal_image_core";');
    expect(registry).toContain('WITH selected AS(SELECT * FROM support_ticket_portal_bindings WHERE id IN (SELECT jsonb_array_elements_text(?::jsonb)))');
    expect(registry).toContain('const FRAGMENTS: &[NativeSupportReadFragment] = &[');
    expect(existsSync(resolve(srcRoot, 'adapters/ticket-portal-image-sql.ts'))).toBe(false);
    const sources = src('ticket-portal-sources.ts');
    expect(sources).toContain('SUPPORT_RD_TICKET_PORTAL_IMAGE_FULL');
    expect(sources).toContain('SUPPORT_RD_TICKET_PORTAL_IMAGE_CORE');
    expect(sources).not.toContain('portalImageSelectedCte');
  });

  test('locks, advisory, eligibility wrappers and r18-r43 helpers stay native', () => {
    const registry = src('native_support_read_sql.rs');
    const bridge = src('native-support-read.ts');
    expect(registry).toContain('assert_eq!(STATEMENTS.len(), 65);');
    expect(bridge).toContain('SUPPORT_RD_TICKET_PORTAL_UNIT_LOCKS');
    expect(bridge).toContain('SUPPORT_RD_TICKET_PORTAL_COMPANY_LOCK');
    expect(bridge).toContain('SUPPORT_RD_TICKET_WORK');
    expect(bridge).toContain('SUPPORT_RD_INCIDENT_WORK');
    expect(bridge).toContain('SUPPORT_RD_EVIDENCE_ELIGIBILITY');
    expect(bridge).toContain('SUPPORT_GD_EVIDENCE_OWNER');
    const ticket = src('support-ticket-read.ts');
    expect(ticket).toContain('SELECT id FROM support_tickets WHERE id=? AND company_id=? FOR SHARE');
    const unit = src('ticket-portal-unit.ts');
    expect(unit).toContain('SUPPORT_RD_TICKET_PORTAL_UNIT_LOCKS');
    expect(unit).toContain('SUPPORT_RD_TICKET_PORTAL_COMPANY_LOCK');
    expect(src('support-evidence.ts')).toContain('nativeSupportGuard');
    expect(src('eligibility-projection-sources.ts')).toContain('supportEligibleFlagSql');
    expect(src('service-access.ts')).toContain('SUPPORT_RD_SERVICE_MEMBER');
    expect(src('read-tail-r43-sql.ts')).toContain('readTailR43ColumnsFromSql =');
  });

  test('retirement:ts-statements drops from the r11 AFTER=24 to 18 with the retained r43/r45 renderers', () => {
    // readTailR43ColumnsFromSql and readTailR45AssignmentExistsSql stay
    // retained under retire.support.read-tail-r43-r45-renderers (2 tokens).
    expect(totalSelects()).toBe(18);
    expect(totalSelects()).toBeLessThan(24);
  });
});
