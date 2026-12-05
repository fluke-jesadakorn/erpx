import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';

const src = (name: string) =>
  new URL(`../../../modules/work-projection/server/src/adapters/${name}`, import.meta.url);

const original = {
  organizer:
    'SELECT 1 FROM (SELECT id,user_id,company_id,legal_name,merged_into_id FROM hr_people) person WHERE person.id=? AND person.company_id=? AND iam_same_person(person.user_id,?,person.company_id)',
  reminder:
    'SELECT a.version,a.status,a.title,a.starts_at,a.ends_at,a.timezone,t.reminder_minutes,t.response FROM calendar_appointments a JOIN calendar_attendees t ON t.appointment_id=a.id AND t.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND t.user_id=?',
  exception:
    'SELECT cancelled,start_local FROM calendar_occurrence_exceptions WHERE appointment_id=? AND company_id=? AND occurrence_key=?',
} as const;

describe('work_projection read-tail r35 fixed caller-unit reads', () => {
  it('keeps the three retired SQL literals byte-identical in the native registry', async () => {
    const registry = await readFile(
      new URL('../../../modules/work-projection/server/src/domain/native_read_registry.rs', import.meta.url),
      'utf8',
    );
    for (const sql of Object.values(original)) expect(registry).toContain(sql);
    expect(registry).toContain("FROM work_cache_revisions WHERE table_name <> 'legal_runtime_health'");
    expect(registry).toContain("FROM staff_task_delegations WHERE status='active'");
    const plan = await readFile(src('native-work-plan.ts'), 'utf8');
    for (const kind of [
      'wp_rd_calendar_organizer_person',
      'wp_rd_calendar_reminder_source',
      'wp_rd_calendar_occurrence_exception',
      'wp_rd_work_cache_fence',
    ]) expect(plan).toContain(kind);
  });

  it('executes the organizer same-person probe on the caller unit with the original bind order', async () => {
    const purchases = await readFile(src('calendar/purchases.ts'), 'utf8');
    expect(purchases).toContain(
      'nativeWorkFirst(WP_RD_CALENDAR_ORGANIZER_PERSON,[row.organizer_person_id??null,actor.companyId,actor.userId],database,actor.companyId)',
    );
    expect(purchases).not.toContain('calendarPeopleProjectionSources');
    expect(purchases).toContain(
      "derivedProbeSql(scopeRowSql('company_id,?::text branch_id,?::text department_id'),'workforce_actor_scope',where)",
    );
  });

  it('executes the reminder source and occurrence exception reads through native kinds', async () => {
    const reminder = await readFile(src('calendar/reminder-purchases.ts'), 'utf8');
    expect(reminder).toContain(
      'nativeWorkFirst<{version:number;status:string;title:string;starts_at:number;ends_at:number;timezone:string;reminder_minutes:number|null;response:string}>(WP_RD_CALENDAR_REMINDER_SOURCE,[row.id,row.company_id,row.user_id],database,row.company_id)',
    );
    expect(reminder).not.toContain('database.prepare(reminderAttendeePointSql');
    expect(reminder).not.toContain('database.prepare(occurrenceExceptionSql)');
    expect(reminder).toContain(
      'nativeWorkFirst<{cancelled:boolean;start_local:string|null}>(WP_RD_CALENDAR_OCCURRENCE_EXCEPTION,[row.id,row.company_id,occurrence.key],database,row.company_id)',
    );
  });

  it('executes the workspace cache fence through the fixed native kind', async () => {
    const cache = await readFile(src('work-cache.ts'), 'utf8');
    expect(cache).toContain(
      'nativeWorkFirst<{database:string;revision:string;covered:boolean;deadline:number|null}>(WP_RD_WORK_CACHE_FENCE,[],db)',
    );
    expect(cache).not.toContain('db.prepare(');
    expect(cache).not.toContain('workCacheIdentityAccessDeadlines');
  });

  it('retains the unreferenced builders only as residual declarative helpers', async () => {
    const shared = await readFile(src('read-tail-sql.ts'), 'utf8');
    expect(shared).toContain('export const reminderAttendeePointSql =');
    expect(shared).toContain('export const occurrenceExceptionPointSql =');
    const calls = (() => {
      try {
        return execFileSync(
          'git',
          ['grep', '-l', '-E', 'database.prepare\\((reminderAttendeePointSql|occurrenceExceptionPointSql)', '--', ':(glob)modules/work-projection/server/src/**/*.ts'],
          { encoding: 'utf8' },
        );
      } catch {
        return '';
      }
    })().trim().split('\n').filter(Boolean);
    expect(calls).toEqual([]);
  });

  it('keeps the owner SELECT statement count unchanged at 17', () => {
    const count = Number(
      execFileSync(
        'git',
        ['grep', '-I', '-o', '-E', 'SELECT', '--', ':(glob)modules/work-projection/server/src/**/*.ts'],
        { encoding: 'utf8' },
      )
        .trim()
        .split('\n')
        .filter(Boolean).length,
    );
    expect(count).toBe(17);
  });
});
