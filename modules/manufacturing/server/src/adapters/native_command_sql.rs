//! Bind a registered caller-unit read plan on the caller's own transaction.
//!
//! A plan carries exact owner SQL and an ordered bind list. This adapter only
//! maps caller scope facts onto those positions; it never opens a connection,
//! commits, locks, or emits a status marker. A missing required scope is a
//! planning error, not a runtime 503, and a `None` branch scope binds SQL NULL
//! so the caller's existing unscoped predicate keeps working. Live TypeScript
//! reads stay authoritative until the per-caller cutover in
//! `tests/unit/manufacturing/native-read-plan.spec.md`.
use crate::public::native_command::{self, BindField, ReadPlan};
use erpx_platform_shared_server::public::BusinessError;

/// Scope facts the live caller already resolved from its WorkContext.
#[derive(Clone, Debug, Default)]
pub struct ReadScope<'a> {
    pub id: Option<&'a str>,
    pub company_id: Option<&'a str>,
    /// `None` binds SQL NULL and preserves `(?::text IS NULL OR branch_id=?)`.
    pub branch_id: Option<&'a str>,
    pub specification_id: Option<&'a str>,
    pub order_id: Option<&'a str>,
    pub version: Option<i64>,
    pub product_id: Option<&'a str>,
    pub status: Option<&'a str>,
    pub user_id: Option<&'a str>,
    pub now: Option<i64>,
    pub ordinal: Option<i64>,
    pub assignment_id: Option<&'a str>,
    pub module: Option<&'a str>,
    pub command_id: Option<&'a str>,
    pub operation: Option<&'a str>,
    pub record_id: Option<&'a str>,
    pub actor_id: Option<&'a str>,
    pub currency: Option<&'a str>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub query: Option<&'a str>,
    pub cursor_posted_at: Option<i64>,
    pub cursor_id: Option<&'a str>,
    /// `None` binds SQL NULL and preserves the unscoped department predicate.
    pub department_id: Option<&'a str>,
    pub role: Option<&'a str>,
    pub limit: Option<i64>,
    pub kind: Option<&'a str>,
    pub witness: Option<&'a str>,
    pub modules_json: Option<&'a str>,
    /// Typed boolean scope fact (`?::boolean full` package-obligation bind).
    pub full: Option<bool>,
    /// Nullable current-assignment version (`(?::integer IS NULL OR g.version=?)`).
    pub assignment_version: Option<i64>,
    /// Nullable published-role revision (`(?::integer IS NULL OR role.published_revision=?)`).
    pub role_revision: Option<i64>,
    /// Nullable current session id (revoked-session probe bind).
    pub session_id: Option<&'a str>,
    /// Nullable IAM identity version (member-version probe binds).
    pub identity_version: Option<i64>,
    /// Nullable emergency-access expiry (`(?::bigint IS NULL OR ?::bigint>?now)` binds).
    pub emergency_until: Option<i64>,
    /// Current work-context revision (authority-shape bind, required when present).
    pub revision: Option<i64>,
    /// Nullable HR appointment version (hr-seat probe bind).
    pub hr_appointment_version: Option<i64>,
}

/// A plan ready for the caller to run on its existing SQL snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundPlan {
    pub kind: &'static str,
    pub caller: &'static str,
    pub sql: &'static str,
    /// Ordered bind values; `None` is a SQL NULL branch scope.
    pub binds: Vec<Option<String>>,
}

fn scope_required(_kind: &str, field: BindField) -> BusinessError {
    let message = match field {
        BindField::Id => "The Manufacturing read needs a record id.",
        BindField::CompanyId => "The Manufacturing read needs the current Company.",
        BindField::BranchId => "The Manufacturing read needs a branch scope.",
        BindField::SpecificationId => "The Manufacturing read needs a specification id.",
        BindField::OrderId => "The Manufacturing read needs an order id.",
        BindField::Version => "The Manufacturing read needs a specification version.",
        BindField::ProductId => "The Manufacturing read needs a product id.",
        BindField::Status => "The Manufacturing read needs a record status.",
        BindField::UserId => "The Manufacturing read needs the current user.",
        BindField::Now => "The Manufacturing read needs the current time.",
        BindField::Ordinal => "The Manufacturing read needs an operation ordinal.",
        BindField::AssignmentId => "The Manufacturing read needs the current assignment.",
        BindField::Module => "The Manufacturing read needs a selected module.",
        BindField::CommandId => "The Manufacturing read needs a command id.",
        BindField::Operation => "The Manufacturing read needs a command operation.",
        BindField::RecordId => "The Manufacturing read needs a record id.",
        BindField::ActorId => "The Manufacturing read needs the current actor.",
        BindField::Currency => "The Manufacturing read needs a currency.",
        BindField::FromMs => "The Manufacturing read needs a start time.",
        BindField::ToMs => "The Manufacturing read needs an end time.",
        BindField::Query => "The Manufacturing read needs a search query.",
        BindField::CursorPostedAt => "The Manufacturing read needs a cursor time.",
        BindField::CursorId => "The Manufacturing read needs a cursor id.",
        BindField::DepartmentId => "The Manufacturing read needs a department scope.",
        BindField::Role => "The Manufacturing read needs a role.",
        BindField::Limit => "The Manufacturing read needs a limit.",
        BindField::Kind => "The Manufacturing read needs a record kind.",
        BindField::Witness => "The Manufacturing read needs a source witness.",
        BindField::ModulesJson => "The Manufacturing read needs selected modules.",
        BindField::Full => "The Manufacturing read needs the package scope fact.",
        BindField::AssignmentVersion => "The Manufacturing read needs an assignment version.",
        BindField::RoleRevision => "The Manufacturing read needs a role revision.",
        BindField::SessionId => "The Manufacturing read needs a session id.",
        BindField::IdentityVersion => "The Manufacturing read needs an identity version.",
        BindField::EmergencyUntil => "The Manufacturing read needs an emergency expiry.",
        BindField::Revision => "The Manufacturing read needs a work-context revision.",
        BindField::HrAppointmentVersion => "The Manufacturing read needs an HR appointment version.",
    };
    BusinessError::invalid("MANUFACTURING_READ_SCOPE_REQUIRED", message)
}

fn bind_fields(plan: &'static ReadPlan, scope: &ReadScope<'_>) -> Result<BoundPlan, BusinessError> {
    let mut binds = Vec::with_capacity(plan.binds.len());
    for &field in plan.binds {
        let value = match field {
            BindField::Version => scope.version.map(|value| value.to_string()),
            BindField::BranchId => scope.branch_id.map(str::to_owned),
            BindField::Id => scope.id.map(str::to_owned),
            BindField::CompanyId => scope.company_id.map(str::to_owned),
            BindField::SpecificationId => scope.specification_id.map(str::to_owned),
            BindField::OrderId => scope.order_id.map(str::to_owned),
            BindField::ProductId => scope.product_id.map(str::to_owned),
            BindField::Status => scope.status.map(str::to_owned),
            BindField::UserId => scope.user_id.map(str::to_owned),
            BindField::Now => scope.now.map(|value| value.to_string()),
            BindField::Ordinal => scope.ordinal.map(|value| value.to_string()),
            BindField::AssignmentId => scope.assignment_id.map(str::to_owned),
            BindField::Module => scope.module.map(str::to_owned),
            BindField::CommandId => scope.command_id.map(str::to_owned),
            BindField::Operation => scope.operation.map(str::to_owned),
            BindField::RecordId => scope.record_id.map(str::to_owned),
            BindField::ActorId => scope.actor_id.map(str::to_owned),
            BindField::Currency => scope.currency.map(str::to_owned),
            BindField::FromMs => scope.from_ms.map(|value| value.to_string()),
            BindField::ToMs => scope.to_ms.map(|value| value.to_string()),
            BindField::Query => scope.query.map(str::to_owned),
            BindField::CursorPostedAt => scope.cursor_posted_at.map(|value| value.to_string()),
            BindField::CursorId => scope.cursor_id.map(str::to_owned),
            BindField::DepartmentId => scope.department_id.map(str::to_owned),
            BindField::Role => scope.role.map(str::to_owned),
            BindField::Limit => scope.limit.map(|value| value.to_string()),
            BindField::Kind => scope.kind.map(str::to_owned),
            BindField::Witness => scope.witness.map(str::to_owned),
            BindField::ModulesJson => scope.modules_json.map(str::to_owned),
            BindField::Full => scope.full.map(|value| value.to_string()),
            BindField::AssignmentVersion => scope.assignment_version.map(|value| value.to_string()),
            BindField::RoleRevision => scope.role_revision.map(|value| value.to_string()),
            BindField::SessionId => scope.session_id.map(str::to_owned),
            BindField::IdentityVersion => scope.identity_version.map(|value| value.to_string()),
            BindField::EmergencyUntil => scope.emergency_until.map(|value| value.to_string()),
            BindField::Revision => scope.revision.map(|value| value.to_string()),
            BindField::HrAppointmentVersion => {
                scope.hr_appointment_version.map(|value| value.to_string())
            }
        };
        match value {
            Some(value) => binds.push(Some(value)),
            None if matches!(
                field,
                BindField::BranchId
                    | BindField::ProductId
                    | BindField::Status
                    | BindField::DepartmentId
                    | BindField::AssignmentVersion
                    | BindField::RoleRevision
                    | BindField::SessionId
                    | BindField::IdentityVersion
                    | BindField::EmergencyUntil
                    | BindField::HrAppointmentVersion
            ) =>
            {
                binds.push(None)
            }
            None => return Err(scope_required(plan.kind, field)),
        }
    }
    Ok(BoundPlan {
        kind: plan.kind,
        caller: plan.caller,
        sql: plan.sql,
        binds,
    })
}

/// Bind `kind` using `scope`, preserving the exact registered SQL and order.
pub fn bind(kind: &str, scope: &ReadScope<'_>) -> Result<BoundPlan, BusinessError> {
    let plan: &'static ReadPlan = native_command::plan(kind).ok_or_else(native_command::invalid)?;
    bind_fields(plan, scope)
}

/// Bind a registered caller-unit guard condition on the caller's own unit.
pub fn bind_guard(kind: &str, scope: &ReadScope<'_>) -> Result<BoundPlan, BusinessError> {
    let plan: &'static ReadPlan =
        native_command::guard_plan(kind).ok_or_else(native_command::invalid)?;
    bind_fields(plan, scope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::public::native_command as kinds;

    fn full_scope<'a>() -> ReadScope<'a> {
        ReadScope {
            id: Some("record-1"),
            company_id: Some("company-1"),
            branch_id: Some("branch-1"),
            specification_id: Some("spec-1"),
            order_id: Some("order-1"),
            version: Some(3),
            product_id: Some("product-1"),
            status: Some("released"),
            user_id: Some("user-1"),
            now: Some(1000),
            ordinal: Some(2),
            assignment_id: Some("assignment-1"),
            module: Some("manufacturing"),
            command_id: Some("command-1"),
            operation: Some("manufacturing.order.reserve"),
            record_id: Some("record-1"),
            actor_id: Some("user-1"),
            currency: Some("THB"),
            from_ms: Some(1767225600000),
            to_ms: Some(1798761600000),
            query: Some("abc"),
            cursor_posted_at: Some(1750000000000),
            cursor_id: Some("m-cursor-1"),
            department_id: Some("dept-1"),
            role: Some("role-1"),
            limit: Some(26),
            kind: Some("specification"),
            witness: Some("witness-1"),
            modules_json: Some("[\"manufacturing\"]"),
            full: Some(true),
            assignment_version: Some(7),
            role_revision: Some(11),
            session_id: Some("session-1"),
            identity_version: Some(13),
            emergency_until: Some(1798761600000),
            revision: Some(5),
            hr_appointment_version: Some(3),
        }
    }

    #[test]
    fn every_registered_kind_binds_without_losing_its_plan() {
        for kind in kinds::kinds() {
            let bound = bind(kind, &full_scope()).expect("bindable plan");
            let plan = kinds::plan(kind).unwrap();
            assert_eq!(bound.kind, kind);
            assert_eq!(bound.sql, plan.sql);
            assert_eq!(bound.caller, plan.caller);
            assert_eq!(bound.binds.len(), bound.sql.matches('?').count(), "{kind}");
            assert!(
                bound.binds.iter().all(Option::is_some),
                "{kind}: full scope"
            );
        }
        for kind in kinds::guard_kinds() {
            let bound = bind_guard(kind, &full_scope()).expect("bindable guard");
            let plan = kinds::guard_plan(kind).unwrap();
            assert_eq!(bound.kind, kind);
            assert_eq!(bound.sql, plan.sql);
            assert_eq!(bound.binds.len(), bound.sql.matches('?').count(), "{kind}");
            assert!(
                bound.binds.iter().all(Option::is_some),
                "{kind}: full guard scope"
            );
        }
    }

    #[test]
    fn optional_branch_binds_null_and_keeps_the_unscoped_predicate() {
        let scope = ReadScope {
            company_id: Some("company-1"),
            branch_id: None,
            ..ReadScope::default()
        };
        let bound = bind(kinds::RD_ORDERS, &scope).unwrap();
        assert_eq!(bound.binds, vec![Some("company-1".to_owned()), None, None,]);
        assert!(bound.sql.contains("(?::text IS NULL OR o.branch_id=?)"));
        let detail = bind(
            kinds::RD_ORDER_DETAIL,
            &ReadScope {
                id: Some("order-1"),
                branch_id: None,
                ..scope
            },
        )
        .unwrap();
        assert_eq!(detail.binds.len(), 4);
        assert!(detail.binds[2].is_none() && detail.binds[3].is_none());
        let reservation = bind(
            kinds::RD_MATERIAL_RESERVATION,
            &ReadScope {
                order_id: Some("order-1"),
                product_id: None,
                ..ReadScope::default()
            },
        )
        .unwrap();
        assert_eq!(reservation.binds, vec![Some("order-1".to_owned()), None]);
        let version = bind_guard(
            kinds::GUARD_ORDER_VERSION,
            &ReadScope {
                id: Some("order-1"),
                version: Some(4),
                status: None,
                ..ReadScope::default()
            },
        )
        .unwrap();
        assert_eq!(
            version.binds,
            vec![Some("order-1".to_owned()), Some("4".to_owned()), None,]
        );
    }

    #[test]
    fn required_scope_and_unknown_kind_are_validation_errors() {
        assert_eq!(
            bind("bogus.read", &full_scope()).unwrap_err().code,
            "MANUFACTURING_READ_PLAN_INVALID"
        );
        assert_eq!(
            bind_guard("bogus.guard", &full_scope()).unwrap_err().code,
            "MANUFACTURING_READ_PLAN_INVALID"
        );
        assert_eq!(
            bind_guard(kinds::GUARD_APPROVED_SPECIFICATION, &ReadScope::default())
                .unwrap_err()
                .code,
            "MANUFACTURING_READ_SCOPE_REQUIRED"
        );
        assert_eq!(
            bind(kinds::RD_SPECIFICATION, &ReadScope::default())
                .unwrap_err()
                .code,
            "MANUFACTURING_READ_SCOPE_REQUIRED"
        );
        assert_eq!(
            bind(kinds::RD_ORDER_EVENTS, &ReadScope::default())
                .unwrap_err()
                .code,
            "MANUFACTURING_READ_SCOPE_REQUIRED"
        );
        assert_eq!(
            bind(
                kinds::RD_SPECIFICATION_VERSION,
                &ReadScope {
                    id: Some("spec-1"),
                    company_id: Some("company-1"),
                    ..ReadScope::default()
                }
            )
            .unwrap_err()
            .code,
            "MANUFACTURING_READ_SCOPE_REQUIRED"
        );
    }

    #[test]
    fn bind_order_matches_live_caller_order() {
        let bound = bind(kinds::RD_ORDER_DETAIL, &full_scope()).unwrap();
        assert_eq!(
            bound.binds,
            vec![
                Some("record-1".to_owned()),
                Some("company-1".to_owned()),
                Some("branch-1".to_owned()),
                Some("branch-1".to_owned()),
            ]
        );
        let operations = bind(kinds::RD_ORDER_OPERATIONS, &full_scope()).unwrap();
        assert_eq!(
            operations.binds,
            vec![Some("order-1".to_owned()), Some("spec-1".to_owned()),]
        );
        let versioned = bind(kinds::RD_SPECIFICATION_VERSION, &full_scope()).unwrap();
        assert_eq!(
            versioned.binds,
            vec![
                Some("record-1".to_owned()),
                Some("company-1".to_owned()),
                Some("3".to_owned()),
            ]
        );
        let sequence = bind_guard(kinds::GUARD_ROUTING_SEQUENCE, &full_scope()).unwrap();
        assert_eq!(
            sequence.binds,
            vec![
                Some("spec-1".to_owned()),
                Some("2".to_owned()),
                Some("order-1".to_owned()),
            ]
        );
        let scoped = bind(kinds::RD_SCOPED_ORDER, &full_scope()).unwrap();
        assert_eq!(
            scoped.binds,
            vec![
                Some("record-1".to_owned()),
                Some("company-1".to_owned()),
                Some("branch-1".to_owned()),
                Some("branch-1".to_owned()),
            ]
        );
        let selected = bind(kinds::RD_PRODUCTION_MODULE_CURRENT, &full_scope()).unwrap();
        assert_eq!(
            selected.binds,
            vec![
                Some("manufacturing".to_owned()),
                Some("assignment-1".to_owned()),
            ]
        );
        let receipt = bind(kinds::RD_COMMAND_RECEIPT, &full_scope()).unwrap();
        assert_eq!(
            receipt.binds,
            vec![
                Some("command-1".to_owned()),
                Some("manufacturing.order.reserve".to_owned()),
                Some("record-1".to_owned()),
                Some("user-1".to_owned()),
                Some("company-1".to_owned()),
            ]
        );
        let order_guard = bind_guard(kinds::GUARD_ATTACHMENT_ORDER_VERSION, &full_scope()).unwrap();
        assert_eq!(
            order_guard.binds,
            vec![
                Some("record-1".to_owned()),
                Some("company-1".to_owned()),
                Some("3".to_owned()),
            ]
        );
    }

    #[test]
    fn executive_cost_binds_keep_the_caller_order() {
        let search = bind(
            kinds::RD_EXECUTIVE_COST_SEARCH_QUERY_CURSOR_ENFORCED,
            &full_scope(),
        )
        .unwrap();
        assert_eq!(
            search.binds,
            vec![
                Some("company-1".to_owned()),
                Some("branch-1".to_owned()),
                Some("branch-1".to_owned()),
                Some("THB".to_owned()),
                Some("1767225600000".to_owned()),
                Some("1798761600000".to_owned()),
                Some("abc".to_owned()),
                Some("abc".to_owned()),
                Some("abc".to_owned()),
                Some("abc".to_owned()),
                Some("1750000000000".to_owned()),
                Some("m-cursor-1".to_owned()),
                Some("dept-1".to_owned()),
                Some("assignment-1".to_owned()),
                Some("user-1".to_owned()),
                Some("role-1".to_owned()),
                Some("26".to_owned()),
            ]
        );
        let read = bind(kinds::RD_EXECUTIVE_COST_READ, &full_scope()).unwrap();
        assert_eq!(read.binds.len(), 8);
        assert_eq!(read.binds[6], Some("record-1".to_owned()));
        assert_eq!(read.binds[7], Some("26".to_owned()));
        let unscoped_department = ReadScope {
            department_id: None,
            ..full_scope()
        };
        let enforced = bind(kinds::RD_EXECUTIVE_COST_READ_ENFORCED, &unscoped_department).unwrap();
        assert_eq!(enforced.binds.len(), 12);
        assert_eq!(enforced.binds[7], None);
    }
}
