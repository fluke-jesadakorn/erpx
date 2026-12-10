//! PostgreSQL Work Projection capability probes.
//!
//! These are the owner reads behind `getWorkCapabilities`: active staff
//! roster membership, service-team coverage, inventory preparation and the
//! declared Expense purchase gate. The caller supplies the already-authorized
//! scope and inventory booleans; this module performs no HTTP or session work.
use crate::domain::guided_intake_ports::GuidedIntakeCapabilities;
use crate::domain::work_capabilities::{CapabilityProbe, WorkCapabilityFacts, work_capabilities};
use crate::domain::work_card_availability::WorkCapabilitiesFact;
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{BusinessError, FailureKind, TimestampMillis};
use sqlx::{PgConnection, Row};

/// The Commercial capability the Expense creation gate intersects, exactly
/// as named by the retained TypeScript `expenseWorkCreationAvailable`.
pub const EXPENSE_CREATION_CAPABILITY: &str = "people.expenses";

/// Retained `peoplePackageEnforcementMode` mirror (Commercial
/// `development-package-enforcement.ts`, local var
/// `ERPX_PEOPLE_PACKAGE_ENFORCEMENT`): disabled opens the read without any
/// purchase fact, any other mode in a non-local environment fails with the
/// environment code, and an unknown value fails closed with the
/// configuration code — the same shape as the canonical Rust resolvers
/// (e.g. Commercial `resolve_assets_package_mode`). The Commercial
/// catalogue decision itself stays behind [`ExpenseCreationProbe`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PeopleEnforcementMode {
    Disabled,
    Shadow,
    Enforced,
}

pub fn people_enforcement_mode_from(
    raw: Option<&str>,
    environment: Option<&str>,
) -> Result<PeopleEnforcementMode, BusinessError> {
    let mode = match raw.unwrap_or("disabled") {
        "disabled" => PeopleEnforcementMode::Disabled,
        "shadow" => PeopleEnforcementMode::Shadow,
        "enforced" => PeopleEnforcementMode::Enforced,
        _ => {
            return Err(BusinessError::new(
                FailureKind::Unavailable,
                "PACKAGE_ENFORCEMENT_CONFIGURATION",
                "Package enforcement is unavailable.",
            ));
        }
    };
    if mode != PeopleEnforcementMode::Disabled && environment != Some("local") {
        return Err(BusinessError::new(
            FailureKind::Unavailable,
            "PACKAGE_ENFORCEMENT_ENVIRONMENT",
            "Package enforcement is unavailable in this environment.",
        ));
    }
    Ok(mode)
}

pub fn people_package_enforcement_mode() -> Result<PeopleEnforcementMode, BusinessError> {
    people_enforcement_mode_from(
        std::env::var("ERPX_PEOPLE_PACKAGE_ENFORCEMENT")
            .ok()
            .as_deref(),
        std::env::var("ERPX_ENVIRONMENT").ok().as_deref(),
    )
}

/// The Commercial purchase observation bound by composition on the caller's
/// own Holding connection: `purchased_access("people.expenses", mode, now)
/// .new_work` from the Commercial `PgCapabilityDecisionReader`. It must
/// never open a transaction, mint authority or read any other capability.
/// Disabled mode is never delegated: the retained oracle returns `true`
/// before reading purchase facts (see [`resolve_expense_creation`]).
pub trait ExpenseCreationProbe: Send + Sync {
    fn expense_new_work_allowed<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        company_id: &'a str,
        mode: PeopleEnforcementMode,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, bool, BusinessError>;
}

/// Exact retained rule shared by the probe wrapper and its unit tests:
/// disabled mode admits without consulting the probe; shadow/enforced
/// delegate to the purchased-access observation (shadow admits there,
/// enforced admits only on a granted new-work decision); a probe error
/// propagates unchanged and is never converted into an admission.
pub async fn resolve_expense_creation<Fut>(
    mode: PeopleEnforcementMode,
    probe_call: Fut,
) -> Result<bool, PgTransactionError<BusinessError>>
where
    Fut: std::future::Future<Output = Result<bool, PgTransactionError<BusinessError>>>,
{
    if mode == PeopleEnforcementMode::Disabled {
        return Ok(true);
    }
    probe_call.await
}

/// Reads the retained people-package mode from the environment and applies
/// it to the bound Commercial probe, mirroring
/// `expenseWorkCreationAvailable(db, actor)` in TypeScript.
pub async fn expense_creation_available(
    probe: &dyn ExpenseCreationProbe,
    connection: &mut PgConnection,
    company_id: &str,
    now: TimestampMillis,
) -> Result<bool, PgTransactionError<BusinessError>> {
    expense_creation_available_with_mode(
        probe,
        people_package_enforcement_mode()?,
        connection,
        company_id,
        now,
    )
    .await
}

pub async fn expense_creation_available_with_mode(
    probe: &dyn ExpenseCreationProbe,
    mode: PeopleEnforcementMode,
    connection: &mut PgConnection,
    company_id: &str,
    now: TimestampMillis,
) -> Result<bool, PgTransactionError<BusinessError>> {
    resolve_expense_creation(
        mode,
        probe.expense_new_work_allowed(connection, company_id, mode, now),
    )
    .await
}

/// Keeps or drops the `expense` creation kind, exactly the retained
/// `creation.filter(entry => entry.kind !== 'expense')` denial arm.
pub fn retain_expense_creation(creation: &mut Vec<String>, expense_available: bool) {
    if !expense_available {
        creation.retain(|kind| kind != "expense");
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkCapabilityScope<'a> {
    pub company_id: &'a str,
    pub user_id: &'a str,
    pub branch_id: Option<&'a str>,
    pub department_id: Option<&'a str>,
    pub beta: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InventoryPreparation {
    pub can_prepare_counts: bool,
    pub can_prepare_transfers: bool,
}

/// The single active employee/contractor engagement wins. Zero or multiple
/// active engagements map to the TypeScript 409 and therefore to `None` here.
pub async fn active_staff_roster_required(
    connection: &mut PgConnection,
    company_id: &str,
    user_id: &str,
    now: i64,
) -> Result<Option<bool>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT COALESCE(pos.roster_required,0)=1 roster_required \
         FROM hr_people p \
         JOIN hr_engagements e ON e.person_id=p.id AND e.company_id=p.company_id \
         LEFT JOIN organization_positions pos ON pos.id=e.position_id \
           AND pos.company_id=e.company_id AND pos.active=1 \
         WHERE p.company_id=$1 AND p.status='active' AND p.merged_into_id IS NULL \
         AND p.user_id=$2 AND e.status='active' \
         AND e.start_date::date<=current_date \
         AND (e.end_date IS NULL OR e.end_date::date>=current_date) \
         AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=p.user_id \
           AND a.company_id=p.company_id AND a.revoked_at IS NULL \
           AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
           AND iam_principal_active(a.user_id,a.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
           AND a.valid_from<=$3 AND a.valid_until>$4) \
         LIMIT 2",
    )
    .bind(company_id)
    .bind(user_id)
    .bind(now)
    .bind(now)
    .fetch_all(&mut *connection)
    .await?;
    if rows.len() != 1 {
        return Ok(None);
    }
    Ok(Some(rows[0].try_get::<bool, _>("roster_required")?))
}

/// A member is covered when their active team covers the exact workspace.
pub async fn covered_team(
    connection: &mut PgConnection,
    scope: &WorkCapabilityScope<'_>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM service_team_members m \
         JOIN service_teams t ON t.id=m.team_id AND t.company_id=m.company_id AND t.active=1 \
         JOIN service_team_coverage c ON c.team_id=t.id AND c.company_id=t.company_id \
         JOIN organization_nodes n ON n.id=c.scope_node_id AND n.company_id=c.company_id AND n.status='active' \
         LEFT JOIN organization_nodes b ON b.id=n.branch_id AND b.company_id=n.company_id AND b.kind='branch' \
         WHERE m.company_id=$1 AND m.user_id=$2 AND ( \
           (c.scope_kind='holding' AND n.kind='company' AND n.id=m.company_id) OR \
           (c.scope_kind='branch' AND n.kind='branch' AND ($3::text IS NULL OR n.id=$3)) OR \
           (c.scope_kind='department' AND n.kind='department' \
             AND (n.branch_id IS NULL OR b.status='active') \
             AND ($4::text IS NULL OR n.branch_id=$4) \
             AND ($5::text IS NULL OR n.id=$5)) \
         ))",
    )
    .bind(scope.company_id)
    .bind(scope.user_id)
    .bind(scope.branch_id)
    .bind(scope.branch_id)
    .bind(scope.department_id)
    .fetch_one(&mut *connection)
    .await
}

/// Reads the probes and applies the exact capability ordering. The Expense
/// gate is the caller's purchased `people.expenses` new-work decision.
pub async fn read_work_capabilities(
    connection: &mut PgConnection,
    scope: &WorkCapabilityScope<'_>,
    now: i64,
    inventory: InventoryPreparation,
    expense_available: bool,
) -> Result<WorkCapabilitiesFact, sqlx::Error> {
    let active_staff =
        active_staff_roster_required(connection, scope.company_id, scope.user_id, now).await?;
    let team = covered_team(connection, scope).await?;
    let facts = WorkCapabilityFacts {
        beta: scope.beta,
        active_staff: CapabilityProbe::Value(active_staff),
        covered_team: CapabilityProbe::Value(team),
        can_prepare_counts: inventory.can_prepare_counts,
        can_prepare_transfers: inventory.can_prepare_transfers,
    };
    let mut result = work_capabilities(&facts);
    retain_expense_creation(&mut result.creation, expense_available);
    Ok(result)
}

/// The guided-intake half of `getWorkCapabilities`: reads the same owner
/// probes on the caller's connection and projects the exact `creation` facts
/// consumed by `guidedIntake.actions()`. The inventory and Expense gates and
/// the current scope are applied by `read_work_capabilities`, never here.
pub async fn read_guided_intake_capabilities(
    connection: &mut PgConnection,
    scope: &WorkCapabilityScope<'_>,
    now: i64,
    inventory: InventoryPreparation,
    expense_available: bool,
) -> Result<GuidedIntakeCapabilities, sqlx::Error> {
    let capabilities =
        read_work_capabilities(connection, scope, now, inventory, expense_available).await?;
    Ok(GuidedIntakeCapabilities::from_creation(
        &capabilities.creation,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe_error() -> PgTransactionError<BusinessError> {
        BusinessError::new(
            FailureKind::Unavailable,
            "EXPENSE_PROBE_UNAVAILABLE",
            "Probe unavailable.",
        )
        .into()
    }

    #[test]
    fn people_mode_defaults_disabled_and_accepts_shadow() {
        assert_eq!(
            people_enforcement_mode_from(None, None).unwrap(),
            PeopleEnforcementMode::Disabled
        );
        assert_eq!(
            people_enforcement_mode_from(Some("disabled"), Some("production")).unwrap(),
            PeopleEnforcementMode::Disabled
        );
        assert_eq!(
            people_enforcement_mode_from(Some("shadow"), Some("local")).unwrap(),
            PeopleEnforcementMode::Shadow
        );
    }

    #[test]
    fn people_mode_enforced_requires_local_environment() {
        assert_eq!(
            people_enforcement_mode_from(Some("enforced"), Some("local")).unwrap(),
            PeopleEnforcementMode::Enforced
        );
        let denied =
            people_enforcement_mode_from(Some("enforced"), Some("production")).unwrap_err();
        assert_eq!(denied.code, "PACKAGE_ENFORCEMENT_ENVIRONMENT");
        assert_eq!(denied.kind, FailureKind::Unavailable);
        let denied = people_enforcement_mode_from(Some("shadow"), None).unwrap_err();
        assert_eq!(denied.code, "PACKAGE_ENFORCEMENT_ENVIRONMENT");
    }

    #[test]
    fn people_mode_unknown_value_fails_closed_with_configuration_code() {
        for raw in ["", "on", "DEPRECATED"] {
            let denied = people_enforcement_mode_from(Some(raw), Some("local")).unwrap_err();
            assert_eq!(denied.code, "PACKAGE_ENFORCEMENT_CONFIGURATION", "{raw:?}");
        }
    }

    #[tokio::test]
    async fn expense_creation_disabled_bypasses_the_probe() {
        // The retained oracle returns true before reading purchase facts;
        // a probe that would deny (or fail) must not even be consulted.
        let allowed = resolve_expense_creation(PeopleEnforcementMode::Disabled, async {
            Err(probe_error())
        })
        .await
        .unwrap();
        assert!(allowed);
    }

    #[tokio::test]
    async fn expense_creation_allow_and_deny_delegate_to_the_probe() {
        for mode in [
            PeopleEnforcementMode::Shadow,
            PeopleEnforcementMode::Enforced,
        ] {
            assert!(
                resolve_expense_creation(mode, async { Ok(true) })
                    .await
                    .unwrap(),
                "{mode:?} admit"
            );
            assert!(
                !resolve_expense_creation(mode, async { Ok(false) })
                    .await
                    .unwrap(),
                "{mode:?} deny"
            );
        }
    }

    #[tokio::test]
    async fn expense_creation_probe_error_propagates_unchanged() {
        let denied = resolve_expense_creation(PeopleEnforcementMode::Enforced, async {
            Err(probe_error())
        })
        .await
        .unwrap_err();
        match denied {
            PgTransactionError::Business(error) => {
                assert_eq!(error.code, "EXPENSE_PROBE_UNAVAILABLE");
            }
            PgTransactionError::Persistence(_) => panic!("probe error must stay business"),
        }
    }

    #[test]
    fn expense_creation_filter_keeps_or_drops_only_expense() {
        let mut creation = vec![
            "expense".to_owned(),
            "service_request".to_owned(),
            "leave".to_owned(),
        ];
        retain_expense_creation(&mut creation, true);
        assert_eq!(creation, ["expense", "service_request", "leave"]);
        retain_expense_creation(&mut creation, false);
        assert_eq!(creation, ["service_request", "leave"]);
    }

    #[test]
    fn expense_creation_capability_is_the_retained_people_expenses_gate() {
        assert_eq!(EXPENSE_CREATION_CAPABILITY, "people.expenses");
    }
}
