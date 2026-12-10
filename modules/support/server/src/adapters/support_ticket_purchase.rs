//! Owner-local `support.tickets` purchase gate for the Support
//! ticket read path (TS `requirePurchase("support.tickets")` in
//! `getSupportTicket`, `adapters/support-ticket-read.ts` +
//! `adapters/read-runtime.ts`).
//!
//! Retained order mirrored exactly: the gate runs **before** the
//! ticket read (and before the read's authorize/visibility
//! collapse in the Files decision layer), with purpose `history`
//! by default. Mode resolution mirrors
//! `supportPackageEnforcementMode`: `ERPX_SUPPORT_PACKAGE_ENFORCEMENT`
//! unset/invalid handling, `ERPX_ENVIRONMENT` must be `local` for
//! any non-disabled mode. `readPurchasedAccesses` semantics are
//! mirrored: `disabled` grants everything without consulting the
//! port, `shadow` grants everything (decisions still computed by
//! the port for telemetry-shaped facts), `enforced` denies on the
//! purpose axis with the decision's closed code.
//!
//! This crate has no Commercial dependency: purchased facts come
//! through [`SupportTicketPurchasePort`], which composition binds
//! to the Commercial purchase reader (`readPurchasedAccesses`
//! equivalent: raw per-purpose decisions + revision). The
//! fail-loud default refuses shadow/enforced reads when unbound;
//! `disabled` never consults the port, exactly as retained.
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use sqlx::PgConnection;

type Error = PgTransactionError<BusinessError>;

/// `PackageEnforcementMode` mirror (TS development-package-enforcement).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupportPackageEnforcementMode {
    Disabled,
    Shadow,
    Enforced,
}

/// Closed purchase-decision codes (TS `PackageDecision["code"]`),
/// mapped 1:1 by composition from the Commercial decision enum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupportTicketPurchaseCode {
    Granted,
    PackageRequired,
    PackageDraining,
    PackageInactive,
    DependencyRequired,
}

impl SupportTicketPurchaseCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Granted => "GRANTED",
            Self::PackageRequired => "PACKAGE_REQUIRED",
            Self::PackageDraining => "PACKAGE_DRAINING",
            Self::PackageInactive => "PACKAGE_INACTIVE",
            Self::DependencyRequired => "DEPENDENCY_REQUIRED",
        }
    }
}

/// One raw per-purpose purchase decision (TS `purchasedCapability`
/// result): allowance plus its closed code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SupportTicketPurchaseDecision {
    pub allowed: bool,
    pub code: SupportTicketPurchaseCode,
}

/// Raw purchased-access facts for one capability (TS
/// `PurchasedAccess` pre-mode shape): per-purpose decisions plus
/// the snapshot revision. Mode forcing (disabled/shadow) is
/// applied by this module's gate, as `readPurchasedAccesses` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportTicketPurchaseFacts {
    pub new_work: SupportTicketPurchaseDecision,
    pub settle_existing: SupportTicketPurchaseDecision,
    pub history: SupportTicketPurchaseDecision,
    pub revision: String,
}

/// Purchased-access port. Composition binds the Commercial reader
/// on the caller's connection; the returned facts are raw
/// per-purpose decisions (mode forcing happens in the gate).
pub trait SupportTicketPurchasePort: Sync {
    fn purchased_access<'a>(
        &'a self,
        c: &'a mut PgConnection,
        company_id: &'a str,
    ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError>;
}

impl<V: SupportTicketPurchasePort + ?Sized> SupportTicketPurchasePort for &V {
    fn purchased_access<'a>(
        &'a self,
        c: &'a mut PgConnection,
        company_id: &'a str,
    ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError> {
        (**self).purchased_access(c, company_id)
    }
}

fn port_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "SUPPORT_TICKET_PURCHASE_PORT_UNAVAILABLE",
        "The Support ticket purchase access is unavailable.",
    )
}

/// Fail-loud default port for unbound compositions. `disabled`
/// mode never consults it (the gate short-circuits first).
pub struct NoSupportTicketPurchasePort;

impl SupportTicketPurchasePort for NoSupportTicketPurchasePort {
    fn purchased_access<'a>(
        &'a self,
        _c: &'a mut PgConnection,
        _company_id: &'a str,
    ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError> {
        Box::pin(async move { Err(Error::from(port_unavailable())) })
    }
}

/// Pure `supportPackageEnforcementMode` mirror over injected env
/// values: unset enforcement is `disabled`; an unknown value is
/// the retained 503 configuration refusal; any non-disabled mode
/// outside `local` is the retained 503 environment refusal.
pub fn support_package_enforcement_mode_with(
    enforcement: Option<&str>,
    environment: Option<&str>,
) -> Result<SupportPackageEnforcementMode, BusinessError> {
    let mode = match enforcement {
        None | Some("disabled") => SupportPackageEnforcementMode::Disabled,
        Some("shadow") => SupportPackageEnforcementMode::Shadow,
        Some("enforced") => SupportPackageEnforcementMode::Enforced,
        Some(_) => {
            return Err(BusinessError::new(
                FailureKind::Unavailable,
                "PACKAGE_ENFORCEMENT_CONFIGURATION",
                "Package enforcement is unavailable.",
            ));
        }
    };
    if mode != SupportPackageEnforcementMode::Disabled && environment != Some("local") {
        return Err(BusinessError::new(
            FailureKind::Unavailable,
            "PACKAGE_ENFORCEMENT_ENVIRONMENT",
            "Package enforcement is unavailable.",
        ));
    }
    Ok(mode)
}

/// `supportPackageEnforcementMode()` with the process environment
/// read at call time, as retained.
pub fn support_package_enforcement_mode() -> Result<SupportPackageEnforcementMode, BusinessError> {
    support_package_enforcement_mode_with(
        std::env::var("ERPX_SUPPORT_PACKAGE_ENFORCEMENT")
            .ok()
            .as_deref(),
        std::env::var("ERPX_ENVIRONMENT").ok().as_deref(),
    )
}

fn purchase_history_decision(
    mode: SupportPackageEnforcementMode,
    facts: &SupportTicketPurchaseFacts,
) -> Result<(), BusinessError> {
    if mode != SupportPackageEnforcementMode::Enforced {
        return Ok(());
    }
    if facts.history.allowed {
        return Ok(());
    }
    Err(BusinessError::new(
        FailureKind::Forbidden,
        facts.history.code.as_str(),
        "This package does not permit the requested work.",
    ))
}

/// Pure `requirePurchase("support.tickets")` history-purpose
/// decision over already-mode-applied facts: `disabled`/`shadow`
/// grant, `enforced` denies with the history decision's closed
/// code and the retained message.
pub fn support_ticket_purchase_decision(
    mode: SupportPackageEnforcementMode,
    facts: &SupportTicketPurchaseFacts,
) -> Result<(), BusinessError> {
    purchase_history_decision(mode, facts)
}

/// Pure `requirePurchase("support.evidence")` history-purpose
/// decision (TS `supportEvidence` adapter gate before the
/// evidence read): identical axis/code/message semantics to the
/// ticket gate, capability `support.evidence`.
pub fn support_evidence_purchase_decision(
    mode: SupportPackageEnforcementMode,
    facts: &SupportTicketPurchaseFacts,
) -> Result<(), BusinessError> {
    purchase_history_decision(mode, facts)
}

/// Pure settle-existing post-map axis (`access.settleExisting`
/// after mode forcing): `disabled`/`shadow` grant, `enforced`
/// reads the raw settle decision. The evidence adapter ANDs
/// this into `canChange`/`canShare` exactly as retained.
pub fn support_evidence_settle_existing(
    mode: SupportPackageEnforcementMode,
    facts: &SupportTicketPurchaseFacts,
) -> bool {
    mode != SupportPackageEnforcementMode::Enforced || facts.settle_existing.allowed
}

/// Require the `support.tickets` history purchase under an
/// explicitly resolved mode: `disabled` passes without consulting
/// the port (retained `readPurchasedAccesses` shortcut), otherwise
/// the port's raw facts decide through
/// [`support_ticket_purchase_decision`].
pub async fn require_support_ticket_purchase_with_mode<P: SupportTicketPurchasePort>(
    c: &mut PgConnection,
    purchases: &P,
    company_id: &str,
    mode: SupportPackageEnforcementMode,
) -> Result<(), Error> {
    if mode == SupportPackageEnforcementMode::Disabled {
        return Ok(());
    }
    let facts = purchases
        .purchased_access(c, company_id)
        .await
        .map_err(Error::from)?;
    support_ticket_purchase_decision(mode, &facts).map_err(Error::from)
}

/// `requirePurchase("support.tickets")` with the process-env mode
/// resolved at call time, exactly as the TS read runtime does.
pub async fn require_support_ticket_purchase<P: SupportTicketPurchasePort>(
    c: &mut PgConnection,
    purchases: &P,
    company_id: &str,
) -> Result<(), Error> {
    let mode = support_package_enforcement_mode().map_err(Error::from)?;
    require_support_ticket_purchase_with_mode(c, purchases, company_id, mode).await
}

/// Gate-then-read composition mirroring TS `getSupportTicket`
/// order (purchase gate first, then the landed ticket read):
/// a denial refuses before any ticket SQL runs; a grant returns
/// the read's facts unchanged. The Files decision layer's
/// authorize/missing/source collapse runs after this read in
/// composition, exactly as retained.
pub async fn read_support_ticket_after_purchase_gate<P, V>(
    c: &mut PgConnection,
    purchases: &P,
    facts: &crate::adapters::support_ticket_files_facts::PgSupportTicketFilesFacts<V>,
    actor: &crate::adapters::support_ticket_files_facts::SupportTicketFilesActor,
    target_id: &str,
    mode: SupportPackageEnforcementMode,
) -> Result<Option<crate::adapters::support_ticket_files_facts::SupportTicketFilesFacts>, Error>
where
    P: SupportTicketPurchasePort,
    V: crate::adapters::support_ticket_files_facts::SupportTicketSourceVisibilityPort,
{
    require_support_ticket_purchase_with_mode(c, purchases, &actor.company_id, mode).await?;
    facts.read_ticket(c, actor, target_id).await
}

/// Purchased-access port for capability `support.evidence`
/// (same raw-facts shape as the ticket port; composition binds
/// the Commercial reader for this capability).
pub trait SupportEvidencePurchasePort: Sync {
    fn purchased_access<'a>(
        &'a self,
        c: &'a mut PgConnection,
        company_id: &'a str,
    ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError>;
}

impl<V: SupportEvidencePurchasePort + ?Sized> SupportEvidencePurchasePort for &V {
    fn purchased_access<'a>(
        &'a self,
        c: &'a mut PgConnection,
        company_id: &'a str,
    ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError> {
        (**self).purchased_access(c, company_id)
    }
}

fn evidence_port_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "SUPPORT_EVIDENCE_PURCHASE_PORT_UNAVAILABLE",
        "The Support evidence purchase access is unavailable.",
    )
}

/// Fail-loud default evidence purchase port for unbound
/// compositions. `disabled` mode never consults it.
pub struct NoSupportEvidencePurchasePort;

impl SupportEvidencePurchasePort for NoSupportEvidencePurchasePort {
    fn purchased_access<'a>(
        &'a self,
        _c: &'a mut PgConnection,
        _company_id: &'a str,
    ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError> {
        Box::pin(async move { Err(Error::from(evidence_port_unavailable())) })
    }
}

/// Require the `support.evidence` history purchase under an
/// explicitly resolved mode (TS `requirePurchase("support.evidence")`
/// in the evidence adapter, before the ticket read).
pub async fn require_support_evidence_purchase_with_mode<P: SupportEvidencePurchasePort>(
    c: &mut PgConnection,
    purchases: &P,
    company_id: &str,
    mode: SupportPackageEnforcementMode,
) -> Result<(), Error> {
    if mode == SupportPackageEnforcementMode::Disabled {
        return Ok(());
    }
    let facts = purchases
        .purchased_access(c, company_id)
        .await
        .map_err(Error::from)?;
    support_evidence_purchase_decision(mode, &facts).map_err(Error::from)
}

/// `requirePurchase("support.evidence")` with the process-env
/// mode resolved at call time.
pub async fn require_support_evidence_purchase<P: SupportEvidencePurchasePort>(
    c: &mut PgConnection,
    purchases: &P,
    company_id: &str,
) -> Result<(), Error> {
    let mode = support_package_enforcement_mode().map_err(Error::from)?;
    require_support_evidence_purchase_with_mode(c, purchases, company_id, mode).await
}

/// Mode-applied settle-existing fact for the evidence post-map:
/// `disabled` grants without consulting the port, otherwise the
/// port's raw facts decide through
/// [`support_evidence_settle_existing`].
pub async fn support_evidence_settle_allowed_with_mode<P: SupportEvidencePurchasePort>(
    c: &mut PgConnection,
    purchases: &P,
    company_id: &str,
    mode: SupportPackageEnforcementMode,
) -> Result<bool, Error> {
    if mode == SupportPackageEnforcementMode::Disabled {
        return Ok(true);
    }
    let facts = purchases
        .purchased_access(c, company_id)
        .await
        .map_err(Error::from)?;
    Ok(support_evidence_settle_existing(mode, &facts))
}

/// Evidence gate-then-read composition mirroring the retained
/// `supportEvidence` adapter order: `support.evidence` history
/// gate → `support.tickets` history gate → landed
/// `read_evidence_ticket`. Either denial refuses before the
/// ticket SQL runs; a grant returns the read unchanged (`None`
/// when the ticket is absent in scope). The settle-existing
/// post-map stays the caller's (`support_evidence_settle_allowed_with_mode`).
pub async fn read_support_evidence_ticket_after_gates<E, T>(
    c: &mut PgConnection,
    evidence_purchases: &E,
    ticket_purchases: &T,
    scope: &crate::adapters::support_ticket_read::SupportReadScope,
    target_id: &str,
    mode: SupportPackageEnforcementMode,
) -> Result<Option<serde_json::Value>, Error>
where
    E: SupportEvidencePurchasePort,
    T: SupportTicketPurchasePort,
{
    require_support_evidence_purchase_with_mode(
        c,
        evidence_purchases,
        scope.company_id.as_str(),
        mode,
    )
    .await?;
    require_support_ticket_purchase_with_mode(
        c,
        ticket_purchases,
        scope.company_id.as_str(),
        mode,
    )
    .await?;
    crate::adapters::support_ticket_read::read_evidence_ticket(c, scope, target_id).await
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture;
    use super::*;
    use crate::adapters::support_ticket_files_facts::{
        PgSupportTicketFilesFacts, SupportTicketFilesActor, SupportTicketSourceVisibilityPort,
    };
    use erpx_platform_runtime_server::public::postgres::{
        DatabasePool, MigrationTrack, load_migrations, migrate_database,
    };
    use sqlx::Connection;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn granted() -> SupportTicketPurchaseFacts {
        let decision = SupportTicketPurchaseDecision {
            allowed: true,
            code: SupportTicketPurchaseCode::Granted,
        };
        SupportTicketPurchaseFacts {
            new_work: decision,
            settle_existing: decision,
            history: decision,
            revision: "rev-1".into(),
        }
    }

    fn denied_history(code: SupportTicketPurchaseCode) -> SupportTicketPurchaseFacts {
        let mut facts = granted();
        facts.history = SupportTicketPurchaseDecision {
            allowed: false,
            code,
        };
        facts
    }

    struct StubPurchases {
        facts: SupportTicketPurchaseFacts,
        calls: AtomicUsize,
    }

    impl SupportTicketPurchasePort for StubPurchases {
        fn purchased_access<'a>(
            &'a self,
            _c: &'a mut PgConnection,
            _company_id: &'a str,
        ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError> {
            Box::pin(async move {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok(self.facts.clone())
            })
        }
    }

    struct StubVisibility {
        calls: AtomicUsize,
    }

    impl SupportTicketSourceVisibilityPort for StubVisibility {
        fn source_visible<'a>(
            &'a self,
            _c: &'a mut PgConnection,
            _actor: &'a SupportTicketFilesActor,
            _source: &'a crate::adapters::support_ticket_read::SupportSourceReference,
        ) -> PgWorkFuture<'a, bool, BusinessError> {
            Box::pin(async move {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok(true)
            })
        }
    }

    #[test]
    fn mode_resolution_matches_retained_env_rules() {
        use SupportPackageEnforcementMode::*;
        assert_eq!(support_package_enforcement_mode_with(None, None), Ok(Disabled));
        assert_eq!(
            support_package_enforcement_mode_with(Some("disabled"), Some("production")),
            Ok(Disabled)
        );
        assert_eq!(
            support_package_enforcement_mode_with(Some("shadow"), Some("local")),
            Ok(Shadow)
        );
        assert_eq!(
            support_package_enforcement_mode_with(Some("enforced"), Some("local")),
            Ok(Enforced)
        );
        let invalid = support_package_enforcement_mode_with(Some("loud"), Some("local"))
            .unwrap_err();
        assert_eq!(invalid.code, "PACKAGE_ENFORCEMENT_CONFIGURATION");
        assert_eq!(invalid.kind, FailureKind::Unavailable);
        for mode_value in ["shadow", "enforced"] {
            let refused = support_package_enforcement_mode_with(Some(mode_value), Some("production"))
                .unwrap_err();
            assert_eq!(refused.code, "PACKAGE_ENFORCEMENT_ENVIRONMENT", "{mode_value}");
            assert_eq!(refused.kind, FailureKind::Unavailable);
        }
    }

    #[test]
    fn purchase_decision_matrix_matches_require_purchase() {
        use SupportPackageEnforcementMode::*;
        for code in [
            SupportTicketPurchaseCode::PackageRequired,
            SupportTicketPurchaseCode::PackageDraining,
            SupportTicketPurchaseCode::PackageInactive,
            SupportTicketPurchaseCode::DependencyRequired,
        ] {
            let facts = denied_history(code);
            // Disabled/shadow grant regardless of raw decisions.
            assert!(support_ticket_purchase_decision(Disabled, &facts).is_ok(), "{code:?}");
            assert!(support_ticket_purchase_decision(Shadow, &facts).is_ok(), "{code:?}");
            let error = support_ticket_purchase_decision(Enforced, &facts).unwrap_err();
            assert_eq!(error.kind, FailureKind::Forbidden, "{code:?}");
            assert_eq!(error.code, code.as_str(), "{code:?}");
            assert_eq!(error.message, "This package does not permit the requested work.");
        }
        assert!(support_ticket_purchase_decision(Enforced, &granted()).is_ok());
    }

    fn actor() -> SupportTicketFilesActor {
        SupportTicketFilesActor {
            user_id: "owner-user".into(),
            company_id: "company".into(),
            branch_id: Some("branch-1".into()),
            department_id: Some("dept-1".into()),
            assignment_id: "a-owner".into(),
            role: "support_agent".into(),
        }
    }

    async fn setup(pool: &DatabasePool) {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
        let files = load_migrations(root, MigrationTrack::HoldingWrite)
            .await
            .unwrap();
        migrate_database(pool, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,status,version,created_by,created_at,updated_at) VALUES \
             ('person-owner','owner-user','company','Owner','TH','active',1,'fixture',0,0);\
             INSERT INTO hr_engagements(id,person_id,company_id,worker_type,employment_type,status,start_date,end_date,job_title,currency,version,created_by,created_at,updated_at) VALUES \
             ('eng-owner','person-owner','company','employee','salaried','active','2020-01-01',NULL,'Support','THB',1,'fixture',0,0);\
             INSERT INTO iam_members(company_id,user_id,principal_id,person_id,status,login_policy,version) VALUES \
             ('company','owner-user','local:owner-user','person-owner','active','local',1);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,valid_from,valid_until,version,scope_kind,scope_node_id) VALUES \
             ('a-owner','owner-user','support_agent','[\"support\"]','company',0,9007199254740991,1,'holding',NULL);\
             INSERT INTO support_tickets(id,company_id,branch_id,department_id,title,issue,owner_id,due_date,status,version,created_by,created_at,updated_at,source_kind,source_record_json) VALUES \
             ('ticket-general','company','branch-1','dept-1','General','Issue','owner-user','2999-01-01','open',3,'owner-user',1,1,'general',NULL)",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn gate_denies_before_read_and_grants_through_over_postgres() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let visibility = StubVisibility {
                calls: AtomicUsize::new(0),
            };
            let facts = PgSupportTicketFilesFacts::new(&visibility);
            let actor = actor();

            // Enforced denial: gate refuses before any read SQL
            // (visibility stub untouched), with the closed code.
            let denied = StubPurchases {
                facts: denied_history(SupportTicketPurchaseCode::PackageDraining),
                calls: AtomicUsize::new(0),
            };
            let error = read_support_ticket_after_purchase_gate(
                &mut transaction,
                &denied,
                &facts,
                &actor,
                "ticket-general",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap_err();
            match error {
                Error::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Forbidden);
                    assert_eq!(error.code, "PACKAGE_DRAINING");
                    assert_eq!(error.message, "This package does not permit the requested work.");
                }
                other => panic!("expected business refusal, got {other:?}"),
            }
            assert_eq!(denied.calls.load(Ordering::SeqCst), 1);
            assert_eq!(visibility.calls.load(Ordering::SeqCst), 0);

            // Disabled: gate passes without consulting the port
            // (fail-loud default stays silent), read unchanged.
            let read = read_support_ticket_after_purchase_gate(
                &mut transaction,
                &NoSupportTicketPurchasePort,
                &facts,
                &actor,
                "ticket-general",
                SupportPackageEnforcementMode::Disabled,
            )
            .await
            .unwrap()
            .expect("disabled gate admits the landed read");
            assert_eq!(read.version, 3);
            assert!(read.source_visible);

            // Enforced grant: port consulted once, read unchanged.
            let granted_port = StubPurchases {
                facts: granted(),
                calls: AtomicUsize::new(0),
            };
            let read = read_support_ticket_after_purchase_gate(
                &mut transaction,
                &granted_port,
                &facts,
                &actor,
                "ticket-general",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap()
            .expect("granted gate admits the landed read");
            assert_eq!(read.owner_id.as_deref(), Some("owner-user"));
            assert_eq!(granted_port.calls.load(Ordering::SeqCst), 1);

            // Shadow: raw denial still grants (mode forcing).
            let shadow_port = StubPurchases {
                facts: denied_history(SupportTicketPurchaseCode::PackageRequired),
                calls: AtomicUsize::new(0),
            };
            let read = read_support_ticket_after_purchase_gate(
                &mut transaction,
                &shadow_port,
                &facts,
                &actor,
                "ticket-general",
                SupportPackageEnforcementMode::Shadow,
            )
            .await
            .unwrap()
            .expect("shadow mode grants at the gate");
            assert_eq!(read.status, "open");
            assert_eq!(shadow_port.calls.load(Ordering::SeqCst), 1);

            // Fail-loud default under enforced: unavailable, and
            // still no read happened.
            let error = require_support_ticket_purchase_with_mode(
                &mut transaction,
                &NoSupportTicketPurchasePort,
                "company",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap_err();
            match error {
                Error::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Unavailable);
                    assert_eq!(error.code, "SUPPORT_TICKET_PURCHASE_PORT_UNAVAILABLE");
                }
                other => panic!("expected business unavailable, got {other:?}"),
            }
            transaction.rollback().await.unwrap();
        })
        .await;
    }
    impl SupportEvidencePurchasePort for StubPurchases {
        fn purchased_access<'a>(
            &'a self,
            _c: &'a mut PgConnection,
            _company_id: &'a str,
        ) -> PgWorkFuture<'a, SupportTicketPurchaseFacts, BusinessError> {
            Box::pin(async move {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok(self.facts.clone())
            })
        }
    }

    #[test]
    fn evidence_settle_existing_matrix_matches_mode_forcing() {
        use SupportPackageEnforcementMode::*;
        let mut denied_settle = granted();
        denied_settle.settle_existing = SupportTicketPurchaseDecision {
            allowed: false,
            code: SupportTicketPurchaseCode::PackageRequired,
        };
        // Disabled/shadow grant the settle axis regardless.
        assert!(support_evidence_settle_existing(Disabled, &denied_settle));
        assert!(support_evidence_settle_existing(Shadow, &denied_settle));
        assert!(!support_evidence_settle_existing(Enforced, &denied_settle));
        assert!(support_evidence_settle_existing(Enforced, &granted()));
        // History decision is axis-identical to the ticket gate.
        assert!(support_evidence_purchase_decision(Shadow, &denied_history(
            SupportTicketPurchaseCode::PackageInactive
        ))
        .is_ok());
        let error = support_evidence_purchase_decision(
            Enforced,
            &denied_history(SupportTicketPurchaseCode::PackageInactive),
        )
        .unwrap_err();
        assert_eq!(error.code, "PACKAGE_INACTIVE");
        assert_eq!(error.kind, FailureKind::Forbidden);
    }

    #[tokio::test]
    async fn evidence_gates_deny_in_order_before_read_over_postgres() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let scope = crate::adapters::support_ticket_read::SupportReadScope {
                company_id: erpx_platform_shared_server::public::CompanyId::new("company")
                    .unwrap(),
                branch_id: Some("branch-1".into()),
                department_id: Some("dept-1".into()),
                user_id: "owner-user".into(),
                assignment_id: "a-owner".into(),
                role: "support_agent".into(),
                support_read: true,
                records_read: true,
                support_create: false,
                support_work: true,
                support_manage: false,
                commerce_read: false,
            };

            // Evidence-history denial fires first: ticket port and
            // read never run despite the ticket existing.
            let evidence_denied = StubPurchases {
                facts: denied_history(SupportTicketPurchaseCode::PackageRequired),
                calls: AtomicUsize::new(0),
            };
            let ticket_port = StubPurchases {
                facts: granted(),
                calls: AtomicUsize::new(0),
            };
            let error = read_support_evidence_ticket_after_gates(
                &mut transaction,
                &evidence_denied,
                &ticket_port,
                &scope,
                "ticket-general",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap_err();
            match error {
                Error::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Forbidden);
                    assert_eq!(error.code, "PACKAGE_REQUIRED");
                }
                other => panic!("expected business refusal, got {other:?}"),
            }
            assert_eq!(evidence_denied.calls.load(Ordering::SeqCst), 1);
            assert_eq!(ticket_port.calls.load(Ordering::SeqCst), 0);

            // Tickets-history denial fires second, still pre-read.
            let evidence_granted = StubPurchases {
                facts: granted(),
                calls: AtomicUsize::new(0),
            };
            let ticket_denied = StubPurchases {
                facts: denied_history(SupportTicketPurchaseCode::DependencyRequired),
                calls: AtomicUsize::new(0),
            };
            let error = read_support_evidence_ticket_after_gates(
                &mut transaction,
                &evidence_granted,
                &ticket_denied,
                &scope,
                "ticket-general",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap_err();
            match error {
                Error::Business(error) => assert_eq!(error.code, "DEPENDENCY_REQUIRED"),
                other => panic!("expected business refusal, got {other:?}"),
            }
            assert_eq!(evidence_granted.calls.load(Ordering::SeqCst), 1);
            assert_eq!(ticket_denied.calls.load(Ordering::SeqCst), 1);

            // Both granted: landed evidence read unchanged.
            let row = read_support_evidence_ticket_after_gates(
                &mut transaction,
                &evidence_granted,
                &ticket_port,
                &scope,
                "ticket-general",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap()
            .expect("granted gates admit the landed read");
            assert_eq!(row["id"], "ticket-general");
            assert_eq!(row["owner_id"], "owner-user");

            // Disabled: fail-loud defaults stay silent, read runs.
            let row = read_support_evidence_ticket_after_gates(
                &mut transaction,
                &NoSupportEvidencePurchasePort,
                &NoSupportTicketPurchasePort,
                &scope,
                "ticket-general",
                SupportPackageEnforcementMode::Disabled,
            )
            .await
            .unwrap()
            .expect("disabled gates admit without ports");
            assert_eq!(row["id"], "ticket-general");

            // Settle-existing facts: enforced reads the raw axis,
            // shadow forces grant, disabled skips the port.
            let mut settle_denied = granted();
            settle_denied.settle_existing = SupportTicketPurchaseDecision {
                allowed: false,
                code: SupportTicketPurchaseCode::PackageRequired,
            };
            let settle_port = StubPurchases {
                facts: settle_denied,
                calls: AtomicUsize::new(0),
            };
            assert!(!support_evidence_settle_allowed_with_mode(
                &mut transaction,
                &settle_port,
                "company",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap());
            assert!(support_evidence_settle_allowed_with_mode(
                &mut transaction,
                &settle_port,
                "company",
                SupportPackageEnforcementMode::Shadow,
            )
            .await
            .unwrap());
            assert!(support_evidence_settle_allowed_with_mode(
                &mut transaction,
                &NoSupportEvidencePurchasePort,
                "company",
                SupportPackageEnforcementMode::Disabled,
            )
            .await
            .unwrap());
            assert_eq!(settle_port.calls.load(Ordering::SeqCst), 2);

            // Fail-loud evidence default under enforced.
            let error = require_support_evidence_purchase_with_mode(
                &mut transaction,
                &NoSupportEvidencePurchasePort,
                "company",
                SupportPackageEnforcementMode::Enforced,
            )
            .await
            .unwrap_err();
            match error {
                Error::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Unavailable);
                    assert_eq!(error.code, "SUPPORT_EVIDENCE_PURCHASE_PORT_UNAVAILABLE");
                }
                other => panic!("expected business unavailable, got {other:?}"),
            }
            transaction.rollback().await.unwrap();
        })
        .await;
    }
}
