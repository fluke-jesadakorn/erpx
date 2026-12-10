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

/// Pure `requirePurchase(capability)` history-purpose decision
/// over already-mode-applied facts: `disabled`/`shadow` grant,
/// `enforced` denies with the history decision's closed code and
/// the retained message.
pub fn support_ticket_purchase_decision(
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
}
