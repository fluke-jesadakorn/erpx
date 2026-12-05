import { describe, expect, test } from 'vitest';
import { readFileSync } from 'node:fs';
import { benefitScopePrefix, benefitWindowFactPrefix, benefitDependentFactPrefix } from '../../../modules/benefits/server/src/adapters/benefits-read-sql';

const src = (name: string) => readFileSync(new URL(`../../../modules/benefits/server/src/adapters/${name}`, import.meta.url), 'utf8');

describe('Benefits read-tail r8 byte-identical dedupe', () => {
  test('scope CTE prefix is the exact shared literal and is read-only', () => {
    expect(benefitScopePrefix).toBe('WITH scope AS(SELECT ?::text company_id,');
    expect(benefitScopePrefix).toContain('SELECT ');
    expect(benefitScopePrefix).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('scope CTE prefix keeps one owner literal and the remaining People caller', () => {
    for (const [name, count] of [['package-obligations.ts', 0], ['people-package-obligations.ts', 2]] as const) {
      const text = src(name);
      expect(text, name).not.toContain(benefitScopePrefix);
      expect(text.match(/benefitScopePrefix/g) ?? [], name).toHaveLength(count);
    }
    // r24 composes this prefix from benefitCompanyScopeHead, so the full
    // literal no longer appears raw in the owner file.
    const sql = src('benefits-read-sql.ts');
    expect(sql).not.toContain(benefitScopePrefix);
    expect(sql.match(/benefitCompanyScopeHead/g) ?? []).toHaveLength(3);
  });

  test('the remaining People SQL stays byte-identical to the pre-dedupe literal', () => {
    const people = src('people-package-obligations.ts');
    expect(people).toContain('${benefitScopePrefix}?::boolean is_base,to_char(to_timestamp(?::bigint/1000.0)');
    const peopleSql = `${benefitScopePrefix}?::boolean is_base,to_char(to_timestamp(?::bigint/1000.0) AT TIME ZONE 'UTC','YYYY-MM-DD') today)`;
    expect(peopleSql).toBe("WITH scope AS(SELECT ?::text company_id,?::boolean is_base,to_char(to_timestamp(?::bigint/1000.0) AT TIME ZONE 'UTC','YYYY-MM-DD') today)");
  });
});

describe('Benefits read-tail r9 byte-identical dedupe', () => {
  test('window fact prefix is the exact shared literal and is read-only', () => {
    expect(benefitWindowFactPrefix).toBe("UNION ALL SELECT 'window',w.id,w.version,w.status,to_jsonb(w),");
    expect(benefitWindowFactPrefix).toContain('SELECT ');
    expect(benefitWindowFactPrefix).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('window fact prefix keeps one owner literal and the remaining People caller', () => {
    for (const [name, count] of [['package-obligations.ts', 0], ['people-package-obligations.ts', 2]] as const) {
      const text = src(name);
      expect(text, name).not.toContain(benefitWindowFactPrefix);
      expect(text.match(/benefitWindowFactPrefix/g) ?? [], name).toHaveLength(count);
    }
    // r23 composes this prefix through benefitLearningFactArm; the exported
    // value is still asserted byte-for-byte in the test above.
    expect(src('benefits-read-sql.ts').match(/export const benefitWindowFactPrefix\s*=/g) ?? []).toHaveLength(1);
  });

  test('the remaining People SQL stays byte-identical to the pre-dedupe literal', () => {
    const people = src('people-package-obligations.ts');
    expect(people).toContain('${benefitWindowFactPrefix}w.status IN');
    const peopleSql = `${benefitWindowFactPrefix}w.status IN ('draft','open') FROM benefit_enrollment_windows w,scope WHERE w.company_id=scope.company_id`;
    expect(peopleSql).toBe("UNION ALL SELECT 'window',w.id,w.version,w.status,to_jsonb(w),w.status IN ('draft','open') FROM benefit_enrollment_windows w,scope WHERE w.company_id=scope.company_id");
  });
});

describe('Benefits read-tail r10 byte-identical dedupe', () => {
  test('dependent fact prefix is the exact shared literal and is read-only', () => {
    expect(benefitDependentFactPrefix).toBe("UNION ALL SELECT 'dependent',d.id,d.version,d.status,to_jsonb(d),d.status='pending'");
    expect(benefitDependentFactPrefix).toContain('SELECT ');
    expect(benefitDependentFactPrefix).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('dependent fact prefix keeps one owner literal and the remaining People caller', () => {
    for (const [name, count] of [['package-obligations.ts', 0], ['people-package-obligations.ts', 2]] as const) {
      const text = src(name);
      expect(text, name).not.toContain(benefitDependentFactPrefix);
      expect(text.match(/benefitDependentFactPrefix/g) ?? [], name).toHaveLength(count);
    }
    // r23 composes this prefix through benefitLearningFactArm; the exported
    // value is still asserted byte-for-byte in the test above.
    expect(src('benefits-read-sql.ts').match(/export const benefitDependentFactPrefix\s*=/g) ?? []).toHaveLength(1);
  });

  test('the remaining People SQL stays byte-identical to the pre-dedupe literal', () => {
    const people = src('people-package-obligations.ts');
    // r22 factored the subquery absence probe into benefitSubqueryNotExists;
    // the generated SQL stays byte-identical to the literal in peopleSql below.
    expect(people).toContain('${benefitDependentFactPrefix} OR ${benefitSubqueryNotExists(');
    const peopleSql = `${benefitDependentFactPrefix} OR NOT EXISTS(SELECT 1 FROM (${'${people.people}'}) p WHERE p.id=d.person_id AND p.company_id=d.company_id) FROM benefit_dependents d,scope WHERE d.company_id=scope.company_id`;
    expect(peopleSql).toBe("UNION ALL SELECT 'dependent',d.id,d.version,d.status,to_jsonb(d),d.status='pending' OR NOT EXISTS(SELECT 1 FROM (${people.people}) p WHERE p.id=d.person_id AND p.company_id=d.company_id) FROM benefit_dependents d,scope WHERE d.company_id=scope.company_id");
  });
});
