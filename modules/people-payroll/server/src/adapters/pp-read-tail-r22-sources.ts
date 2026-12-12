import 'server-only';
/** Canonical byte-identical SELECT-only owner fragments shared across People Payroll
 * adapters (G4 read-tail r22): jsonb_agg projections, snapshot projection tails,
 * workforce scope variants with different extra columns and id/version/status
 * guards not covered by r21. Each constant owns one literal copied verbatim from
 * its former inline copies; consumers import it and keep no local copy. All are
 * pure reads: no INSERT, UPDATE, DELETE, LOCK TABLE, FOR UPDATE/SHARE or advisory lock. */
/** leave_requests snapshot projection tail shared by owner projection sources */
export const PP_RD22_LEAVE_REQUESTS_PROJECTION_SQL =
  'SELECT "id","number","employee_id","company_id","branch_id","start_date","days","handover_note","state","version","created_by","prepared_by","decided_by","decision_note","last_command_id","created_at","updated_at","department_id","person_id","engagement_id","leave_type_id","end_date","start_segment","end_segment","policy_version_id","calculated_units","calculation_snapshot","cancellation_state","evidence_policy_snapshot","evidence_due_at","evidence_version","submitted_at" FROM leave_requests';

