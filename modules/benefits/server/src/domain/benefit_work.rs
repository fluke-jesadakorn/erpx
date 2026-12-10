//! Native Benefits election work-queue row policy.
//!
//! This is the native successor of the retained TypeScript `benefitWork`
//! (`adapters/benefits-native-read.ts`) over the native workspace elections
//! read: the workspace actor policy, `people.benefits` history entitlement,
//! worker resolution, reviewer/self scope and People legal-name projection
//! are applied by the application use case exactly as the workspace read
//! applied them; this module validates the election rows (including the
//! per-election `acknowledged_by` the workspace list does not carry) and
//! pre-filters `released`/`cancelled` before the retained
//! `benefitWorkItems` mapping (`domain/benefits.ts`) is applied verbatim:
//! review statuses, can-act, queue, relationships, title/detail/href and
//! next action.
//!
//! Purchase facts stay binding-supplied: the caller supplies the
//! [`BenefitsPurchaseControls`] (or, at the Work Projection probe, only its
//! settle-existing fact) and this module applies the retained redaction
//! byte-for-byte — without settle-existing authority the items stay visible
//! but lose their action fact, their `todo` queue and their `approval`
//! relationship. A purchase without history contributes no items at all
//! ([`purchase_visible`]); the application use case additionally maps the
//! workspace history refusal itself to an empty queue.
//!
//! Branch/department never scope these rows: the retained workspace
//! elections read is Company-scoped and then reviewer- (all Company
//! persons) or self-scoped (the actor's current worker Person), exactly
//! like the workspace it is derived from. The workforce branch/department
//! scope belongs to the generic record-purchases `visible()` policy, not
//! to `benefitWork`.

use crate::domain::workspace::{
    ordered, source_invalid, too_large, valid_identifier, valid_name, BenefitElectionRow,
    BenefitsActor, BenefitsPurchaseControls, BenefitsWorker, ELECTION_LIMIT, NAME_LIMIT,
};
use erpx_platform_shared_server::public::BusinessError;
use std::collections::BTreeSet;

/// One active election work row: the validated workspace election plus the
/// per-election acknowledger the workspace list projection omits. This is
/// field-for-field the row the Work Projection `benefit_rows` probe
/// consumes (`BenefitElectionWorkRow` there wraps the same
/// [`BenefitElectionRow`]).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BenefitWorkElectionRow {
    pub election: BenefitElectionRow,
    pub acknowledged_by: Option<String>,
}

/// The bound work read: the active election rows plus the workspace
/// purchase settle-existing fact. `None` is disabled enforcement (or no
/// purchase requirement), which the retained redaction leaves untouched.
#[derive(Clone, Debug, PartialEq)]
pub struct BenefitWorkRows {
    pub rows: Vec<BenefitWorkElectionRow>,
    pub settle_existing: Option<bool>,
}

impl BenefitWorkRows {
    pub fn empty(settle_existing: Option<bool>) -> Self {
        Self {
            rows: Vec::new(),
            settle_existing,
        }
    }
}

/// Retained `benefitWork` pre-filter: `released` and `cancelled` elections
/// never reach the work mapping. Applied after workspace validation, so an
/// invalid terminal row still fails the read closed exactly as the native
/// workspace read failed before `benefitWork` filtered it.
pub fn is_work_status(status: &str) -> bool {
    status != "released" && status != "cancelled"
}

impl BenefitWorkElectionRow {
    /// Retained review statuses (`submitted`/`acknowledged`): these carry
    /// the `approval` relationship and the reviewer can-act rule.
    pub fn is_review(&self) -> bool {
        matches!(self.election.status.as_str(), "submitted" | "acknowledged")
    }

    /// Retained `canAct`: review rows are actionable by a reviewer who has
    /// not already acknowledged this election; other rows are actionable
    /// only by their own Person (`actor_person_id` is the Work Projection
    /// caller's current Person, `""` when the actor has none, mirroring
    /// the retained Rust mapper).
    pub fn can_act(&self, actor_person_id: &str, actor_user_id: &str, can_review: bool) -> bool {
        if self.is_review() {
            can_review
                && (self.election.status != "acknowledged"
                    || self.acknowledged_by.as_deref() != Some(actor_user_id))
        } else {
            self.election.person_id == actor_person_id
        }
    }

    pub fn queue(
        &self,
        actor_person_id: &str,
        actor_user_id: &str,
        can_review: bool,
    ) -> &'static str {
        if self.can_act(actor_person_id, actor_user_id, can_review) {
            "todo"
        } else {
            "waiting"
        }
    }

    /// Retained relationships: `requested` for the actor's own Person,
    /// `team` otherwise, plus `approval` on review rows.
    pub fn relationships(&self, actor_person_id: &str) -> Vec<&'static str> {
        let mut values = vec![if self.election.person_id == actor_person_id {
            "requested"
        } else {
            "team"
        }];
        if self.is_review() {
            values.push("approval");
        }
        values
    }

    pub fn title(&self) -> String {
        format!("Benefits · {}", self.election.plan_name)
    }

    pub fn detail(&self) -> String {
        format!("{} · {}", self.election.employee_name, self.election.status)
    }

    pub fn href(&self) -> String {
        format!("/benefits/{}", self.election.id)
    }

    pub fn next_action(&self) -> &'static str {
        match self.election.status.as_str() {
            "elected" => "Submit election",
            "submitted" => "Record provider acknowledgement",
            _ => "Release payroll input",
        }
    }

    /// The exact presentation fields the retained mapping emitted. The
    /// retained item set no `dueAt`, `responsibleQueue` or `blocker`, so
    /// `due_at`/`blocker` stay `None` and no responsible queue is invented;
    /// a Work Projection mapper that populates its presentation record
    /// must derive any responsible-queue label from
    /// [`Self::relationships`]/[`Self::queue`] itself.
    pub fn presentation(&self) -> BenefitWorkPresentation {
        BenefitWorkPresentation {
            title: self.title(),
            detail: self.detail(),
            status: self.election.status.clone(),
            due_at: None,
            next_action: self.next_action().to_owned(),
            blocker: None,
            href: self.href(),
        }
    }

    /// Purchase-redacted action fact, mirroring the retained `benefitWork`
    /// overlay: with a purchase lacking settle-existing authority every
    /// row loses its action fact.
    pub fn purchase_can_act(
        &self,
        actor_person_id: &str,
        actor_user_id: &str,
        can_review: bool,
        purchase: Option<&BenefitsPurchaseControls>,
    ) -> bool {
        if purchase_contribution_redacted(purchase) {
            false
        } else {
            self.can_act(actor_person_id, actor_user_id, can_review)
        }
    }

    /// Purchase-redacted queue: redacted rows always wait.
    pub fn purchase_queue(
        &self,
        actor_person_id: &str,
        actor_user_id: &str,
        can_review: bool,
        purchase: Option<&BenefitsPurchaseControls>,
    ) -> &'static str {
        if purchase_contribution_redacted(purchase) {
            "waiting"
        } else {
            self.queue(actor_person_id, actor_user_id, can_review)
        }
    }

    /// Purchase-redacted relationships: redaction strips `approval` and
    /// keeps the `requested`/`team` base relationship.
    pub fn purchase_relationships(
        &self,
        actor_person_id: &str,
        purchase: Option<&BenefitsPurchaseControls>,
    ) -> Vec<&'static str> {
        let mut values = self.relationships(actor_person_id);
        if purchase_contribution_redacted(purchase) {
            values.retain(|value| *value != "approval");
        }
        values
    }
}

/// The presentation fields of one retained benefit work item. `due_at` and
/// `blocker` are always `None`: the retained mapping never set them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BenefitWorkPresentation {
    pub title: String,
    pub detail: String,
    pub status: String,
    pub due_at: Option<i64>,
    pub next_action: String,
    pub blocker: Option<String>,
    pub href: String,
}

fn purchase_contribution_redacted(purchase: Option<&BenefitsPurchaseControls>) -> bool {
    purchase.is_some_and(|purchase| !purchase.settle_existing)
}

/// Retained history gate: a purchase without history contributes no items
/// at all. `None` (disabled enforcement) leaves the rows untouched.
pub fn purchase_visible(purchase: Option<&BenefitsPurchaseControls>) -> bool {
    purchase.is_none_or(|purchase| purchase.history)
}

/// The settle-existing fact a Work Projection binding supplies from the
/// same purchase controls: `None` leaves the retained redaction untouched.
pub fn settle_existing_of(purchase: Option<&BenefitsPurchaseControls>) -> Option<bool> {
    purchase.map(|purchase| purchase.settle_existing)
}

/// Fill the work-row employee names through the People legal-name port.
/// Exactly one current name for every distinct election Person is
/// required, mirroring the workspace projection.
pub(crate) fn apply_work_employee_names(
    rows: &mut [BenefitWorkElectionRow],
    names: Vec<(String, String)>,
) -> Result<(), BusinessError> {
    let mut requested = BTreeSet::new();
    for row in rows.iter() {
        requested.insert(row.election.person_id.clone());
    }
    if names.len() != requested.len() {
        return Err(source_invalid());
    }
    let mut resolved = std::collections::BTreeMap::new();
    for (person_id, name) in names {
        if !requested.contains(&person_id)
            || !valid_name(&name, NAME_LIMIT)
            || resolved.insert(person_id, name).is_some()
        {
            return Err(source_invalid());
        }
    }
    for row in rows.iter_mut() {
        let Some(name) = resolved.get(&row.election.person_id) else {
            return Err(source_invalid());
        };
        row.election.employee_name = name.clone();
    }
    Ok(())
}

/// Validate the workspace election rows exactly as `validate_workspace`
/// did (Company scope, self/reviewer scope, row shapes, deterministic
/// `updated_at DESC, id` order, uniqueness and the `ELECTION_LIMIT`
/// bound), validate each `acknowledged_by`, then retain only the active
/// work statuses in the workspace order.
pub fn validate_work_rows(
    actor: &BenefitsActor,
    worker: Option<&BenefitsWorker>,
    reviewer: bool,
    rows: Vec<BenefitWorkElectionRow>,
) -> Result<Vec<BenefitWorkElectionRow>, BusinessError> {
    if rows.len() > ELECTION_LIMIT {
        return Err(too_large());
    }
    if !ordered(
        &rows,
        |row| row.election.updated_at,
        |row| row.election.id.as_str(),
    ) {
        return Err(source_invalid());
    }
    let mut seen = BTreeSet::new();
    for row in &rows {
        row.election.validate(actor, worker, reviewer)?;
        if row
            .acknowledged_by
            .as_deref()
            .is_some_and(|value| !valid_identifier(value))
            || !seen.insert(row.election.id.clone())
        {
            return Err(source_invalid());
        }
    }
    Ok(rows
        .into_iter()
        .filter(|row| is_work_status(&row.election.status))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::workspace::BenefitsActor;
    use erpx_platform_shared_server::public::CompanyId;

    fn actor() -> BenefitsActor {
        BenefitsActor {
            user_id: "actor-user".into(),
            company_id: CompanyId::new("company").unwrap(),
            branch_id: None,
            department_id: None,
            permissions: vec!["records.read".into(), "benefits.review".into()],
            modules: vec!["benefits".into()],
            work_context: "a".repeat(64),
            expires_at: i64::MAX,
        }
    }

    fn worker() -> BenefitsWorker {
        BenefitsWorker {
            person_id: "person-owner".into(),
            engagement_id: "engagement-owner".into(),
        }
    }

    fn row(
        status: &str,
        person_id: &str,
        acknowledged_by: Option<&str>,
        updated_at: i64,
    ) -> BenefitWorkElectionRow {
        BenefitWorkElectionRow {
            election: BenefitElectionRow {
                id: format!("election-{status}-{person_id}"),
                company_id: "company".into(),
                person_id: person_id.into(),
                engagement_id: "engagement-owner".into(),
                plan_id: "plan-family".into(),
                plan_name: "Family medical plan".into(),
                employee_name: "Synthetic Owner".into(),
                plan_version: 1,
                window_id: "window-annual".into(),
                window_version: 1,
                coverage_type: "family".into(),
                currency: "THB".into(),
                employee_deduction_minor: 12_550,
                employer_cost_minor: 30_000,
                effective_from: "2027-01-01".into(),
                effective_to: Some("2027-12-31".into()),
                status: status.into(),
                version: 1,
                created_at: 10,
                updated_at,
            },
            acknowledged_by: acknowledged_by.map(str::to_owned),
        }
    }

    #[test]
    fn presentation_and_mapping_match_benefit_work_items_exactly() {
        let elected = row("elected", "person-owner", None, 50);
        let shown = elected.presentation();
        assert_eq!(shown.title, "Benefits · Family medical plan");
        assert_eq!(shown.detail, "Synthetic Owner · elected");
        assert_eq!(shown.status, "elected");
        assert_eq!(shown.due_at, None);
        assert_eq!(shown.next_action, "Submit election");
        assert_eq!(shown.blocker, None);
        assert_eq!(shown.href, format!("/benefits/{}", elected.election.id));
        assert!(elected.can_act("person-owner", "actor-user", false));
        assert_eq!(elected.queue("person-owner", "actor-user", false), "todo");
        assert_eq!(elected.relationships("person-owner"), vec!["requested"]);
        assert!(!elected.can_act("person-other", "actor-user", false));
        assert_eq!(elected.relationships("person-other"), vec!["team"]);

        let submitted = row("submitted", "person-other", None, 40);
        assert_eq!(submitted.next_action(), "Record provider acknowledgement");
        assert!(submitted.can_act("person-owner", "actor-user", true));
        assert!(!submitted.can_act("person-owner", "actor-user", false));
        assert_eq!(
            submitted.relationships("person-owner"),
            vec!["team", "approval"]
        );
        assert_eq!(submitted.queue("person-owner", "actor-user", true), "todo");

        let acknowledged = row("acknowledged", "person-other", Some("actor-user"), 30);
        assert_eq!(acknowledged.next_action(), "Release payroll input");
        // The reviewer who already acknowledged cannot act again.
        assert!(!acknowledged.can_act("person-owner", "actor-user", true));
        let acknowledged_other = row("acknowledged", "person-other", Some("someone-else"), 30);
        assert!(acknowledged_other.can_act("person-owner", "actor-user", true));
        let acknowledged_none = row("acknowledged", "person-other", None, 30);
        assert!(acknowledged_none.can_act("person-owner", "actor-user", true));
        assert_eq!(
            acknowledged.relationships("person-other"),
            vec!["requested", "approval"]
        );
    }

    #[test]
    fn purchase_redaction_matches_benefit_work_overlay() {
        let draining = BenefitsPurchaseControls {
            new_work: true,
            settle_existing: false,
            history: true,
            revision: "7".into(),
        };
        let submitted = row("submitted", "person-owner", None, 40);
        assert!(purchase_visible(None));
        assert!(purchase_visible(Some(&draining)));
        assert!(!purchase_visible(Some(&BenefitsPurchaseControls {
            history: false,
            ..draining.clone()
        })));
        assert_eq!(settle_existing_of(None), None);
        assert_eq!(settle_existing_of(Some(&draining)), Some(false));

        assert!(!submitted.purchase_can_act("person-owner", "actor-user", true, Some(&draining)));
        assert_eq!(
            submitted.purchase_queue("person-owner", "actor-user", true, Some(&draining)),
            "waiting"
        );
        assert_eq!(
            submitted.purchase_relationships("person-owner", Some(&draining)),
            vec!["requested"]
        );

        let settled = BenefitsPurchaseControls {
            settle_existing: true,
            ..draining
        };
        for purchase in [None, Some(&settled)] {
            assert!(submitted.purchase_can_act("person-owner", "actor-user", true, purchase));
            assert_eq!(
                submitted.purchase_queue("person-owner", "actor-user", true, purchase),
                "todo"
            );
            assert_eq!(
                submitted.purchase_relationships("person-owner", purchase),
                vec!["requested", "approval"]
            );
        }
    }

    #[test]
    fn validation_filters_released_and_cancelled_after_workspace_checks() {
        let rows = vec![
            row("elected", "person-owner", None, 50),
            row("released", "person-owner", Some("reviewer"), 40),
            row("cancelled", "person-owner", None, 30),
            row("acknowledged", "person-owner", Some("reviewer"), 20),
        ];
        let active = validate_work_rows(&actor(), Some(&worker()), false, rows).unwrap();
        assert_eq!(
            active
                .iter()
                .map(|row| row.election.status.as_str())
                .collect::<Vec<_>>(),
            vec!["elected", "acknowledged"]
        );
        assert!(!is_work_status("released"));
        assert!(!is_work_status("cancelled"));
        assert!(is_work_status("elected"));

        // A malformed terminal row still fails closed, as the workspace did.
        let mut bad = row("released", "person-owner", None, 40);
        bad.election.currency = "thb".into();
        assert_eq!(
            validate_work_rows(&actor(), Some(&worker()), false, vec![bad]),
            Err(source_invalid())
        );

        let mut foreign = row("elected", "person-other", None, 50);
        foreign.election.company_id = "foreign".into();
        assert!(validate_work_rows(&actor(), Some(&worker()), true, vec![foreign]).is_err());

        let mut bad_ack = row("acknowledged", "person-owner", Some(""), 50);
        bad_ack.acknowledged_by = Some(String::new());
        assert_eq!(
            validate_work_rows(&actor(), Some(&worker()), false, vec![bad_ack]),
            Err(source_invalid())
        );

        let unordered = vec![
            row("elected", "person-owner", None, 40),
            row("elected", "person-owner", None, 50),
        ];
        assert_eq!(
            validate_work_rows(&actor(), Some(&worker()), false, unordered),
            Err(source_invalid())
        );

        let duplicate = vec![
            row("elected", "person-owner", None, 50),
            row("elected", "person-owner", None, 40),
        ];
        // Same generated id: uniqueness fails before the status filter.
        assert_eq!(
            validate_work_rows(&actor(), Some(&worker()), false, duplicate),
            Err(source_invalid())
        );
    }
}
