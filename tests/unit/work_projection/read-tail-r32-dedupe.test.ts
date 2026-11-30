import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { appointmentProbe, versionById } from '../../../modules/work-projection/server/src/adapters/read-tail-sql.ts';

const src = (name: string) =>
  new URL(`../../../modules/work-projection/server/src/adapters/${name}`, import.meta.url);

const original = {
  appointments: 'SELECT version FROM calendar_appointments WHERE id=? AND company_id=?',
  announcements: 'SELECT version FROM calendar_announcements WHERE id=? AND company_id=?',
  point: 'SELECT 1 FROM calendar_appointments WHERE id=? AND company_id=?',
  pointScoped: 'SELECT 1 FROM calendar_appointments WHERE id=? AND company_id=? AND created_by=?',
} as const;

describe('work_projection read-tail r32 dedupe', () => {
  it('keeps one canonical point-read head shared by versionById and appointmentProbe', async () => {
    const shared = await readFile(src('read-tail-sql.ts'), 'utf8');
    expect(shared.split('export const versionById =')).toHaveLength(2);
    expect(shared.split('export const appointmentProbe =')).toHaveLength(2);
    expect(shared.match(/`SELECT \$\{columns\} FROM \$\{table\} WHERE id=\? AND company_id=\?\$\{extra\}`/g)).toHaveLength(1);
    expect(shared.match(/SELECT version FROM \$\{table\} WHERE id=\? AND company_id=\?/g)).toBeNull();
    expect(shared).toContain("appointmentProbe('version', '', table)");
  });

  it('emits the original byte-identical SQL for every point-read caller', () => {
    expect(versionById('calendar_appointments')).toBe(original.appointments);
    expect(versionById('calendar_announcements')).toBe(original.announcements);
    expect(appointmentProbe('version', '', 'calendar_appointments')).toBe(original.appointments);
    expect(appointmentProbe('version', '', 'calendar_announcements')).toBe(original.announcements);
    expect(appointmentProbe('1')).toBe(original.point);
    expect(appointmentProbe('1', ' AND created_by=?')).toBe(original.pointScoped);
  });

  it('leaves the r1-r31 helpers, locks and retained consumers untouched', async () => {
    const shared = await readFile(src('read-tail-sql.ts'), 'utf8');
    for (const helper of [
      'inList', 'versionById', 'noopSql', 'appointmentProbe', 'invitedAttendeeSql',
      'workCacheRevisionsSql', 'occurrenceExceptionsSql', 'occurrenceExceptionPointSql',
      'reminderAttendeesSql', 'reminderAttendeePointSql', 'attendeeScopeExistsSql',
      'participantScopeExistsSql', 'receiptByIdSql', 'dailyPlanSql', 'calendarImageSql',
      'appointmentAttendeeSeriesSql', 'appointmentChildImageSql', 'commandReceiptSql',
      'derivedProbeSql', 'scopeRowSql',
    ]) {
      expect(shared).toContain(`export const ${helper} =`);
    }
    const purchases = await readFile(src('calendar/purchases.ts'), 'utf8');
    expect(purchases).toContain(
      'LOCK TABLE calendar_appointments,calendar_announcements,calendar_appointment_participants,calendar_attendees,calendar_series,calendar_occurrence_exceptions,calendar_occurrence_responses,calendar_reminder_deliveries,calendar_history,calendar_reminder_execution_authorizations IN SHARE ROW EXCLUSIVE MODE',
    );
    expect(purchases).toContain('versionById(');
    expect((await readFile(src('daily-plan.ts'), 'utf8')))
      .toContain("nativeOwnerWrite('wp_daily_plan_write',[companyId,userId,date,items,version,key,now,expected]");
    expect((await readFile(src('page-layouts.ts'), 'utf8')))
      .toContain('SELECT pg_advisory_xact_lock(hashtextextended(?,0))');
    expect((await readFile(src('work-items.ts'), 'utf8')).length).toBeGreaterThan(0);
    expect((await readFile(src('work-cache.ts'), 'utf8')))
      .toContain("FROM work_cache_revisions WHERE table_name <> 'legal_runtime_health'");
  });

  it('retirement:ts-statements stays strictly below the r31 BEFORE=48 baseline', () => {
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
    expect(count).toBeLessThanOrEqual(36);
    expect(count).toBeLessThan(48);
  });
});

/** r33 reminder-binding cut: the receipt-existence and contiguous-history
 * authority reads moved into the native owner registry. The receipt literal is
 * the exact rendering of the former `commandReceiptSql` caller; `?` -> `$n` is
 * the only translation. */
const reminderBinding = {
  receipt:
    "SELECT 1 FROM command_receipts r WHERE r.command_id=? AND r.actor_id=? AND r.operation=? AND r.authority_json::jsonb->>'companyId'=? AND (r.result_json::jsonb->>'id'=? OR r.record_id=? OR ?='calendar-'||r.command_id AND r.operation='calendar.appointment.reschedule') AND (r.result_json::jsonb->>'version')::bigint>=?",
  history:
    "SELECT count(DISTINCT h.version) versions FROM calendar_history h JOIN command_receipts r ON r.record_id=h.record_id AND r.actor_id=h.actor_id AND r.authority_json::jsonb->>'companyId'=h.company_id AND (r.result_json::jsonb->>'version')::bigint=h.version AND r.operation='calendar.'||CASE WHEN h.action LIKE 'appointment.status.%' THEN 'appointment.status' ELSE h.action END WHERE h.company_id=? AND h.source='appointment' AND h.record_id=? AND h.version>? AND h.version<=?",
} as const;

const positional = (sql: string) => {
  let index = 0;
  return sql.replace(/\?/g, () => `$${++index}`);
};

describe('work_projection read-tail r33 reminder binding', () => {
  it('keeps both retired SQL literals byte-identical in the native owner registry', async () => {
    const rust = await readFile(src('owner_write_postgres.rs'), 'utf8');
    expect(rust).toContain(`"${positional(reminderBinding.receipt)}"`);
    expect(rust).toContain(`"${positional(reminderBinding.history)}"`);

    const registry = await readFile(
      new URL('../../../modules/work-projection/server/src/domain/owner_write_registry.rs', import.meta.url),
      'utf8',
    );
    expect(registry).toContain('pub const WP_CAL_REMINDER_RECEIPT_READ: &str = "wp_cal_reminder_receipt_read";');
    expect(registry).toContain('pub const WP_CAL_REMINDER_HISTORY_READ: &str = "wp_cal_reminder_history_read";');
    expect(registry).toContain('(WP_CAL_REMINDER_RECEIPT_READ, 8)');
    expect(registry).toContain('(WP_CAL_REMINDER_HISTORY_READ, 4)');
    expect(registry).toContain(
      'WP_DAILY_PLAN_READ | WP_CAL_REMINDER_RECEIPT_READ | WP_CAL_REMINDER_HISTORY_READ',
    );
  });

  it('deletes both TypeScript literals and binds the exact ordered values', async () => {
    const facts = await readFile(src('calendar/reminder-authority.ts'), 'utf8');
    expect(facts).not.toContain(reminderBinding.receipt);
    expect(facts).not.toContain(reminderBinding.history);
    expect(facts).not.toContain('commandReceiptSql(');
    expect(facts).toContain(
      "nativeOwnerWriteRow('wp_cal_reminder_receipt_read',[row.command_id,row.actor_id,`calendar.${row.action}`,row.company_id,row.appointment_id,row.appointment_id,row.appointment_id,row.source_version]",
    );
    expect(facts).toContain(
      "nativeOwnerWriteRow<{versions:number}>('wp_cal_reminder_history_read',[row.company_id,row.appointment_id,row.source_version,sourceVersion]",
    );
    expect(facts).toContain('import { nativeOwnerWrite, nativeOwnerWriteRow } from "../native-owner-write";');
  });

  it('moves the owner SELECT pin from 37 to 36', () => {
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
    expect(count).toBe(36);
  });
});
