/** Byte-identical and closed-variant PMS read-tail r31 SQL shared across owner-local sources.
 * Text only: every consumer keeps its own guards, binds, result type and transaction;
 * nothing is cached or executed here. Wrapper keywords, aliases, kinds and column
 * flags are closed literal unions owned by this module, never caller SQL.
 * Locking reads, r17-r30 fragments and the native day-report registry are untouched. */

/** Closed CRM hotel reservation source projection. The optional state column is a
 * closed flag, not caller SQL; the trailing JOIN/WHERE stays call-site owned. */
export const crmHotelReservationSourceSql = (withState: boolean): string =>
  `SELECT reservation.id,property.company_id,property.branch_id,property.id property_id,reservation.data_json::jsonb->>'guestId' guest_id${withState ? ",reservation.data_json::jsonb->>'state' state" : ''} FROM pms_records reservation JOIN pms_properties property ON property.id=reservation.property_id`;
