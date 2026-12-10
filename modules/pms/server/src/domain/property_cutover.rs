//! Native PMS property cutover facts (pure).
//!
//! The retained TypeScript import flow gates preview, approve and apply on
//! `checkCutover(snapshot, definition)` (`application/import.ts:247-254`):
//! the property version must equal the definition's expected version, the
//! property's open business date must equal the cutover date, and Finance
//! must have approved the hotel's THB accounts. The same snapshot also
//! supplies `branchId` (command scope) and `config.chartId` (opening-journal
//! verification) to those commands. Native import writes read none of these
//! facts today; this module is the pure projection and the exact gate.
//!
//! Source facts are one `pms_properties` row (the row already read by the
//! room-board owner read: `version`, `business_date`, `state`, `branch_id`,
//! `config_json`) plus the `config_json` keys `currency`, `chartId`,
//! `approvedBy` and the five opening-verification control accounts under
//! `accounts` (`domain/pms-model.ts` `Property`/`Config`). No SQL, no
//! locking and no cross-owner value lives here.
use crate::domain::room_board::PmsPropertyRow;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;

/// The five `config.accounts` control accounts the retained opening
/// verification reads (`receivable`, `advance`, `deposit`, `prepaidTax`,
/// `tax` — `domain/pms-model.ts` `Config.accounts`). Each is `None` when
/// the key is absent, not a string or empty, matching the falsy treatment
/// the retained flow gives an unconfigured account.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CutoverAccounts {
    pub receivable: Option<String>,
    pub advance: Option<String>,
    pub deposit: Option<String>,
    pub prepaid_tax: Option<String>,
    pub tax: Option<String>,
}

/// The cutover facts one property row contributes to an import command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutoverFacts {
    pub property_version: i64,
    pub business_date: String,
    pub state: String,
    /// `config.currency`; `None` when the key is absent, not a string or empty.
    pub currency: Option<String>,
    /// `config.chartId`; `None` when absent, not a string or empty.
    pub chart_id: Option<String>,
    /// `config.accounts` control accounts; see [`CutoverAccounts`].
    pub accounts: CutoverAccounts,
    /// `config.approvedBy`; `None` when absent, null, not a string or empty
    /// (the retained flow treats every falsy value as unapproved).
    pub approved_by: Option<String>,
    pub branch_id: String,
}

pub fn request_invalid() -> BusinessError {
    BusinessError::invalid(
        "PMS_CUTOVER_FACTS_REQUEST_INVALID",
        "Use one bounded property cutover read.",
    )
}

pub fn read_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PMS_CUTOVER_FACTS_READ_INVALID",
        "The property cutover facts could not be read.",
    )
}

pub fn not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "PMS_NOT_FOUND",
        "Hotel not found in this workspace.",
    )
}

fn conflict(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::new(FailureKind::Conflict, code, message)
}

/// The retained route bounds `propertyId` (max 160) and the Company selector
/// is composition-supplied; both are checked as bounded tokens here and are
/// never trusted as authority.
pub fn validate(company_id: &str, property_id: &str) -> Result<(), BusinessError> {
    let bounded = |value: &str, max: usize| {
        !value.is_empty()
            && value.len() <= max
            && value.chars().count() <= max
            && !value.chars().any(char::is_control)
    };
    if !bounded(company_id, 200) || !bounded(property_id, 160) {
        return Err(request_invalid());
    }
    Ok(())
}

fn config_text(config: &Value, key: &str) -> Option<String> {
    config
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Project one already-read `pms_properties` row into cutover facts. A row
/// owned by another Company reads as absent (`Ok(None)`), exactly as the
/// retained snapshot read conceals foreign properties; malformed
/// `config_json` fails closed instead of guessing an approval state.
pub fn project_cutover_facts(
    row: &PmsPropertyRow,
    company_id: &str,
) -> Result<Option<CutoverFacts>, BusinessError> {
    if row.company_id != company_id {
        return Ok(None);
    }
    let config: Value = serde_json::from_str(&row.config_json).map_err(|_| read_invalid())?;
    let account = |key: &str| {
        config
            .get("accounts")
            .and_then(|accounts| accounts.get(key))
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    Ok(Some(CutoverFacts {
        property_version: row.version,
        business_date: row.business_date.clone(),
        state: row.state.clone(),
        currency: config_text(&config, "currency"),
        chart_id: config_text(&config, "chartId"),
        accounts: CutoverAccounts {
            receivable: account("receivable"),
            advance: account("advance"),
            deposit: account("deposit"),
            prepaid_tax: account("prepaidTax"),
            tax: account("tax"),
        },
        approved_by: config_text(&config, "approvedBy"),
        branch_id: row.branch_id.clone(),
    }))
}

/// The retained `checkCutover` gate, in its original order and with its
/// original codes and messages: stale version first, then the open business
/// date, then the approved THB accounting configuration.
pub fn check_cutover(
    facts: &CutoverFacts,
    expected_version: i64,
    cutover_date: &str,
) -> Result<(), BusinessError> {
    if facts.property_version != expected_version {
        return Err(conflict(
            "PMS_IMPORT_STALE",
            "Hotel records changed. Preview a fresh batch.",
        ));
    }
    if facts.business_date != cutover_date || facts.state != "open" {
        return Err(conflict(
            "PMS_IMPORT_CUTOVER",
            "Use the hotel's open business date as the cutover date.",
        ));
    }
    if facts.currency.as_deref() != Some("THB") || facts.approved_by.is_none() {
        return Err(conflict(
            "PMS_IMPORT_ACCOUNTING",
            "Finance must approve the hotel's THB accounts before importing.",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(company_id: &str, config: Value) -> PmsPropertyRow {
        PmsPropertyRow {
            id: "property-1".into(),
            company_id: company_id.into(),
            branch_id: "north".into(),
            name: "Riverside".into(),
            business_date: "2026-11-01".into(),
            state: "open".into(),
            config_json: config.to_string(),
            version: 3,
        }
    }

    fn config() -> Value {
        json!({
            "currency": "THB", "chartId": "chart-1", "approvedBy": "reviewer",
            "accounts": {
                "receivable": "acct-receivable", "advance": "acct-advance",
                "deposit": "acct-deposit", "prepaidTax": "acct-prepaid-tax",
                "tax": "acct-tax", "cash": "acct-cash"
            }
        })
    }

    fn facts() -> CutoverFacts {
        project_cutover_facts(&row("company", config()), "company")
            .unwrap()
            .unwrap()
    }

    #[test]
    fn projection_extracts_every_cutover_fact() {
        let facts = facts();
        assert_eq!(
            facts,
            CutoverFacts {
                property_version: 3,
                business_date: "2026-11-01".into(),
                state: "open".into(),
                currency: Some("THB".into()),
                chart_id: Some("chart-1".into()),
                accounts: CutoverAccounts {
                    receivable: Some("acct-receivable".into()),
                    advance: Some("acct-advance".into()),
                    deposit: Some("acct-deposit".into()),
                    prepaid_tax: Some("acct-prepaid-tax".into()),
                    tax: Some("acct-tax".into()),
                },
                approved_by: Some("reviewer".into()),
                branch_id: "north".into(),
            }
        );
    }

    #[test]
    fn foreign_company_and_missing_config_keys_fail_closed() {
        assert!(
            project_cutover_facts(&row("other", config()), "company")
                .unwrap()
                .is_none()
        );
        let bare = project_cutover_facts(
            &row(
                "company",
                json!({"currency": "", "chartId": null, "approvedBy": null}),
            ),
            "company",
        )
        .unwrap()
        .unwrap();
        assert_eq!(bare.currency, None);
        assert_eq!(bare.chart_id, None);
        assert_eq!(bare.approved_by, None);
        // No `accounts` object projects as five absent control accounts.
        assert_eq!(bare.accounts, CutoverAccounts::default());
        // Empty-string account ids are absent, like every other config text.
        let empty_accounts = project_cutover_facts(
            &row(
                "company",
                json!({"accounts": {"receivable": "", "advance": 7, "tax": null}}),
            ),
            "company",
        )
        .unwrap()
        .unwrap();
        assert_eq!(empty_accounts.accounts, CutoverAccounts::default());
        let mut bad = row("company", config());
        bad.config_json = "{not json".into();
        assert_eq!(
            project_cutover_facts(&bad, "company").unwrap_err().code,
            "PMS_CUTOVER_FACTS_READ_INVALID"
        );
    }

    #[test]
    fn check_cutover_mirrors_retained_order_codes_and_pass() {
        assert!(check_cutover(&facts(), 3, "2026-11-01").is_ok());
        // Stale version wins over every later failure, as in the oracle.
        let mut stale = facts();
        stale.state = "closing".into();
        stale.currency = None;
        assert_eq!(
            check_cutover(&stale, 2, "2026-11-01").unwrap_err().code,
            "PMS_IMPORT_STALE"
        );
        // Business date and open state share the cutover failure.
        assert_eq!(
            check_cutover(&facts(), 3, "2026-11-02").unwrap_err().code,
            "PMS_IMPORT_CUTOVER"
        );
        let mut closed = facts();
        closed.state = "closing".into();
        assert_eq!(
            check_cutover(&closed, 3, "2026-11-01").unwrap_err().code,
            "PMS_IMPORT_CUTOVER"
        );
        // THB + an approver are both required; chartId is not part of the gate.
        let mut unapproved = facts();
        unapproved.approved_by = None;
        assert_eq!(
            check_cutover(&unapproved, 3, "2026-11-01")
                .unwrap_err()
                .code,
            "PMS_IMPORT_ACCOUNTING"
        );
        let mut wrong_currency = facts();
        wrong_currency.currency = Some("USD".into());
        assert_eq!(
            check_cutover(&wrong_currency, 3, "2026-11-01")
                .unwrap_err()
                .code,
            "PMS_IMPORT_ACCOUNTING"
        );
        let mut no_chart = facts();
        no_chart.chart_id = None;
        assert!(check_cutover(&no_chart, 3, "2026-11-01").is_ok());
    }
}
