import { describe, expect, test, vi } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
import { qualityWorkScopeTuple } from '../../../modules/quality/server/src/adapters/quality-work-scope-sql';
import { nativeSourceWhere } from '../../../modules/quality/server/src/adapters/native-source-wrapper-sql';
import { inspectionEvidenceSource } from '../../../modules/quality/server/src/adapters/inspection-evidence-source-sql';
import { commercialOwnerProjectionSources as commerce } from '@erpx/commerce-server/public/commercial-owner-projection-sources';

const srcRoot = resolve(__dirname, '../../../modules/quality/server/src');
const read = (path: string) => readFileSync(resolve(srcRoot, path), 'utf8');

describe('quality work-scope tuple family dedupe (r16)', () => {
  const inline = [
    ['?::text company_id,?::text branch_id,NULL::text department_id', 'quality_scope', ' ',
      '(SELECT ?::text company_id,?::text branch_id,NULL::text department_id) quality_scope'],
    ['h.company_id,h.branch_id,NULL::text department_id', 'quality_calendar_scope', ' ',
      '(SELECT h.company_id,h.branch_id,NULL::text department_id) quality_calendar_scope'],
    ['?::text company_id,?::text branch_id,?::text department_id', 'workforce_actor_scope', '',
      '(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope'],
  ] as const;
  test.each(inline)('tuple %s reproduces the inline derived table byte-for-byte', (columns, alias, separator, before) => {
    expect(qualityWorkScopeTuple(columns, alias, separator)).toBe(before);
    expect(qualityWorkScopeTuple(columns, alias, separator).match(/SELECT /g)).toHaveLength(1);
  });
  test('the retained current-scope reader shares the tuple with no inline copies', () => {
    expect(read('adapters/attachment-read.ts')).not.toContain('qualityWorkScopeTuple(');
    expect(read('adapters/attachment-read.ts')).toContain('RD_ATTACHMENT_READ_CURRENT_SCOPE_PLAIN');
    expect(read('adapters/native_quality_read_sql.rs')).toContain('(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope');
    expect(read('adapters/calendar-quality-facts.ts')).not.toContain('qualityWorkScopeTuple(');
    expect(read('adapters/calendar-quality-facts.ts')).toContain('RD_CALENDAR_QUALITY_FACTS_ENFORCED');
    const purchases=read('adapters/purchases.ts');
    expect(purchases).toContain('nativeQualityPlanFirst<{allowed:boolean}>(RD_CURRENT_SCOPE');
    expect(purchases).not.toContain('qualityWorkScopeTuple(');
    expect(read('adapters/calendar-quality-facts.ts')).not.toContain('(SELECT h.company_id,h.branch_id,NULL::text department_id)');
    expect(read('adapters/attachment-read.ts')).not.toContain('FROM(SELECT ?::text company_id');
    expect(read('adapters/quality-work-scope-sql.ts').match(/SELECT /g) ?? []).toHaveLength(0);
  });
});

describe('quality native source wrapper family dedupe (r16)', () => {
  test('one parameterized wrapper reproduces both settlement source SELECTs', () => {
    expect(nativeSourceWhere('RET_ORIGINS', "native.kind='customer-return' AND native.owner_id IN (SELECT id FROM (RETURNS) returned)"))
      .toBe("SELECT native.* FROM (RET_ORIGINS) native WHERE native.kind='customer-return' AND native.owner_id IN (SELECT id FROM (RETURNS) returned)");
    expect(nativeSourceWhere('RET_HOLDS', 'native.id IN (HOLD_IDS)'))
      .toBe('SELECT native.* FROM (RET_HOLDS) native WHERE native.id IN (HOLD_IDS)');
  });
  test('ecommerce settlement sources call the wrapper with no inline native projection', () => {
    const text = read('adapters/ecommerce-package-sources.ts');
    expect(text.match(/nativeSourceWhere\(/g)).toHaveLength(2);
    expect(text).not.toContain('SELECT native.* FROM (');
    expect(read('adapters/native-source-wrapper-sql.ts').match(/SELECT /g) ?? []).toHaveLength(0);
  });
});

describe('quality executive evidence join family dedupe (r16)', () => {
  const join = `\n    FROM inventory_quality_inspections i
    JOIN inventory_quality_holds h ON h.id=i.hold_id
    JOIN (${commerce.commerce_products}) p ON p.id=h.product_id AND p.company_id=h.company_id
    JOIN (${commerce.commerce_warehouses}) w ON w.id=h.warehouse_id AND w.company_id=h.company_id`;
  const list = 'i.id,i.hold_id,i.result,i.created_at,i.reviewed_version,p.name product_name,w.name warehouse_name';
  const detail = 'i.id,i.hold_id,i.result,i.evidence,i.inspected_by,i.created_at,i.reviewed_version,\n      p.name product_name,w.name warehouse_name';
  test('one parameterized projection reproduces both inspection evidence SELECTs byte-for-byte', () => {
    expect(inspectionEvidenceSource(list)).toBe(`SELECT ${list}${join}`);
    expect(inspectionEvidenceSource(detail)).toBe(`SELECT ${detail}${join}`);
    for (const projection of [list, detail]) expect(inspectionEvidenceSource(projection)).toMatch(/^SELECT /);
  });
  test('the retained evidence reader routes through the native plan with no inline copy', () => {
    const text = read('adapters/executive-main-evidence-sources.ts');
    expect(text.match(/inspectionEvidenceSource\(/g)).toBeNull();
    expect(text).toContain('RD_HOLD_EVIDENCE_PARENT');
    expect(text).toContain('RD_INSPECTION_EVIDENCE');
    expect(text).not.toContain(`SELECT ${list}`);
    expect(text).not.toContain('SELECT i.id,i.hold_id,i.result,i.evidence,i.inspected_by');
    expect(read('adapters/inspection-evidence-source-sql.ts').match(/SELECT /g)).toHaveLength(1);
  });
});

describe('quality read-tail r16 retirement check', () => {
  test('retirement:ts-statements stays strictly below the BEFORE=75 baseline', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(srcRoot);
    expect(total).toBeLessThan(75);
    expect(total).toBe(1);
  });
  test('the three helpers are read-only and leave locks and prior families untouched', () => {
    for (const name of ['quality-work-scope-sql', 'native-source-wrapper-sql', 'inspection-evidence-source-sql']) {
      expect(read(`adapters/${name}.ts`)).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
    }
    expect(read('adapters/sales-package-sources.ts')).toContain('nativeQualityLockContract(QUALITY_LOCK_SALES_SETTLEMENT');
    expect(read('adapters/attachment-read.ts')).toContain('qualityAttachmentReadSourceLocks');
    for (const name of ['quality-child-agg-sql', 'quality-receipt-guard-sql', 'quality-lineage-recursion-sql']) {
      expect(read(`adapters/${name}.ts`).match(/SELECT /g) ?? []).toHaveLength(0);
    }
    expect(read('adapters/quality-source-rows-sql.ts').match(/SELECT /g) ?? []).toHaveLength(0); // r37 fold
  });
});
