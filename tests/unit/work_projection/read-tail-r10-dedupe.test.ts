import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';

const src = (name: string) =>
  new URL(`../../../modules/work-projection/server/src/adapters/${name}`, import.meta.url);

const original = {
  actorScope: (where: string) =>
    `SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE ${where}`,
} as const;

describe('work_projection read-tail r10 dedupe', () => {
  it('retires the versionById builder in favour of the native owner plan', async () => {
    const shared = await readFile(src('read-tail-sql.ts'), 'utf8');
    expect(shared).not.toContain('export const versionById =');
    expect(shared).not.toContain("appointmentProbe('version', '', table)");
    const authority = await readFile(src('calendar/reminder-authority.ts'), 'utf8');
    expect(authority).not.toContain('SELECT version FROM calendar_appointments');
    expect(authority).toContain('WP_RD_CALENDAR_APPOINTMENT_VERSION');
    const purchases = await readFile(src('calendar/purchases.ts'), 'utf8');
    expect(purchases).not.toContain('SELECT version FROM ${kind(input)');
    expect(purchases).toContain('WP_RD_CALENDAR_APPOINTMENT_VERSION');
    expect(purchases).toContain('WP_RD_CALENDAR_ANNOUNCEMENT_VERSION');
  });

  it('keeps the actor-scope builder and moves role probes to native kinds', async () => {
    const purchases = await readFile(src('calendar/purchases.ts'), 'utf8');
    expect(purchases).toContain("derivedProbeSql(scopeRowSql('company_id,?::text branch_id,?::text department_id'),'workforce_actor_scope',where)");
    expect(purchases).toContain('actorScopeSql(scope.where)');
    expect(purchases).toContain('actorScopeSql(placement.where)');
    expect(purchases).not.toContain('roleAllowsSql');
    expect(purchases).toContain('WP_RD_CALENDAR_ROLE_PUBLISH');
    expect(purchases).toContain('WP_RD_CALENDAR_ROLE_MANAGE');
  });

  it('emits the original byte-identical derived scope SQL', async () => {
    const { derivedProbeSql, scopeRowSql } = await import(
      '../../../modules/work-projection/server/src/adapters/read-tail-sql.ts'
    );
    expect(derivedProbeSql(scopeRowSql('company_id,?::text branch_id,?::text department_id'), 'workforce_actor_scope', 'scope.where')).toBe(
      original.actorScope('scope.where'),
    );
  });
});
