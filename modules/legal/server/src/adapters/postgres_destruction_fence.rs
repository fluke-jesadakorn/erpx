//! Owner-local concrete [`PgLegalDestructionExternalFence`] for retained Legal
//! destruction.
//!
//! The checks this crate owns run here, on the caller's serializable unit:
//! the queued-authority re-read (exact source hash/version, actor, assignment,
//! requester, approver) from `destruction_queued_authority`, the real
//! `iam_same_person` independent-review read from `retention_execution`, and
//! the item-kind to capability derivation from the Legal record-policy domain.
//! Stored actor JSON is never treated as authority: the queued image must
//! still capture exactly inside this unit.
//!
//! Three facts are truly cross-owner and stay behind nested ports with
//! fail-closed defaults, so a fence built from the defaults refuses every
//! operation instead of falling back to a successful interpretation:
//! live IAM assignment currency, the scheduled Legal release observation, and
//! the Commercial purchase/history inspection. Composition supplies the real
//! ports (mirroring `ActualExternalPolicy` over the Identity, PMS/Platform
//! Administration and Commercial readers); it must never supply a permissive
//! stand-in. [`LEGAL_DESTRUCTION_FENCE_BLOCKERS`] is the exact blocker list.
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind};
use sqlx::PgConnection;

use crate::adapters::destruction_queued_authority::{
    CurrentLegalQueuedAuthority, read_legal_queued_authority,
};
use crate::adapters::postgres_destruction_bridge::PgLegalDestructionExternalFence;
use crate::adapters::retention_execution::{PgIndependentReview, require_independent_review};
use crate::domain::record_policy::{
    LegalCommercialMode, LegalPurchaseObservation, LegalPurchasePurpose, LegalPurchaseRequirement,
    LegalReleaseObservation, legal_kind_capability,
};

type Error = PgTransactionError<BusinessError>;

/// Exact cross-owner blockers for this fence. Each entry names the fact, the
/// owner port that must decide it, and why this crate cannot decide it alone.
/// Composition wiring is complete only when every blocker has a real port.
pub const LEGAL_DESTRUCTION_FENCE_BLOCKERS: &[&str] = &[
    "iam_assignment_current: live revalidation of the queued native/legacy identity against current Identity assignments; identity-access exposes no connection-bound revalidation (PgQueuedWorkAuthorizer owns its own pools and transaction), so composition must supply LegalDestructionIamPort",
    "scheduled_legal_release: current scheduled Legal release observation; the PMS/platform-administration release reader is composition-owned and this crate has no such dependency, so composition must supply LegalDestructionReleasePort",
    "commercial_purchase_history: current Commercial purchase/history rights for the kind and documents capabilities; the Commercial catalogue reader is composition-owned and this crate must not read Commercial tables, so composition must supply LegalDestructionPurchasePort",
    "manifest_actor_iam: assert_manifest carries no actor or assignment, so current-actor IAM revalidation for manifest minting remains the caller's effective-authority / PgLegalRecordPolicy duty and is not decided by this fence",
];

fn fence_invalid() -> Error {
    BusinessError::invalid(
        "LEGAL_DESTRUCTION_FENCE_INVALID",
        "The destruction fence requires a company and a destruction or item.",
    )
    .into()
}

fn scope_changed() -> Error {
    BusinessError::invalid(
        "LEGAL_OWNER_SCOPE_CHANGED",
        "The actual Legal owner scope changed.",
    )
    .into()
}

fn source_unavailable() -> Error {
    BusinessError::new(
        FailureKind::NotFound,
        "LEGAL_SOURCE_UNAVAILABLE",
        "The Legal source is unavailable.",
    )
    .into()
}

fn release_denied() -> Error {
    BusinessError::new(
        FailureKind::Forbidden,
        "LEGAL_DESTRUCTION_RELEASE_DENIED",
        "The current Legal release does not allow retained destruction.",
    )
    .into()
}

fn package_required() -> Error {
    BusinessError::new(
        FailureKind::Forbidden,
        "PACKAGE_REQUIRED",
        "This Legal source requires its purchased capability or retained history.",
    )
    .into()
}

fn iam_unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_DESTRUCTION_IAM_UNAVAILABLE",
        "The current queued IAM assignment cannot be verified.",
    )
    .into()
}

fn release_unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_DESTRUCTION_RELEASE_UNAVAILABLE",
        "The current Legal release cannot be verified.",
    )
    .into()
}

fn purchase_unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_DESTRUCTION_PURCHASE_UNAVAILABLE",
        "The current Commercial purchase rights cannot be verified.",
    )
    .into()
}

/// Pure bind validation shared by both fence methods; runs before any SQL.
pub(crate) fn validate_destruction_binds(company: &str, destruction: &str) -> Result<(), Error> {
    if company.is_empty() || destruction.is_empty() {
        return Err(fence_invalid());
    }
    Ok(())
}

/// Pure bind validation for the manifest fence; runs before any SQL.
pub(crate) fn validate_manifest_binds(company: &str, item: &str) -> Result<(), Error> {
    if company.is_empty() || item.is_empty() {
        return Err(fence_invalid());
    }
    Ok(())
}

/// History-rights requirements for one item kind: the kind capability plus
/// `legal.documents`, both for retained history. This derivation is
/// Legal-owned (record-policy domain); inspecting the rights is not.
pub fn destruction_history_requirements(
    kind: &str,
) -> Result<Vec<LegalPurchaseRequirement>, Error> {
    let capability = legal_kind_capability(kind)?;
    Ok([
        LegalPurchaseRequirement {
            capability: capability.to_owned(),
            purpose: LegalPurchasePurpose::History,
        },
        LegalPurchaseRequirement {
            capability: "legal.documents".to_owned(),
            purpose: LegalPurchasePurpose::History,
        },
    ]
    .into_iter()
    .collect())
}

/// Nested port: prove the queued actor's assignment is still current.
pub trait LegalDestructionIamPort: Send {
    fn require_current_assignment(
        &mut self,
        c: &mut PgConnection,
        authority: &CurrentLegalQueuedAuthority,
        now: i64,
    ) -> impl Future<Output = Result<(), Error>> + Send;
}

/// Nested port: observe the current scheduled Legal release.
pub trait LegalDestructionReleasePort: Send {
    fn release(
        &mut self,
        c: &mut PgConnection,
        company: &CompanyId,
        now: i64,
    ) -> impl Future<Output = Result<LegalReleaseObservation, Error>> + Send;
}

/// Nested port: inspect current Commercial purchase/history rights.
pub trait LegalDestructionPurchasePort: Send {
    fn purchases(
        &mut self,
        c: &mut PgConnection,
        company: &CompanyId,
        requirements: &[LegalPurchaseRequirement],
        mode: LegalCommercialMode,
        now: i64,
    ) -> impl Future<Output = Result<LegalPurchaseObservation, Error>> + Send;
}

/// Fail-closed IAM port. Composition must replace it with live Identity
/// revalidation; until then every destruction fence refuses.
#[derive(Debug, Default, Clone, Copy)]
pub struct FailClosedDestructionIamPort;

impl LegalDestructionIamPort for FailClosedDestructionIamPort {
    async fn require_current_assignment(
        &mut self,
        _c: &mut PgConnection,
        _authority: &CurrentLegalQueuedAuthority,
        _now: i64,
    ) -> Result<(), Error> {
        Err(iam_unavailable())
    }
}

/// Fail-closed release port. Composition must replace it with the scheduled
/// Legal release reader; until then every fence refuses.
#[derive(Debug, Default, Clone, Copy)]
pub struct FailClosedDestructionReleasePort;

impl LegalDestructionReleasePort for FailClosedDestructionReleasePort {
    async fn release(
        &mut self,
        _c: &mut PgConnection,
        _company: &CompanyId,
        _now: i64,
    ) -> Result<LegalReleaseObservation, Error> {
        Err(release_unavailable())
    }
}

/// Fail-closed purchase port. Composition must replace it with the Commercial
/// purchase reader; until then every fence refuses.
#[derive(Debug, Default, Clone, Copy)]
pub struct FailClosedDestructionPurchasePort;

impl LegalDestructionPurchasePort for FailClosedDestructionPurchasePort {
    async fn purchases(
        &mut self,
        _c: &mut PgConnection,
        _company: &CompanyId,
        _requirements: &[LegalPurchaseRequirement],
        _mode: LegalCommercialMode,
        _now: i64,
    ) -> Result<LegalPurchaseObservation, Error> {
        Err(purchase_unavailable())
    }
}

/// Owner-local destruction fence. Generic only over the three cross-owner
/// ports; every Legal-owned fact is re-read here on the caller's unit.
#[derive(Debug)]
pub struct PgLegalDestructionFence<I, R, P> {
    company_id: CompanyId,
    now: i64,
    mode: LegalCommercialMode,
    iam: I,
    release: R,
    purchases: P,
}

impl<I, R, P> PgLegalDestructionFence<I, R, P> {
    pub fn new(
        company_id: CompanyId,
        now: i64,
        mode: LegalCommercialMode,
        iam: I,
        release: R,
        purchases: P,
    ) -> Self {
        Self {
            company_id,
            now,
            mode,
            iam,
            release,
            purchases,
        }
    }

    fn scope(&self, company: &str) -> Result<(), Error> {
        if company != self.company_id.as_str() {
            return Err(scope_changed());
        }
        Ok(())
    }

    /// Legal-owned item kind read. A missing item fails closed as unavailable,
    /// mirroring the manifest bridge existence gate.
    async fn kind(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        item: &str,
    ) -> Result<String, Error> {
        let kind: Option<String> =
            sqlx::query_scalar("SELECT kind FROM legal_items WHERE id=$1 AND company_id=$2")
                .bind(item)
                .bind(company)
                .fetch_optional(&mut *c)
                .await?;
        kind.ok_or_else(source_unavailable)
    }

    async fn require_release_and_purchases(
        &mut self,
        c: &mut PgConnection,
        kind: &str,
    ) -> Result<(), Error>
    where
        R: LegalDestructionReleasePort,
        P: LegalDestructionPurchasePort,
    {
        if !self
            .release
            .release(c, &self.company_id, self.now)
            .await?
            .allowed
        {
            return Err(release_denied());
        }
        let requirements = destruction_history_requirements(kind)?;
        let observation = self
            .purchases
            .purchases(c, &self.company_id, &requirements, self.mode, self.now)
            .await?;
        if !observation.allowed {
            return Err(package_required());
        }
        Ok(())
    }
}

impl
    PgLegalDestructionFence<
        FailClosedDestructionIamPort,
        FailClosedDestructionReleasePort,
        FailClosedDestructionPurchasePort,
    >
{
    /// Fence with every cross-owner port fail-closed. It runs the Legal-owned
    /// re-reads and then refuses at the first nested port; composition must
    /// use [`PgLegalDestructionFence::new`] with real ports to authorize.
    pub fn fail_closed(company: &str, now: i64, mode: LegalCommercialMode) -> Result<Self, Error> {
        Ok(Self::new(
            CompanyId::new(company)?,
            now,
            mode,
            FailClosedDestructionIamPort,
            FailClosedDestructionReleasePort,
            FailClosedDestructionPurchasePort,
        ))
    }
}

impl<I, R, P> PgLegalDestructionExternalFence for PgLegalDestructionFence<I, R, P>
where
    I: LegalDestructionIamPort,
    R: LegalDestructionReleasePort,
    P: LegalDestructionPurchasePort,
{
    async fn assert_destruction(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        destruction: &str,
    ) -> Result<(), Error> {
        validate_destruction_binds(company, destruction)?;
        self.scope(company)?;
        let authority = read_legal_queued_authority(c, company, destruction).await?;
        require_independent_review(
            &mut PgIndependentReview::new(c),
            authority.actor_id(),
            authority.requested_by(),
            company,
        )
        .await?;
        self.iam
            .require_current_assignment(c, &authority, self.now)
            .await?;
        let kind = self.kind(c, company, authority.item_id()).await?;
        self.require_release_and_purchases(c, &kind).await
    }

    async fn assert_manifest(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        item: &str,
    ) -> Result<(), Error> {
        validate_manifest_binds(company, item)?;
        self.scope(company)?;
        let kind = self.kind(c, company, item).await?;
        self.require_release_and_purchases(c, &kind).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn business_code(error: &Error) -> (&str, FailureKind) {
        match error {
            Error::Business(business) => (business.code, business.kind),
            Error::Persistence(_) => panic!("expected a business error"),
        }
    }

    #[test]
    fn empty_binds_fail_closed_before_any_sql() {
        for (company, destruction) in [("", "d1"), ("co1", ""), ("", "")] {
            assert_eq!(
                business_code(&validate_destruction_binds(company, destruction).unwrap_err()),
                ("LEGAL_DESTRUCTION_FENCE_INVALID", FailureKind::InvalidInput),
                "{company}/{destruction}"
            );
        }
        for (company, item) in [("", "i1"), ("co1", ""), ("", "")] {
            assert_eq!(
                business_code(&validate_manifest_binds(company, item).unwrap_err()),
                ("LEGAL_DESTRUCTION_FENCE_INVALID", FailureKind::InvalidInput),
                "{company}/{item}"
            );
        }
        assert!(validate_destruction_binds("co1", "d1").is_ok());
        assert!(validate_manifest_binds("co1", "i1").is_ok());
    }

    #[test]
    fn history_requirements_derive_kind_capability_plus_documents() {
        let cases = [
            ("contract", "legal.contracts"),
            ("template", "legal.contracts"),
            ("request", "legal.matters"),
            ("matter", "legal.matters"),
            ("counsel", "legal.matters"),
            ("ip", "legal.matters"),
            ("obligation", "legal.obligations"),
            ("compliance", "legal.obligations"),
            ("license", "legal.obligations"),
            ("corporate", "legal.obligations"),
            ("privacy", "legal.obligations"),
            ("rule", "legal.obligations"),
        ];
        for (kind, capability) in cases {
            let requirements = destruction_history_requirements(kind).unwrap();
            assert_eq!(requirements.len(), 2, "{kind}");
            assert_eq!(requirements[0].capability, capability, "{kind}");
            assert_eq!(
                requirements[0].purpose,
                LegalPurchasePurpose::History,
                "{kind}"
            );
            assert_eq!(requirements[1].capability, "legal.documents", "{kind}");
            assert_eq!(
                requirements[1].purpose,
                LegalPurchasePurpose::History,
                "{kind}"
            );
        }
    }

    #[test]
    fn unknown_kind_fails_closed_with_source_invalid() {
        assert_eq!(
            business_code(&destruction_history_requirements("user-selected-unknown").unwrap_err()),
            ("LEGAL_SOURCE_INVALID", FailureKind::Unavailable)
        );
    }

    #[test]
    fn fail_closed_ports_refuse_with_distinct_unavailable_codes() {
        assert_eq!(
            business_code(&iam_unavailable()),
            (
                "LEGAL_DESTRUCTION_IAM_UNAVAILABLE",
                FailureKind::Unavailable
            )
        );
        assert_eq!(
            business_code(&release_unavailable()),
            (
                "LEGAL_DESTRUCTION_RELEASE_UNAVAILABLE",
                FailureKind::Unavailable
            )
        );
        assert_eq!(
            business_code(&purchase_unavailable()),
            (
                "LEGAL_DESTRUCTION_PURCHASE_UNAVAILABLE",
                FailureKind::Unavailable
            )
        );
        let fence = PgLegalDestructionFence::fail_closed("co1", 1, LegalCommercialMode::Enforced);
        assert!(fence.is_ok());
        assert!(
            PgLegalDestructionFence::fail_closed("", 1, LegalCommercialMode::Enforced).is_err()
        );
    }

    #[test]
    fn denial_codes_match_record_policy_conventions() {
        assert_eq!(
            business_code(&package_required()),
            ("PACKAGE_REQUIRED", FailureKind::Forbidden)
        );
        assert_eq!(
            business_code(&release_denied()),
            ("LEGAL_DESTRUCTION_RELEASE_DENIED", FailureKind::Forbidden)
        );
        assert_eq!(
            business_code(&scope_changed()),
            ("LEGAL_OWNER_SCOPE_CHANGED", FailureKind::InvalidInput)
        );
        assert_eq!(
            business_code(&source_unavailable()),
            ("LEGAL_SOURCE_UNAVAILABLE", FailureKind::NotFound)
        );
    }

    #[test]
    fn blocker_list_names_each_cross_owner_port_exactly() {
        assert_eq!(LEGAL_DESTRUCTION_FENCE_BLOCKERS.len(), 4);
        let joined = LEGAL_DESTRUCTION_FENCE_BLOCKERS.join("\n");
        for needle in [
            "iam_assignment_current",
            "LegalDestructionIamPort",
            "scheduled_legal_release",
            "LegalDestructionReleasePort",
            "commercial_purchase_history",
            "LegalDestructionPurchasePort",
            "manifest_actor_iam",
        ] {
            assert!(joined.contains(needle), "missing {needle}");
        }
    }
}
