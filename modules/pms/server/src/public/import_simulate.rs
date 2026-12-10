//! Stable owner ports for the PMS cutover-import simulation planners.
//!
//! The future semantic preview/approve/apply wiring composes these pure
//! planners over its in-memory snapshot: [`simulate_row`] for per-row
//! duplicate/rollback semantics, [`plan_import_rate_row`] /
//! [`plan_import_guest_row`] for the rate and guest categories,
//! [`validate_reservation_opening`] for the reservation opening rules and
//! [`opening_pocket_facts`] / [`opening_entry_record`] for the synthetic
//! opening entries and links the apply flow stamps. This module mints no
//! authority, issues no SQL and carries no posting/document effects.
pub use crate::domain::import_simulate::{
    ChildBandInput, CollectionPolicyInput, GuestSaveInput, ImportGuestRow, ImportLink,
    ImportRateRow, OpeningEntryInput, OpeningPocketFact, RateSaveInput, ReservationOpeningInput,
    SimulateError, duplicate_key_error, find_record, import_command_id, import_id,
    opening_document_id, opening_entry_id, opening_entry_record, opening_payment_id,
    opening_pocket_facts, plan_guest_save, plan_import_guest_row, plan_import_rate_row,
    plan_rate_save, posting_prohibited_error, rate_invalid_dates_error, record_not_found_error,
    require_existing_id, resolve_source_key, simulate_row, unknown_reference_error,
    validate_reservation_opening,
};
