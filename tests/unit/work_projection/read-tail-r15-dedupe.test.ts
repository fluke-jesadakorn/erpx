import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';

const src = (name: string) =>
  new URL(`../../../modules/work-projection/server/src/adapters/${name}`, import.meta.url);

const pointCore = 'FROM calendar_appointments a JOIN calendar_attendees t ON t.appointment_id=a.id AND t.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND t.user_id=?';

describe('work_projection read-tail r15 dedupe', () => {
  it('keeps one canonical builder for the reminder attendee point family and no inline copies', async () => {
    const shared = await readFile(src('read-tail-sql.ts'), 'utf8');
    expect(shared.split('export const reminderAttendeePointSql =')).toHaveLength(2);

    const authority = await readFile(src('calendar/reminder-authority.ts'), 'utf8');
    expect(authority).not.toContain('SELECT ${configuration} image FROM calendar_appointments');
    expect(authority).toContain('WP_RD_CALENDAR_REMINDER_CONFIGURATION');

    const purchases = await readFile(src('calendar/reminder-purchases.ts'), 'utf8');
    expect(purchases).not.toContain("'SELECT a.version,a.status,a.title,a.starts_at,a.ends_at,a.timezone,t.reminder_minutes,t.response FROM calendar_appointments");
    expect(purchases).not.toContain("reminderAttendeePointSql('a.version,a.status,a.title");
    expect(purchases).toContain('WP_RD_CALENDAR_REMINDER_SOURCE');
  });

  it('emits the original SQL for both parameterized callers', async () => {
    const { reminderAttendeePointSql } = await import(
      '../../../modules/work-projection/server/src/adapters/read-tail-sql.ts'
    );
    const columns = 'a.version,a.status,a.title,a.starts_at,a.ends_at,a.timezone,t.reminder_minutes,t.response';
    expect(reminderAttendeePointSql(columns)).toBe(`SELECT ${columns} ${pointCore}`);
    expect(reminderAttendeePointSql('x image')).toBe(`SELECT x image ${pointCore}`);
  });

  it('leaves the r9-r14 helpers, locks and retained consumers intact', async () => {
    const shared = await readFile(src('read-tail-sql.ts'), 'utf8');
    for (const helper of [
      'inList',       'occurrenceExceptionPointSql',
    ]) {
      expect(shared).toContain(`export const ${helper} =`);
    }
    expect(await readFile(src('daily-plan.ts'), 'utf8')).toContain(
      "nativeOwnerWrite('wp_daily_plan_write',[companyId,userId,date,items,version,key,now,expected]",
    );
    expect(await readFile(src('page-layouts.ts'), 'utf8')).toContain(
      'WP_LOCK_PAGE_LAYOUT',
    );
    expect(await readFile(src('calendar/reminder-purchases.ts'), 'utf8')).toContain(
      'calendarReminderConfiguration(database,row.company_id,row.id,row.user_id)',
    );
  });
});
