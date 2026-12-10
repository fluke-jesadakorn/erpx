//! Native PMS cutover-import simulation planners (pure, phase 1).
//!
//! This mirrors the retained simulation (`application/import.ts:151-246`)
//! row semantics for the two engine commands that have no Rust planner yet:
//! `rate.save` and `guest.save` (`pms-engine.ts:696-789`). It also carries
//! the reservation opening rules (`import.ts:204-211`), the synthetic
//! opening entries and link shape (`import.ts:232-240`) and the
//! import-deterministic id derivation (`import.ts:149,169,236,368,372`)
//! the apply flow needs. Everything operates on an in-memory snapshot
//! (`room_board::PmsRecord` rows); there is no SQL, no command wiring and
//! no posting/document effect, so the retained `PMS_IMPORT_POSTING`
//! prohibition holds structurally: planners return record mutations only.
//!
//! Category order, duplicate handling, per-row rollback and the
//! `existingId` short-circuit follow `simulate`/`row` exactly; see
//! [`simulate_row`]. Record payloads follow the engine's Zod defaults, so
//! a planned record is the JSON the retained flow would persist (absent
//! optional fields are omitted, never `null`; an update payload carries
//! its own `id`, an insert does not).
//!
//! One deliberate divergence: shape violations the TS engine rejects with
//! a ZodError (which `row()` rethrows, aborting the whole simulation) are
//! returned here as one collectable structural error,
//! `PMS_IMPORT_SIMULATE_INVALID`, so a future wiring can report them per
//! row instead of failing the batch opaquely. In the retained import flow
//! the definition schema (`pms-import.ts`) pre-rejects nearly all of
//! these before simulation; semantic failures keep their exact TS
//! codes and messages.
use super::pms_import::PreviewReportError;
use super::room_board::{PmsRecord, cp_len, ecma_trim, parse_date};
use erpx_platform_shared_server::public::FailureKind;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt;

/// Retained `textField` / `moneyField` / `idField` bounds (`domain/pms.ts`).
pub const MAX_TEXT: usize = 2_000;
pub const MAX_ID: usize = 128;
pub const MAX_MONEY: i64 = 99_999_999_999;

/// A simulation row failure: the exact `code`/`message` the retained
/// report records (`{row: "<category>.<key>", code, message}`), plus the
/// failure kind the HTTP layer would map it to. Messages are owned
/// strings because the TS messages interpolate the source key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulateError {
    pub kind: FailureKind,
    pub code: String,
    pub message: String,
}

impl SimulateError {
    pub fn new(kind: FailureKind, code: &str, message: String) -> Self {
        Self {
            kind,
            code: code.to_owned(),
            message,
        }
    }

    /// Structural (Zod-shaped) rejection; see the module divergence note.
    pub fn invalid(message: &str) -> Self {
        Self::new(
            FailureKind::InvalidInput,
            "PMS_IMPORT_SIMULATE_INVALID",
            message.to_owned(),
        )
    }

    pub fn conflict(code: &str, message: String) -> Self {
        Self::new(FailureKind::Conflict, code, message)
    }

    /// The report row for this failure under the retained `"<category>.<key>"`
    /// label (`import.ts:185`).
    pub fn to_report_error(&self, category: &str, key: &str) -> PreviewReportError {
        PreviewReportError {
            row: format!("{category}.{key}"),
            code: self.code.clone(),
            message: self.message.clone(),
        }
    }
}

impl fmt::Display for SimulateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for SimulateError {}

/// `PMS_IMPORT_DUPLICATE`: the category map already holds this source key
/// from an earlier successful row (`import.ts:177-178`).
pub fn duplicate_key_error(key: &str) -> SimulateError {
    SimulateError::conflict(
        "PMS_IMPORT_DUPLICATE",
        format!("Duplicate source key: {key}"),
    )
}

/// `PMS_IMPORT_REFERENCE`: an in-batch key has no successful row
/// (`import.ts:165-166`).
pub fn unknown_reference_error(category: &str, key: &str) -> SimulateError {
    SimulateError::conflict(
        "PMS_IMPORT_REFERENCE",
        format!("Unknown {category} key: {key}"),
    )
}

/// Engine `get()` failure (`pms-engine.ts:113-122`): a named record id is
/// not in this hotel's snapshot. The retained `existingId` path raises the
/// same code through a plain `Error` (`pms-model.ts:441-445`), which
/// aborts the TS simulation; here it is a returned error for the caller
/// (and the future wiring) to treat as it treats other row failures.
pub fn record_not_found_error() -> SimulateError {
    SimulateError::new(
        FailureKind::NotFound,
        "PMS_RECORD_NOT_FOUND",
        "Record not found in this hotel".to_owned(),
    )
}

/// `PMS_INVALID_DATES` from `rate.save` (`pms-engine.ts:721-725`).
pub fn rate_invalid_dates_error() -> SimulateError {
    SimulateError::conflict(
        "PMS_INVALID_DATES",
        "Invalid rate period or number of nights".to_owned(),
    )
}

/// `PMS_IMPORT_POSTING` (`import.ts:170-171`): reserved for the wiring
/// that checks planner effects; the phase-1 planners cannot produce any.
pub fn posting_prohibited_error() -> SimulateError {
    SimulateError::conflict(
        "PMS_IMPORT_POSTING",
        "Import must not create historical receipts or revenue.".to_owned(),
    )
}

/// The retained import id (`import.ts:149`):
/// `"pms-import-" + sha256(JSON.stringify(parts)).hex[:40]`. `serde_json`
/// renders string arrays exactly as `JSON.stringify` does for the
/// token-shaped batch/category/key/ordinal values callers pass.
pub fn import_id(parts: &[&str]) -> String {
    let rendered = serde_json::to_string(&parts).unwrap_or_default();
    format!(
        "pms-import-{}",
        &hex::encode(Sha256::digest(rendered.as_bytes()))[..40]
    )
}

/// One engine command's deterministic uuid source (`import.ts:167-170`):
/// the ordinal restarts at 0 per command and increments per `uuid()` call,
/// so a single-insert command consumes ordinal 0 for its record id.
pub fn import_command_id(batch_id: &str, category: &str, key: &str, ordinal: u64) -> String {
    import_id(&[batch_id, category, key, &ordinal.to_string()])
}

/// Synthetic opening entry id (`import.ts:236`): `id(batchId, key, pocket)`.
pub fn opening_entry_id(batch_id: &str, reservation_key: &str, pocket: &str) -> String {
    import_id(&[batch_id, reservation_key, pocket])
}

/// Finance opening payment id (`import.ts:368`):
/// `id(batchId, key, pocket, "credit")`.
pub fn opening_payment_id(batch_id: &str, reservation_key: &str, pocket: &str) -> String {
    import_id(&[batch_id, reservation_key, pocket, "credit"])
}

/// Opening document id (`import.ts:372`): `id(entryId, "document")`.
pub fn opening_document_id(entry_id: &str) -> String {
    import_id(&[entry_id, "document"])
}

fn valid_id(value: &str) -> bool {
    !value.is_empty() && cp_len(value) <= MAX_ID && !value.chars().any(char::is_control)
}

fn valid_date(value: &str) -> bool {
    value.len() == 10 && parse_date(value).is_some()
}

/// Retained `z.email()` boundary, matching the reservation planner: one
/// local part, a dotted domain, no whitespace or control characters. The
/// guest email is never trimmed by the retained schema.
fn valid_email(value: &str) -> bool {
    let mut parts = value.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn invalid(message: &'static str) -> SimulateError {
    SimulateError::invalid(message)
}

/// Find a record by kind and id (retained `record()`/`get()` lookup).
pub fn find_record<'a>(records: &'a [PmsRecord], kind: &str, id: &str) -> Option<&'a PmsRecord> {
    records
        .iter()
        .find(|record| record.kind == kind && record.id == id)
}

fn require_record<'a>(
    records: &'a [PmsRecord],
    kind: &str,
    id: &str,
) -> Result<&'a PmsRecord, SimulateError> {
    find_record(records, kind, id).ok_or_else(record_not_found_error)
}

fn find_record_mut<'a>(
    records: &'a mut [PmsRecord],
    kind: &str,
    id: &str,
) -> Option<&'a mut PmsRecord> {
    records
        .iter_mut()
        .find(|record| record.kind == kind && record.id == id)
}

/// Resolve a successful source key in its category map
/// (`import.ts:165-166`).
pub fn resolve_source_key<'a>(
    map: &'a HashMap<String, String>,
    category: &str,
    key: &str,
) -> Result<&'a str, SimulateError> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| unknown_reference_error(category, key))
}

/// One simulation row (`import.ts:174-187`): reject a duplicate source
/// key before running, roll the snapshot back when the row fails, and
/// claim the key only on success — a failed row leaves its key free for a
/// later retry, exactly as the retained `set(key, run())` does.
pub fn simulate_row(
    records: &mut Vec<PmsRecord>,
    _category: &str,
    key: &str,
    map: &mut HashMap<String, String>,
    run: impl FnOnce(&mut Vec<PmsRecord>) -> Result<String, SimulateError>,
) -> Result<String, SimulateError> {
    if map.contains_key(key) {
        return Err(duplicate_key_error(key));
    }
    let prior = records.clone();
    match run(records) {
        Ok(id) => {
            map.insert(key.to_owned(), id.clone());
            Ok(id)
        }
        Err(error) => {
            *records = prior;
            Err(error)
        }
    }
}

/// One `childBands` entry (`pms-booking-domain.ts:19-42`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChildBandInput {
    pub min_age: i64,
    pub max_age: i64,
    pub price: i64,
}

/// The retained `collectionPolicySchema` (`pms-booking-domain.ts:43-51`)
/// with its Zod defaults still optional; the planner applies them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionPolicyInput {
    pub method: String,
    pub deposit_percent: Option<i64>,
    pub changes_allowed: Option<bool>,
    pub cancellations_allowed: Option<bool>,
    pub cancellation_days: Option<i64>,
    pub cancellation_time: Option<String>,
    pub cancellation_fee_percent: Option<i64>,
}

/// Typed `rate.save` input (`pms-engine.ts:696-719`) after Zod defaults.
#[derive(Clone, Debug)]
pub struct RateSaveInput {
    pub id: Option<String>,
    pub name: String,
    pub type_id: String,
    pub from: String,
    pub to: String,
    pub price: i64,
    pub extra_adult: i64,
    pub child_bands: Option<Vec<ChildBandInput>>,
    pub collection: Option<CollectionPolicyInput>,
    pub included_guests: i64,
    pub min_nights: i64,
    pub max_nights: i64,
    pub stop_sell: bool,
    pub closed_arrival: bool,
    pub closed_departure: bool,
    pub market: String,
    pub party_id: String,
    pub package: String,
    pub active: bool,
}

impl RateSaveInput {
    /// The import-flow shape (`import.ts:197`): the definition row carries
    /// only name/type/from/to/price, so every other field takes its Zod
    /// default or stays absent.
    pub fn import_defaults(name: &str, type_id: &str, from: &str, to: &str, price: i64) -> Self {
        Self {
            id: None,
            name: name.to_owned(),
            type_id: type_id.to_owned(),
            from: from.to_owned(),
            to: to.to_owned(),
            price,
            extra_adult: 0,
            child_bands: None,
            collection: None,
            included_guests: 2,
            min_nights: 1,
            max_nights: 365,
            stop_sell: false,
            closed_arrival: false,
            closed_departure: false,
            market: "public".to_owned(),
            party_id: String::new(),
            package: String::new(),
            active: true,
        }
    }
}

fn collection_value(policy: &CollectionPolicyInput) -> Result<Value, SimulateError> {
    if !matches!(policy.method.as_str(), "full" | "deposit" | "pay_at_hotel") {
        return Err(invalid("Invalid collection method"));
    }
    let deposit_percent = policy.deposit_percent.unwrap_or(30);
    let changes_allowed = policy.changes_allowed.unwrap_or(true);
    if !(1..=99).contains(&deposit_percent)
        || policy
            .cancellation_days
            .is_some_and(|days| !(0..=365).contains(&days))
        || policy
            .cancellation_fee_percent
            .is_some_and(|fee| !(0..=100).contains(&fee))
        || policy.cancellation_time.as_deref().is_some_and(|time| {
            let bytes = time.as_bytes();
            bytes.len() != 5
                || bytes[2] != b':'
                || !bytes[0].is_ascii_digit()
                || !bytes[1].is_ascii_digit()
                || !bytes[3].is_ascii_digit()
                || !bytes[4].is_ascii_digit()
                || time[..2].parse::<i64>().map_or(true, |hour| hour > 23)
                || time[3..].parse::<i64>().map_or(true, |minute| minute > 59)
        })
    {
        return Err(invalid("Invalid collection policy"));
    }
    let mut object = Map::new();
    object.insert("method".into(), Value::from(policy.method.clone()));
    object.insert("depositPercent".into(), Value::from(deposit_percent));
    object.insert("changesAllowed".into(), Value::from(changes_allowed));
    if let Some(value) = policy.cancellations_allowed {
        object.insert("cancellationsAllowed".into(), Value::from(value));
    }
    if let Some(value) = policy.cancellation_days {
        object.insert("cancellationDays".into(), Value::from(value));
    }
    if let Some(value) = &policy.cancellation_time {
        object.insert("cancellationTime".into(), Value::from(value.clone()));
    }
    if let Some(value) = policy.cancellation_fee_percent {
        object.insert("cancellationFeePercent".into(), Value::from(value));
    }
    Ok(Value::Object(object))
}

fn child_bands_value(bands: &[ChildBandInput]) -> Result<Value, SimulateError> {
    if bands.len() > 18 {
        return Err(invalid("Invalid child bands"));
    }
    let mut seen = [false; 18];
    let mut entries = Vec::with_capacity(bands.len());
    for band in bands {
        if !(0..=17).contains(&band.min_age)
            || !(0..=17).contains(&band.max_age)
            || !(0..=MAX_MONEY).contains(&band.price)
        {
            return Err(invalid("Invalid child bands"));
        }
        if band.min_age > band.max_age {
            return Err(invalid("Child age range is reversed"));
        }
        for age in band.min_age..=band.max_age {
            if seen[age as usize] {
                return Err(invalid("Child age ranges overlap"));
            }
            seen[age as usize] = true;
        }
        entries.push(serde_json::json!({
            "minAge": band.min_age,
            "maxAge": band.max_age,
            "price": band.price,
        }));
    }
    Ok(Value::Array(entries))
}

/// Plan one `rate.save` against the evolving snapshot
/// (`pms-engine.ts:696-738`): Zod-shaped validation, room-type existence,
/// the date/nights rule, then insert (under the caller's deterministic
/// `new_id`, consumed only on insert like the engine `uuid()`) or replace
/// (preserving the existing `calendar`, and `childBands`/`collection`
/// when the input omits them) with a version touch. Returns the record id.
pub fn plan_rate_save(
    records: &mut Vec<PmsRecord>,
    input: &RateSaveInput,
    new_id: &str,
    now: i64,
) -> Result<String, SimulateError> {
    let name = ecma_trim(&input.name);
    let party_id = ecma_trim(&input.party_id);
    let package = ecma_trim(&input.package);
    if input.id.as_deref().is_some_and(|id| !valid_id(id))
        || !(1..=MAX_TEXT).contains(&cp_len(name))
        || !valid_id(&input.type_id)
        || !valid_date(&input.from)
        || !valid_date(&input.to)
        || !(1..=MAX_MONEY).contains(&input.price)
        || !(0..=MAX_MONEY).contains(&input.extra_adult)
        || !(1..=50).contains(&input.included_guests)
        || !(1..=730).contains(&input.min_nights)
        || !(1..=730).contains(&input.max_nights)
        || !matches!(input.market.as_str(), "public" | "company" | "agent")
        || cp_len(party_id) > MAX_TEXT
        || cp_len(package) > MAX_TEXT
    {
        return Err(invalid("Review the rate details"));
    }
    let child_bands = match &input.child_bands {
        Some(bands) => Some(child_bands_value(bands)?),
        None => None,
    };
    let collection = match &input.collection {
        Some(policy) => Some(collection_value(policy)?),
        None => None,
    };
    require_record(records, "room_type", &input.type_id)?;
    if input.to.as_str() < input.from.as_str() || input.max_nights < input.min_nights {
        return Err(rate_invalid_dates_error());
    }
    let mut data = Map::new();
    if let Some(id) = &input.id {
        data.insert("id".into(), Value::from(id.clone()));
    }
    data.insert("name".into(), Value::from(name.to_owned()));
    data.insert("typeId".into(), Value::from(input.type_id.clone()));
    data.insert("from".into(), Value::from(input.from.clone()));
    data.insert("to".into(), Value::from(input.to.clone()));
    data.insert("price".into(), Value::from(input.price));
    data.insert("extraAdult".into(), Value::from(input.extra_adult));
    data.insert("includedGuests".into(), Value::from(input.included_guests));
    data.insert("minNights".into(), Value::from(input.min_nights));
    data.insert("maxNights".into(), Value::from(input.max_nights));
    data.insert("stopSell".into(), Value::from(input.stop_sell));
    data.insert("closedArrival".into(), Value::from(input.closed_arrival));
    data.insert(
        "closedDeparture".into(),
        Value::from(input.closed_departure),
    );
    data.insert("market".into(), Value::from(input.market.clone()));
    data.insert("partyId".into(), Value::from(party_id.to_owned()));
    data.insert("package".into(), Value::from(package.to_owned()));
    data.insert("active".into(), Value::from(input.active));
    match &input.id {
        Some(id) => {
            let record = find_record_mut(records, "rate", id).ok_or_else(record_not_found_error)?;
            if let Some(value) = child_bands.clone().or_else(|| {
                record
                    .data
                    .as_object()
                    .and_then(|object| object.get("childBands"))
                    .cloned()
            }) {
                data.insert("childBands".into(), value);
            }
            if let Some(value) = record
                .data
                .as_object()
                .and_then(|object| object.get("calendar"))
                .cloned()
            {
                data.insert("calendar".into(), value);
            }
            if let Some(value) = collection.clone().or_else(|| {
                record
                    .data
                    .as_object()
                    .and_then(|object| object.get("collection"))
                    .cloned()
            }) {
                data.insert("collection".into(), value);
            }
            record.data = Value::Object(data);
            record.version += 1;
            record.updated_at = now;
            Ok(id.clone())
        }
        None => {
            if let Some(value) = child_bands {
                data.insert("childBands".into(), value);
            }
            if let Some(value) = collection {
                data.insert("collection".into(), value);
            }
            let id = new_id.to_owned();
            records.push(PmsRecord {
                id: id.clone(),
                kind: "rate".to_owned(),
                version: 1,
                updated_at: now,
                data: Value::Object(data),
            });
            Ok(id)
        }
    }
}

/// Typed `guest.save` input (`pms-engine.ts:768-781`) after Zod defaults.
#[derive(Clone, Debug)]
pub struct GuestSaveInput {
    pub id: Option<String>,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub nationality: String,
    pub document_ref: String,
    pub notes: String,
    pub preferred_language: Option<String>,
    pub room_preference: Option<String>,
}

impl GuestSaveInput {
    /// The import-flow shape (`import.ts:199`): the definition row carries
    /// only name/email/phone; nationality, documentRef and notes take
    /// their `""` defaults and the optional preferences stay absent. The
    /// row's Finance `partyId` is not part of the guest record (the
    /// engine strips it); it lands on the guest account instead
    /// (`import.ts:228-230`).
    pub fn import_defaults(name: &str, email: &str, phone: &str) -> Self {
        Self {
            id: None,
            name: name.to_owned(),
            email: email.to_owned(),
            phone: phone.to_owned(),
            nationality: String::new(),
            document_ref: String::new(),
            notes: String::new(),
            preferred_language: None,
            room_preference: None,
        }
    }
}

/// Plan one `guest.save` against the evolving snapshot
/// (`pms-engine.ts:768-789`): shape validation, then insert under the
/// caller's deterministic `new_id`, or merge over the existing record
/// (`{...r.data, ...v}` — defaulted fields reset to `""`, absent
/// preferences clear, unrelated stored facts such as `serviceRequests`
/// survive) with a version touch. Returns the record id.
pub fn plan_guest_save(
    records: &mut Vec<PmsRecord>,
    input: &GuestSaveInput,
    new_id: &str,
    now: i64,
) -> Result<String, SimulateError> {
    let name = ecma_trim(&input.name);
    let phone = ecma_trim(&input.phone);
    let nationality = ecma_trim(&input.nationality);
    let document_ref = ecma_trim(&input.document_ref);
    let notes = ecma_trim(&input.notes);
    let preferred_language = input.preferred_language.as_deref().map(ecma_trim);
    let room_preference = input.room_preference.as_deref().map(ecma_trim);
    if input.id.as_deref().is_some_and(|id| !valid_id(id))
        || !(1..=MAX_TEXT).contains(&cp_len(name))
        || !(input.email.is_empty() || valid_email(&input.email))
        || cp_len(phone) > MAX_TEXT
        || cp_len(nationality) > MAX_TEXT
        || cp_len(document_ref) > MAX_TEXT
        || cp_len(notes) > MAX_TEXT
        || preferred_language.is_some_and(|value| cp_len(value) > 40)
        || room_preference.is_some_and(|value| cp_len(value) > 200)
    {
        return Err(invalid("Review the guest details"));
    }
    let mut data = Map::new();
    data.insert("name".into(), Value::from(name.to_owned()));
    data.insert("email".into(), Value::from(input.email.clone()));
    data.insert("phone".into(), Value::from(phone.to_owned()));
    data.insert("nationality".into(), Value::from(nationality.to_owned()));
    data.insert("documentRef".into(), Value::from(document_ref.to_owned()));
    data.insert("notes".into(), Value::from(notes.to_owned()));
    if let Some(value) = preferred_language {
        data.insert("preferredLanguage".into(), Value::from(value.to_owned()));
    }
    if let Some(value) = room_preference {
        data.insert("roomPreference".into(), Value::from(value.to_owned()));
    }
    match &input.id {
        Some(id) => {
            let record =
                find_record_mut(records, "guest", id).ok_or_else(record_not_found_error)?;
            let mut merged = record.data.as_object().cloned().unwrap_or_default();
            for (key, value) in &data {
                merged.insert(key.clone(), value.clone());
            }
            // Absent optionals spread as `undefined` in the retained
            // merge, which drops them from the persisted JSON.
            if preferred_language.is_none() {
                merged.remove("preferredLanguage");
            }
            if room_preference.is_none() {
                merged.remove("roomPreference");
            }
            merged.insert("id".into(), Value::from(id.clone()));
            record.data = Value::Object(merged);
            record.version += 1;
            record.updated_at = now;
            Ok(id.clone())
        }
        None => {
            let id = new_id.to_owned();
            records.push(PmsRecord {
                id: id.clone(),
                kind: "guest".to_owned(),
                version: 1,
                updated_at: now,
                data: Value::Object(data),
            });
            Ok(id)
        }
    }
}

/// One definition rate row (the `pmsImportSchema` shape,
/// `pms-import.ts:11`), with the room type still named by source key.
#[derive(Clone, Copy, Debug)]
pub struct ImportRateRow<'a> {
    pub key: &'a str,
    pub existing_id: Option<&'a str>,
    pub name: &'a str,
    pub type_key: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    pub price_minor: i64,
}

/// One definition guest row (`pms-import.ts:12`). `party_id` is carried
/// for the reservation guest-account stamping, never stored on the guest.
#[derive(Clone, Copy, Debug)]
pub struct ImportGuestRow<'a> {
    pub key: &'a str,
    pub existing_id: Option<&'a str>,
    pub party_id: Option<&'a str>,
    pub name: &'a str,
    pub email: &'a str,
    pub phone: &'a str,
}

/// The retained `existing()` short-circuit (`import.ts:188-191`): an
/// `existingId` row only proves the record exists in the snapshot and
/// returns it untouched; the engine is never called.
pub fn require_existing_id(
    records: &[PmsRecord],
    kind: &str,
    existing_id: &str,
) -> Result<String, SimulateError> {
    require_record(records, kind, existing_id)?;
    Ok(existing_id.to_owned())
}

/// Simulate one definition rate row (`import.ts:196-197`): `existingId`
/// rows short-circuit; otherwise the type key resolves through the
/// successful room-types map and `rate.save` runs with Zod defaults under
/// the row's ordinal-0 deterministic id. Keys are the definition-trimmed
/// source keys the retained schema produces.
pub fn plan_import_rate_row(
    records: &mut Vec<PmsRecord>,
    batch_id: &str,
    row: &ImportRateRow<'_>,
    room_types: &HashMap<String, String>,
    now: i64,
) -> Result<String, SimulateError> {
    if let Some(existing_id) = row.existing_id {
        return require_existing_id(records, "rate", existing_id);
    }
    let type_id = resolve_source_key(room_types, "roomTypes", ecma_trim(row.type_key))?;
    let input =
        RateSaveInput::import_defaults(row.name, type_id, row.from, row.to, row.price_minor);
    let new_id = import_command_id(batch_id, "rates", ecma_trim(row.key), 0);
    plan_rate_save(records, &input, &new_id, now)
}

/// Simulate one definition guest row (`import.ts:198-199`).
pub fn plan_import_guest_row(
    records: &mut Vec<PmsRecord>,
    batch_id: &str,
    row: &ImportGuestRow<'_>,
    now: i64,
) -> Result<String, SimulateError> {
    if let Some(existing_id) = row.existing_id {
        return require_existing_id(records, "guest", existing_id);
    }
    let input = GuestSaveInput::import_defaults(row.name, row.email, row.phone);
    let new_id = import_command_id(batch_id, "guests", ecma_trim(row.key), 0);
    plan_guest_save(records, &input, &new_id, now)
}

/// One reservation row's opening rules input (`import.ts:200-211`).
#[derive(Clone, Copy, Debug)]
pub struct ReservationOpeningInput<'a> {
    pub arrival: &'a str,
    pub departure: &'a str,
    pub state: &'a str,
    pub room_key: Option<&'a str>,
    pub cutover_date: &'a str,
    pub opening_due: i64,
    pub opening_advance: i64,
    pub opening_advance_tax: i64,
    pub opening_invoice_id: Option<&'a str>,
}

/// The retained opening-reservation rules, in order (`import.ts:204-211`):
/// departure after arrival and cutover, an in-house stay needs a room and
/// an arrival on/before cutover, prepaid tax within the advance, and a
/// positive due needs its original Finance opening invoice id.
pub fn validate_reservation_opening(
    input: &ReservationOpeningInput<'_>,
) -> Result<(), SimulateError> {
    if input.departure <= input.cutover_date || input.departure <= input.arrival {
        return Err(SimulateError::conflict(
            "PMS_IMPORT_DATES",
            "Import only open stays departing after the cutover date.".to_owned(),
        ));
    }
    let room_missing = input.room_key.is_none_or(|key| ecma_trim(key).is_empty());
    if input.state == "in_house" && (room_missing || input.arrival > input.cutover_date) {
        return Err(SimulateError::conflict(
            "PMS_IMPORT_ROOM",
            "An in-house stay needs an assigned room and an arrival on or before cutover."
                .to_owned(),
        ));
    }
    if input.opening_advance_tax > input.opening_advance {
        return Err(SimulateError::conflict(
            "PMS_IMPORT_TAX",
            "Prepaid tax cannot exceed the advance balance.".to_owned(),
        ));
    }
    let invoice_missing = input
        .opening_invoice_id
        .is_none_or(|id| ecma_trim(id).is_empty());
    if input.opening_due != 0 && invoice_missing {
        return Err(SimulateError::conflict(
            "PMS_IMPORT_RECEIVABLE",
            "Opening receivables need the original Finance opening invoice ID.".to_owned(),
        ));
    }
    Ok(())
}

/// One synthetic opening pocket (`import.ts:232-239`): which entry the
/// apply flow writes for a nonzero due/advance/deposit balance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningPocketFact {
    pub pocket: &'static str,
    pub entry_id: String,
    pub kind: &'static str,
    pub total: i64,
    pub source_key: String,
}

/// The nonzero opening pockets in the retained due/advance/deposit order
/// (`import.ts:232-235`); `advanceTax` rides on the guest account, never
/// as its own entry.
pub fn opening_pocket_facts(
    batch_id: &str,
    reservation_key: &str,
    due: i64,
    advance: i64,
    deposit: i64,
) -> Vec<OpeningPocketFact> {
    [
        ("due", due, "charge"),
        ("advance", advance, "payment"),
        ("deposit", deposit, "deposit"),
    ]
    .into_iter()
    .filter(|(_, total, _)| *total != 0)
    .map(|(pocket, total, kind)| OpeningPocketFact {
        pocket,
        entry_id: opening_entry_id(batch_id, reservation_key, pocket),
        kind,
        total,
        source_key: format!("opening:{batch_id}:{reservation_key}:{pocket}"),
    })
    .collect()
}

/// Inputs for one synthetic opening `entry` record (`import.ts:236-238`).
#[derive(Clone, Copy, Debug)]
pub struct OpeningEntryInput<'a> {
    pub batch_id: &'a str,
    pub reservation_key: &'a str,
    pub pocket: &'a str,
    pub total: i64,
    pub guest_account_id: &'a str,
    pub stay_id: &'a str,
    pub cutover_date: &'a str,
    pub source: &'a str,
    pub user_id: &'a str,
    pub now: i64,
}

/// Build the synthetic opening entry the simulation pushes for a pocket
/// (`import.ts:236-238`): zero net/service/tax, `method: "opening"`,
/// `reference` = batch id, and the `opening:<batch>:<key>:<pocket>`
/// source key the apply flow later stamps with the journal id.
pub fn opening_entry_record(input: &OpeningEntryInput<'_>) -> PmsRecord {
    PmsRecord {
        id: opening_entry_id(input.batch_id, input.reservation_key, input.pocket),
        kind: "entry".to_owned(),
        version: 1,
        updated_at: input.now,
        data: serde_json::json!({
            "guestAccountId": input.guest_account_id,
            "stayId": input.stay_id,
            "date": input.cutover_date,
            "kind": if input.pocket == "due" {
                "charge"
            } else if input.pocket == "deposit" {
                "deposit"
            } else {
                "payment"
            },
            "description": format!(
                "Opening {} · {} {}",
                input.pocket, input.source, input.reservation_key
            ),
            "total": input.total,
            "net": 0,
            "service": 0,
            "tax": 0,
            "method": "opening",
            "reference": input.batch_id,
            "sourceKey": format!(
                "opening:{}:{}:{}",
                input.batch_id, input.reservation_key, input.pocket
            ),
            "originalId": "",
            "shiftId": "",
            "actorId": input.user_id,
            "at": input.now,
        }),
    }
}

/// One applied reservation link (`import.ts:240`): the facts the apply
/// flow stamps party/payment/balance/document rows from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportLink {
    pub source_key: String,
    pub guest_account_id: String,
    pub reservation_id: String,
    pub opening_invoice_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Golden-vector provenance (2026-12-10):
    // - RATE_NEW, RATE_UPD, GUEST_NEW, GUEST_UPD and the flagged error
    //   cases below were obtained by executing the retained TS engine
    //   (`executePms` from modules/pms/ui/src/lib/pms-engine.ts) under bun
    //   with `uuid` set to the simulate derivation
    //   `id(batchId, category, key, String(ordinal++))` from
    //   application/import.ts:149,169, on a snapshot holding one
    //   `room_type` record `type-1`. Inputs are the assertions' inputs;
    //   outputs are quoted verbatim.
    // - ID vectors were cross-checked as
    //   sha256(JSON.stringify(parts)).hex[:40] with the `pms-import-`
    //   prefix (import.ts:149).
    // - Reservation-opening errors are quoted from import.ts:204-211
    //   (the TS `simulate` is not exported, so no engine run exists);
    //   the opening entry data is quoted from import.ts:236-238.

    fn record(id: &str, kind: &str, version: i64, updated_at: i64, data: Value) -> PmsRecord {
        PmsRecord {
            id: id.into(),
            kind: kind.into(),
            version,
            updated_at,
            data,
        }
    }

    fn room_type() -> PmsRecord {
        record(
            "type-1",
            "room_type",
            1,
            1,
            json!({"name": "Std", "capacity": 2, "amenities": ""}),
        )
    }

    fn base_records() -> Vec<PmsRecord> {
        vec![room_type()]
    }

    fn type_map() -> HashMap<String, String> {
        HashMap::from([("std".to_owned(), "type-1".to_owned())])
    }

    #[test]
    fn import_ids_match_the_ts_derivation_golden_vectors() {
        assert_eq!(
            import_command_id("batch-1", "rates", "base", 0),
            "pms-import-a1084991e55a34a0a74f390902f257c5a2b6e44c"
        );
        assert_eq!(
            import_command_id("batch-1", "guests", "g1", 0),
            "pms-import-d43d70af463b00d84eb03cee8d6af274c6dfeebd"
        );
        assert_eq!(
            opening_entry_id("batch-1", "res1", "due"),
            "pms-import-d6d94317b04e3de761ed86b2b7a5971a5b51c3f2"
        );
        assert_eq!(
            opening_entry_id("batch-1", "res1", "advance"),
            "pms-import-66a3661d49d2a45fd767082908da9a97bfe59829"
        );
        assert_eq!(
            opening_entry_id("batch-1", "res1", "deposit"),
            "pms-import-bbe80db898fa4bcefc6ea76e9b6f4406233abff8"
        );
        assert_eq!(
            opening_payment_id("batch-1", "res1", "advance"),
            "pms-import-6d9cc5411223c38cf63a119e9cd3c364b9105115"
        );
        // Batch, category, key and ordinal all bind the digest.
        assert_ne!(
            import_command_id("batch-1", "rates", "base", 0),
            import_command_id("batch-2", "rates", "base", 0)
        );
        assert_ne!(
            import_command_id("batch-1", "rates", "base", 0),
            import_command_id("batch-1", "guests", "base", 0)
        );
        assert_ne!(
            import_command_id("batch-1", "rates", "base", 0),
            import_command_id("batch-1", "rates", "base", 1)
        );
        assert_ne!(
            opening_payment_id("batch-1", "res1", "advance"),
            opening_entry_id("batch-1", "res1", "advance")
        );
        assert_eq!(
            opening_document_id("entry-1").len(),
            "pms-import-".len() + 40
        );
    }

    #[test]
    fn rate_insert_matches_the_ts_golden_record() {
        let mut records = base_records();
        let row = ImportRateRow {
            key: "base",
            existing_id: None,
            name: " Base ",
            type_key: "std",
            from: "2026-01-01",
            to: "2026-12-31",
            price_minor: 100_000,
        };
        let id = plan_import_rate_row(&mut records, "batch-1", &row, &type_map(), 42).unwrap();
        assert_eq!(id, "pms-import-a1084991e55a34a0a74f390902f257c5a2b6e44c");
        // RATE_NEW from the TS engine run: Zod defaults materialize and
        // no id/childBands/collection/calendar keys are stored.
        assert_eq!(
            records.last().unwrap(),
            &record(
                "pms-import-a1084991e55a34a0a74f390902f257c5a2b6e44c",
                "rate",
                1,
                42,
                json!({
                    "name": "Base", "typeId": "type-1",
                    "from": "2026-01-01", "to": "2026-12-31", "price": 100000,
                    "extraAdult": 0, "includedGuests": 2, "minNights": 1,
                    "maxNights": 365, "stopSell": false, "closedArrival": false,
                    "closedDeparture": false, "market": "public", "partyId": "",
                    "package": "", "active": true
                })
            )
        );
    }

    #[test]
    fn rate_update_matches_the_ts_golden_record() {
        let mut records = vec![
            room_type(),
            record(
                "rate-9",
                "rate",
                3,
                7,
                json!({
                    "name": "Old", "typeId": "type-1", "from": "2026-01-01",
                    "to": "2026-06-30", "price": 5000, "extraAdult": 100,
                    "includedGuests": 2, "minNights": 1, "maxNights": 30,
                    "stopSell": false, "closedArrival": false,
                    "closedDeparture": false, "market": "public", "partyId": "",
                    "package": "", "active": true,
                    "childBands": [{"minAge": 0, "maxAge": 5, "price": 0}],
                    "calendar": [{"date": "2026-01-02", "price": 777,
                                  "stopSell": true, "closedArrival": false,
                                  "closedDeparture": false}],
                    "collection": {"method": "pay_at_hotel", "depositPercent": 30,
                                   "changesAllowed": true}
                }),
            ),
        ];
        let mut input =
            RateSaveInput::import_defaults("New", "type-1", "2026-02-01", "2026-11-30", 9_000);
        input.id = Some("rate-9".into());
        let id = plan_rate_save(&mut records, &input, "unused", 42).unwrap();
        assert_eq!(id, "rate-9");
        // RATE_UPD from the TS engine run: full replace (defaults reset
        // extraAdult/maxNights), calendar preserved, omitted
        // childBands/collection kept, data carries its own id, touched.
        assert_eq!(
            records.last().unwrap(),
            &record(
                "rate-9",
                "rate",
                4,
                42,
                json!({
                    "id": "rate-9", "name": "New", "typeId": "type-1",
                    "from": "2026-02-01", "to": "2026-11-30", "price": 9000,
                    "extraAdult": 0, "includedGuests": 2, "minNights": 1,
                    "maxNights": 365, "stopSell": false, "closedArrival": false,
                    "closedDeparture": false, "market": "public", "partyId": "",
                    "package": "", "active": true,
                    "childBands": [{"minAge": 0, "maxAge": 5, "price": 0}],
                    "calendar": [{"date": "2026-01-02", "price": 777,
                                  "stopSell": true, "closedArrival": false,
                                  "closedDeparture": false}],
                    "collection": {"method": "pay_at_hotel", "depositPercent": 30,
                                   "changesAllowed": true}
                })
            )
        );
    }

    #[test]
    fn guest_insert_matches_the_ts_golden_record_and_drops_party_id() {
        let mut records = base_records();
        let row = ImportGuestRow {
            key: "g1",
            existing_id: None,
            party_id: Some("party-9"),
            name: " Guest One ",
            email: "",
            phone: "081",
        };
        let id = plan_import_guest_row(&mut records, "batch-1", &row, 43).unwrap();
        assert_eq!(id, "pms-import-d43d70af463b00d84eb03cee8d6af274c6dfeebd");
        // GUEST_NEW from the TS engine run; the definition partyId is
        // stripped by the engine schema and never stored on the guest.
        assert_eq!(
            records.last().unwrap(),
            &record(
                "pms-import-d43d70af463b00d84eb03cee8d6af274c6dfeebd",
                "guest",
                1,
                43,
                json!({
                    "name": "Guest One", "email": "", "phone": "081",
                    "nationality": "", "documentRef": "", "notes": ""
                })
            )
        );
    }

    #[test]
    fn guest_update_matches_the_ts_merge_semantics() {
        let mut records = vec![record(
            "guest-9",
            "guest",
            2,
            7,
            json!({
                "name": "Old", "email": "old@x.co", "phone": "1",
                "nationality": "TH", "documentRef": "D1", "notes": "keep?",
                "preferredLanguage": "th",
                "serviceRequests": [{"id": "sr1", "text": "towel",
                                     "state": "open", "createdAt": 1,
                                     "createdBy": "u", "updatedAt": 1,
                                     "updatedBy": "u"}]
            }),
        )];
        let mut input = GuestSaveInput::import_defaults("New Name", "", "2");
        input.id = Some("guest-9".into());
        plan_guest_save(&mut records, &input, "unused", 42).unwrap();
        // GUEST_UPD from the TS engine run, plus the absent-optional
        // spread dropping preferredLanguage: defaulted fields reset,
        // serviceRequests survive, data carries its own id.
        assert_eq!(
            records.last().unwrap(),
            &record(
                "guest-9",
                "guest",
                3,
                42,
                json!({
                    "name": "New Name", "email": "", "phone": "2",
                    "nationality": "", "documentRef": "", "notes": "",
                    "serviceRequests": [{"id": "sr1", "text": "towel",
                                         "state": "open", "createdAt": 1,
                                         "createdBy": "u", "updatedAt": 1,
                                         "updatedBy": "u"}],
                    "id": "guest-9"
                })
            )
        );
    }

    #[test]
    fn rate_semantic_failures_keep_the_ts_codes_and_messages() {
        // RATE_BAD_DATES / RATE_UNKNOWN_TYPE from the TS engine run.
        let mut records = base_records();
        let row = ImportRateRow {
            key: "bad-dates",
            existing_id: None,
            name: "Bad",
            type_key: "std",
            from: "2026-12-31",
            to: "2026-01-01",
            price_minor: 1_000,
        };
        let error =
            plan_import_rate_row(&mut records, "batch-1", &row, &type_map(), 42).unwrap_err();
        assert_eq!(error.code, "PMS_INVALID_DATES");
        assert_eq!(error.message, "Invalid rate period or number of nights");
        assert_eq!(error.kind, FailureKind::Conflict);
        assert_eq!(records.len(), 1, "a failed planner inserts nothing");

        let mut input =
            RateSaveInput::import_defaults("X", "type-1", "2026-01-01", "2026-01-02", 5);
        input.min_nights = 10;
        input.max_nights = 2;
        let error = plan_rate_save(&mut records, &input, "new-1", 42).unwrap_err();
        assert_eq!(error.code, "PMS_INVALID_DATES");

        let input =
            RateSaveInput::import_defaults("X", "missing-type", "2026-01-01", "2026-01-02", 5);
        let error = plan_rate_save(&mut records, &input, "new-1", 42).unwrap_err();
        assert_eq!(error.code, "PMS_RECORD_NOT_FOUND");
        assert_eq!(error.message, "Record not found in this hotel");
        assert_eq!(error.kind, FailureKind::NotFound);

        // Unknown in-batch typeKey fails at resolve, before the engine.
        let row = ImportRateRow {
            key: "base",
            existing_id: None,
            name: "Base",
            type_key: "missing",
            from: "2026-01-01",
            to: "2026-12-31",
            price_minor: 1_000,
        };
        let error =
            plan_import_rate_row(&mut records, "batch-1", &row, &type_map(), 42).unwrap_err();
        assert_eq!(error.code, "PMS_IMPORT_REFERENCE");
        assert_eq!(error.message, "Unknown roomTypes key: missing");
        assert_eq!(
            error.to_report_error("rates", "base"),
            PreviewReportError {
                row: "rates.base".into(),
                code: "PMS_IMPORT_REFERENCE".into(),
                message: "Unknown roomTypes key: missing".into(),
            }
        );
    }

    #[test]
    fn rate_and_guest_shape_failures_are_structural() {
        // TS engine outcomes for these inputs (same bun run): ZodError
        // (price refine, market enum, child-band superRefine, guest name
        // min, guest email format) — aborting TS simulate. The Rust
        // planner reports the documented structural code instead.
        let mut records = base_records();
        for mutate in [
            |i: &mut RateSaveInput| i.price = 0,
            |i: &mut RateSaveInput| i.market = "vip".to_owned(),
            |i: &mut RateSaveInput| i.name = "  ".to_owned(),
            |i: &mut RateSaveInput| i.included_guests = 0,
            |i: &mut RateSaveInput| {
                i.child_bands = Some(vec![
                    ChildBandInput {
                        min_age: 0,
                        max_age: 5,
                        price: 0,
                    },
                    ChildBandInput {
                        min_age: 5,
                        max_age: 9,
                        price: 0,
                    },
                ]);
            },
            |i: &mut RateSaveInput| {
                i.child_bands = Some(vec![ChildBandInput {
                    min_age: 9,
                    max_age: 5,
                    price: 0,
                }]);
            },
            |i: &mut RateSaveInput| i.from = "2026-02-30".to_owned(),
        ] {
            let mut input =
                RateSaveInput::import_defaults("X", "type-1", "2026-01-01", "2026-01-02", 5);
            mutate(&mut input);
            let error = plan_rate_save(&mut records, &input, "new-1", 42).unwrap_err();
            assert_eq!(error.code, "PMS_IMPORT_SIMULATE_INVALID");
            assert_eq!(error.kind, FailureKind::InvalidInput);
        }
        // Child-band messages keep the retained Zod superRefine texts.
        let mut input =
            RateSaveInput::import_defaults("X", "type-1", "2026-01-01", "2026-01-02", 5);
        input.child_bands = Some(vec![ChildBandInput {
            min_age: 9,
            max_age: 5,
            price: 0,
        }]);
        assert_eq!(
            plan_rate_save(&mut records, &input, "new-1", 42)
                .unwrap_err()
                .message,
            "Child age range is reversed"
        );
        assert_eq!(records.len(), 1);

        for input in [
            GuestSaveInput::import_defaults("  ", "", ""),
            GuestSaveInput::import_defaults("Ok", "not-an-email", ""),
        ] {
            let error = plan_guest_save(&mut records, &input, "new-1", 42).unwrap_err();
            assert_eq!(error.code, "PMS_IMPORT_SIMULATE_INVALID");
        }
        // Updating a missing guest is the engine not-found, not shape.
        let mut input = GuestSaveInput::import_defaults("Ok", "", "");
        input.id = Some("missing".into());
        let error = plan_guest_save(&mut records, &input, "new-1", 42).unwrap_err();
        assert_eq!(error.code, "PMS_RECORD_NOT_FOUND");
    }

    #[test]
    fn simulate_row_duplicate_rollback_and_retry_parity() {
        let mut records = base_records();
        let mut map: HashMap<String, String> = HashMap::new();
        let types = type_map();
        let row = ImportRateRow {
            key: "base",
            existing_id: None,
            name: "Base",
            type_key: "std",
            from: "2026-01-01",
            to: "2026-12-31",
            price_minor: 1_000,
        };
        let first = simulate_row(&mut records, "rates", "base", &mut map, |records| {
            plan_import_rate_row(records, "batch-1", &row, &types, 42)
        })
        .unwrap();
        assert_eq!(map.get("base"), Some(&first));
        assert_eq!(records.len(), 2);

        // Duplicate successful key: rejected before running, no mutation.
        let error = simulate_row(&mut records, "rates", "base", &mut map, |records| {
            plan_import_rate_row(records, "batch-1", &row, &types, 43)
        })
        .unwrap_err();
        assert_eq!(error.code, "PMS_IMPORT_DUPLICATE");
        assert_eq!(error.message, "Duplicate source key: base");
        assert_eq!(records.len(), 2);

        // A failing row rolls back its own partial writes and does not
        // claim the key, so the same key can succeed on a retry.
        let bad = ImportRateRow {
            key: "retry",
            from: "2026-12-31",
            to: "2026-01-01",
            ..row
        };
        let error = simulate_row(&mut records, "rates", "retry", &mut map, |records| {
            plan_import_rate_row(records, "batch-1", &bad, &types, 44)
        })
        .unwrap_err();
        assert_eq!(error.code, "PMS_INVALID_DATES");
        assert!(!map.contains_key("retry"));
        assert_eq!(records.len(), 2);
        let good = ImportRateRow {
            key: "retry",
            ..row
        };
        simulate_row(&mut records, "rates", "retry", &mut map, |records| {
            plan_import_rate_row(records, "batch-1", &good, &types, 45)
        })
        .unwrap();
        assert!(map.contains_key("retry"));
    }

    #[test]
    fn existing_id_rows_short_circuit_without_engine_or_resolve() {
        let mut records = vec![
            room_type(),
            record("rate-9", "rate", 3, 7, json!({"name": "Old"})),
            record("guest-9", "guest", 2, 7, json!({"name": "Old"})),
        ];
        // Unknown typeKey is never resolved for an existingId row.
        let row = ImportRateRow {
            key: "base",
            existing_id: Some("rate-9"),
            name: "Ignored",
            type_key: "missing",
            from: "2026-01-01",
            to: "2026-12-31",
            price_minor: 1_000,
        };
        assert_eq!(
            plan_import_rate_row(&mut records, "batch-1", &row, &HashMap::new(), 42).unwrap(),
            "rate-9"
        );
        let guest = ImportGuestRow {
            key: "g1",
            existing_id: Some("guest-9"),
            party_id: None,
            name: "Ignored",
            email: "",
            phone: "",
        };
        assert_eq!(
            plan_import_guest_row(&mut records, "batch-1", &guest, 42).unwrap(),
            "guest-9"
        );
        // Untouched: versions and timestamps are exactly as loaded.
        assert_eq!(find_record(&records, "rate", "rate-9").unwrap().version, 3);
        assert_eq!(
            find_record(&records, "guest", "guest-9").unwrap().version,
            2
        );

        let missing = ImportRateRow {
            existing_id: Some("missing"),
            ..row
        };
        let error = plan_import_rate_row(&mut records, "batch-1", &missing, &HashMap::new(), 42)
            .unwrap_err();
        assert_eq!(error.code, "PMS_RECORD_NOT_FOUND");
    }

    #[test]
    fn planning_is_deterministic_across_replays() {
        let run = || {
            let mut records = base_records();
            let row = ImportRateRow {
                key: "base",
                existing_id: None,
                name: "Base",
                type_key: "std",
                from: "2026-01-01",
                to: "2026-12-31",
                price_minor: 100_000,
            };
            plan_import_rate_row(&mut records, "batch-1", &row, &type_map(), 42).unwrap();
            records
        };
        assert_eq!(run(), run());
    }

    fn opening_input() -> ReservationOpeningInput<'static> {
        ReservationOpeningInput {
            arrival: "2026-01-02",
            departure: "2026-01-05",
            state: "reserved",
            room_key: Some("r1"),
            cutover_date: "2026-01-01",
            opening_due: 0,
            opening_advance: 500,
            opening_advance_tax: 0,
            opening_invoice_id: None,
        }
    }

    #[test]
    fn reservation_opening_rules_follow_the_ts_order_and_codes() {
        assert!(validate_reservation_opening(&opening_input()).is_ok());

        let dates = [
            ReservationOpeningInput {
                departure: "2026-01-01",
                ..opening_input()
            },
            ReservationOpeningInput {
                departure: "2026-01-02",
                ..opening_input()
            },
        ];
        for input in dates {
            let error = validate_reservation_opening(&input).unwrap_err();
            assert_eq!(error.code, "PMS_IMPORT_DATES");
            assert_eq!(
                error.message,
                "Import only open stays departing after the cutover date."
            );
        }

        let room = [
            ReservationOpeningInput {
                state: "in_house",
                room_key: None,
                ..opening_input()
            },
            ReservationOpeningInput {
                state: "in_house",
                arrival: "2026-01-03",
                departure: "2026-01-05",
                ..opening_input()
            },
        ];
        for input in room {
            let error = validate_reservation_opening(&input).unwrap_err();
            assert_eq!(error.code, "PMS_IMPORT_ROOM");
            assert_eq!(
                error.message,
                "An in-house stay needs an assigned room and an arrival on or before cutover."
            );
        }
        // In-house on cutover with a room is fine.
        assert!(
            validate_reservation_opening(&ReservationOpeningInput {
                state: "in_house",
                arrival: "2026-01-01",
                ..opening_input()
            })
            .is_ok()
        );

        let error = validate_reservation_opening(&ReservationOpeningInput {
            opening_advance_tax: 501,
            ..opening_input()
        })
        .unwrap_err();
        assert_eq!(error.code, "PMS_IMPORT_TAX");
        assert_eq!(
            error.message,
            "Prepaid tax cannot exceed the advance balance."
        );

        let error = validate_reservation_opening(&ReservationOpeningInput {
            opening_due: 100,
            ..opening_input()
        })
        .unwrap_err();
        assert_eq!(error.code, "PMS_IMPORT_RECEIVABLE");
        assert_eq!(
            error.message,
            "Opening receivables need the original Finance opening invoice ID."
        );
        assert!(
            validate_reservation_opening(&ReservationOpeningInput {
                opening_due: 100,
                opening_invoice_id: Some("inv-1"),
                ..opening_input()
            })
            .is_ok()
        );

        // Precedence: dates > room > tax > receivable.
        let error = validate_reservation_opening(&ReservationOpeningInput {
            departure: "2026-01-01",
            opening_advance_tax: 999,
            opening_due: 100,
            ..opening_input()
        })
        .unwrap_err();
        assert_eq!(error.code, "PMS_IMPORT_DATES");
        let error = validate_reservation_opening(&ReservationOpeningInput {
            state: "in_house",
            room_key: None,
            opening_advance_tax: 999,
            opening_due: 100,
            ..opening_input()
        })
        .unwrap_err();
        assert_eq!(error.code, "PMS_IMPORT_ROOM");
        let error = validate_reservation_opening(&ReservationOpeningInput {
            opening_advance_tax: 999,
            opening_due: 100,
            ..opening_input()
        })
        .unwrap_err();
        assert_eq!(error.code, "PMS_IMPORT_TAX");
    }

    #[test]
    fn opening_pockets_and_entry_record_match_the_ts_synthesis() {
        let facts = opening_pocket_facts("batch-1", "res1", 100, 0, 25);
        assert_eq!(facts.len(), 2, "zero advance is skipped");
        assert_eq!(facts[0].pocket, "due");
        assert_eq!(facts[0].kind, "charge");
        assert_eq!(facts[0].total, 100);
        assert_eq!(
            facts[0].entry_id,
            "pms-import-d6d94317b04e3de761ed86b2b7a5971a5b51c3f2"
        );
        assert_eq!(facts[0].source_key, "opening:batch-1:res1:due");
        assert_eq!(facts[1].pocket, "deposit");
        assert_eq!(facts[1].kind, "deposit");

        assert_eq!(
            opening_pocket_facts("batch-1", "res1", 0, 500, 0)[0].kind,
            "payment"
        );
        assert!(opening_pocket_facts("batch-1", "res1", 0, 0, 0).is_empty());

        // Entry data quoted from import.ts:236-238.
        let entry = opening_entry_record(&OpeningEntryInput {
            batch_id: "batch-1",
            reservation_key: "res1",
            pocket: "due",
            total: 100,
            guest_account_id: "ga-1",
            stay_id: "stay-1",
            cutover_date: "2026-01-01",
            source: "legacy",
            user_id: "u1",
            now: 42,
        });
        assert_eq!(
            entry,
            record(
                "pms-import-d6d94317b04e3de761ed86b2b7a5971a5b51c3f2",
                "entry",
                1,
                42,
                json!({
                    "guestAccountId": "ga-1", "stayId": "stay-1",
                    "date": "2026-01-01", "kind": "charge",
                    "description": "Opening due · legacy res1",
                    "total": 100, "net": 0, "service": 0, "tax": 0,
                    "method": "opening", "reference": "batch-1",
                    "sourceKey": "opening:batch-1:res1:due",
                    "originalId": "", "shiftId": "", "actorId": "u1",
                    "at": 42
                })
            )
        );
    }
}
