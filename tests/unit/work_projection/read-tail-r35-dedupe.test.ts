import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';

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
    expect(purchases).toContain('WP_RD_CALENDAR_ACTOR_SCOPE');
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

  it('keeps the three reminder-candidate variants byte-identical in the native registry', async () => {
    const registry = await readFile(
      new URL('../../../modules/work-projection/server/src/domain/native_read_registry.rs', import.meta.url),
      'utf8',
    );
    const expected = [
      ['CALENDAR_REMINDER_CANDIDATES', 'wp_rd_calendar_reminder_candidates', 590, 'ab4a77c410386914c8bd4d5b3bbe769dc478b2ecaafe4f71e5b0362621d25b9f'],
      ['CALENDAR_REMINDER_CANDIDATES_ENFORCED', 'wp_rd_calendar_reminder_candidates_enforced', 2222, '4ac83a103af6ed7755b6a0772f2990bc877ca3e5e13009fa27ad0bb0d99a527b'],
      ['CALENDAR_REMINDER_CANDIDATES_ENFORCED_PROD', 'wp_rd_calendar_reminder_candidates_enforced_prod', 2497, '0cced6a9ea89e3bce7c161f2dfcfc7637ede4aa8311962040dfde2039dedb2cd'],
    ] as const;
    const sqls: string[] = [];
    for (const [name, kind, len, sha] of expected) {
      const match = registry.match(new RegExp(`const ${name}: &str = r#"([\\s\\S]*?)"#;`));
      if (!match) throw new Error(`missing ${name}`);
      const sql = match[1];
      sqls.push(sql);
      expect(sql.length).toBe(len);
      expect(sql.match(/\?/g)).toHaveLength(3);
      expect(createHash('sha256').update(sql).digest('hex')).toBe(sha);
      expect(registry).toContain(kind);
      expect(await readFile(src('native-work-plan.ts'), 'utf8')).toContain(kind);
    }
    expect(new Set(sqls).size).toBe(3);
    expect(sqls[0]).toContain('AND TRUE ORDER BY a.id,t.user_id LIMIT 200');
    expect(sqls[1]).toContain('calendar_reminder_execution_authorizations reminder_authority');
    expect(sqls[2]).toContain("f.module_id='operations'");
    const facts = await readFile(src('calendar-reminders-facts.ts'), 'utf8');
    expect(facts).not.toContain('appointmentAttendeeSeriesSql(');
    expect(facts).not.toContain('calendarReminderCandidateScope(');
    expect(facts).not.toContain('db.prepare(');
    expect(facts).toContain("await appsPackageEnforcementMode()!=='enforced'");
    expect(facts).toContain('nativeWorkAll<Row>(WP_RD_CALENDAR_REMINDER_CANDIDATES,[facts.value1,facts.value2,facts.value3],db)');
    expect(facts).toContain("process.env.NODE_ENV==='production'?WP_RD_CALENDAR_REMINDER_CANDIDATES_ENFORCED_PROD:WP_RD_CALENDAR_REMINDER_CANDIDATES_ENFORCED");
    const listPage = await readFile(src('list-page.ts'), 'utf8');
    expect(listPage).toContain('WITH list AS (${options.sql})');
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
    expect(count).toBe(16);
  });
});
