/** Shared calendar read-tail SQL fragments. One definition serves every fact unit. */
export const inList = (expression: string) => `${expression} IN (SELECT jsonb_array_elements_text(?::jsonb))`;
/** Conflicting scheduled-appointment probes are owned by the native lane 29
 * reader (`native_lane_29/postgres.rs`); no TypeScript SQL remains for them. */
/** Occurrence-exception reads over one canonical head. Selected columns and the predicate tail are the only variation between the point, moved-occurrence and reminder callers. */
export const occurrenceExceptionsSql = (columns: string, tail: string) =>
    `SELECT ${columns} FROM calendar_occurrence_exceptions WHERE appointment_id=? AND company_id=? AND ${tail}`;
/** Point read of a single occurrence exception. Only the selected columns vary between fact units. */
export const occurrenceExceptionPointSql = (columns: string) =>
    occurrenceExceptionsSql(columns, 'occurrence_key=?');
/** Shared appointment/attendee join head. Only the selected columns and the trailing join/predicate vary across the reminder and availability fact units. */
export const appointmentAttendeesSql = (columns: string, tail: string) =>
    `SELECT ${columns} FROM calendar_appointments a JOIN calendar_attendees t ON t.appointment_id=a.id AND t.company_id=a.company_id ${tail}`;
/** Reminder attendee join over appointment/attendee. Selected columns and trailing predicate are the only variation between the configuration point read and the recipients list read. */
export const reminderAttendeesSql = (columns: string, tail = '') =>
    appointmentAttendeesSql(columns, `WHERE a.id=? AND a.company_id=?${tail}`);
/** Reminder source point read over the appointment/attendee join. Only the selected columns vary. */
export const reminderAttendeePointSql = (columns: string) =>
    reminderAttendeesSql(columns, ' AND t.user_id=?');
/** Invited-attendee scope arm of the candidate query. One definition serves every scope arm. */
export const attendeeScopeExistsSql = `EXISTS(SELECT 1 FROM calendar_attendees ap WHERE ap.appointment_id=x.id AND ap.user_id=?)`;
/** Participant-scope arm of the candidate query. The joined body is the only variation between the engagement scope and the person point check. */
export const participantScopeExistsSql = (body: string) =>
    `EXISTS(SELECT 1 FROM calendar_appointment_participants ap ${body})`;
/** staff_daily_plans composite-key read. The selected column and trailing predicate are the only variation. */
export const dailyPlanSql = (columns: string, extra = '') =>
    `SELECT ${columns} FROM staff_daily_plans WHERE company_id=? AND user_id=? AND plan_date=?${extra}`;
/** Appointment/attendee/series joined range read. The projection columns and predicates are the only variation between the availability and reminder fact units; the join shape and series column set are shared. */
export const appointmentAttendeeSeriesSql = (columns: string, where: string) =>
    appointmentAttendeesSql(columns, `LEFT JOIN calendar_series s ON s.appointment_id=a.id WHERE ${where}`);
/** Nested child-image projection keyed by appointment and company. Only the projection expression, source table and aliases vary across the calendar image and reminder configuration builders. */
export const appointmentChildImageSql = (expression: string, table: string, alias: string, row: string) =>
    `(SELECT ${expression} FROM ${table} ${alias} WHERE ${alias}.appointment_id=${row}.id AND ${alias}.company_id=${row}.company_id)`;
/** Membership probe over a derived source. The source, alias and predicate are the only variation between the people-identity check and the engagement-scope check. */
export const derivedProbeSql = (source: string, alias: string, predicate: string) =>
    `SELECT 1 FROM (${source}) ${alias} WHERE ${predicate}`;
/** Bound derived scope row. The scope columns are the only variation between the workforce actor and calendar release probes. */
export const scopeRowSql = (columns: string) =>
    `SELECT ?::text ${columns}`;
