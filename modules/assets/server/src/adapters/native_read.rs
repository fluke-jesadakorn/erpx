//! Bind a registered Assets read plan on the caller's own transaction.
//!
//! The adapter only maps caller scope facts onto the exact registered SQL and
//! its ordered bind positions. It never opens a connection, commits, locks, or
//! changes a live TypeScript reader; authority stays with the retained caller.
use crate::public::native_read::{self, BindField, ReadPlan};
use erpx_platform_shared_server::public::BusinessError;

/// Scope facts the live caller already resolved from its WorkContext.
#[derive(Clone, Debug, Default)]
pub struct ReadScope<'a> {
    /// Public Field Service Asset identifier (not a typed `RecordId`).
    pub asset_id: Option<&'a str>,
    pub company_id: Option<&'a str>,
    /// `packageId === 'assets'` from the retained package-obligation caller.
    pub is_base: Option<bool>,
    /// Closed owner record key used by descriptor, source and existence reads.
    pub target_id: Option<&'a str>,
    pub assignment_id: Option<&'a str>,
    pub user_id: Option<&'a str>,
    pub role: Option<&'a str>,
    /// Nullable scope node; absent binds SQL `NULL`.
    pub branch_id: Option<&'a str>,
    /// Nullable scope node; absent binds SQL `NULL`.
    pub department_id: Option<&'a str>,
    pub finance_asset_id: Option<&'a str>,
    pub witness: Option<&'a str>,
}

/// A plan ready for the caller to run on its existing SQL snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundPlan {
    pub kind: &'static str,
    pub sql: &'static str,
    /// `None` is a PG `NULL` bind (scope nodes are nullable).
    pub binds: Vec<Option<String>>,
}

fn scope_required(field: BindField) -> BusinessError {
    let message = match field {
        BindField::AssetId => "The Assets read needs the Field Service Asset id.",
        BindField::CompanyId => "The Assets read needs the current Company.",
        BindField::IsBase => "The Assets read needs the package obligation scope.",
        BindField::TargetId => "The Assets read needs the source record id.",
        BindField::AssignmentId => "The Assets read needs the current assignment.",
        BindField::UserId => "The Assets read needs the current user.",
        BindField::Role => "The Assets read needs the current role.",
        BindField::FinanceAssetId => "The Assets read needs the Finance Asset id.",
        BindField::Witness => "The Assets read needs the source witness.",
        BindField::BranchId | BindField::DepartmentId => unreachable!("nullable scope node"),
    };
    BusinessError::invalid("ASSETS_READ_SCOPE_REQUIRED", message)
}

/// Bind `kind` using `scope`, preserving the exact registered SQL and order.
pub fn bind(kind: &str, scope: &ReadScope<'_>) -> Result<BoundPlan, BusinessError> {
    let plan: &'static ReadPlan = native_read::plan(kind).ok_or_else(native_read::invalid)?;
    let mut binds = Vec::with_capacity(plan.binds.len());
    for &field in plan.binds {
        let required = |value: Option<&str>| {
            value
                .map(str::to_owned)
                .ok_or_else(|| scope_required(field))
        };
        let value = match field {
            // Nullable scope nodes bind SQL `NULL` when the caller has no node.
            BindField::BranchId => scope.branch_id.map(str::to_owned),
            BindField::DepartmentId => scope.department_id.map(str::to_owned),
            BindField::IsBase => Some(
                scope
                    .is_base
                    .map(|base| base.to_string())
                    .ok_or_else(|| scope_required(field))?,
            ),
            BindField::AssetId => Some(required(scope.asset_id)?),
            BindField::CompanyId => Some(required(scope.company_id)?),
            BindField::TargetId => Some(required(scope.target_id)?),
            BindField::AssignmentId => Some(required(scope.assignment_id)?),
            BindField::UserId => Some(required(scope.user_id)?),
            BindField::Role => Some(required(scope.role)?),
            BindField::FinanceAssetId => Some(required(scope.finance_asset_id)?),
            BindField::Witness => Some(required(scope.witness)?),
        };
        binds.push(value);
    }
    Ok(BoundPlan {
        kind: plan.kind,
        sql: plan.sql,
        binds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::public::native_read as kinds;

    fn full_scope<'a>() -> ReadScope<'a> {
        ReadScope {
            asset_id: Some("asset-1"),
            company_id: Some("company-1"),
            is_base: Some(true),
            target_id: Some("target-1"),
            assignment_id: Some("assignment-1"),
            user_id: Some("user-1"),
            role: Some("owner"),
            branch_id: None,
            department_id: Some("department-1"),
            finance_asset_id: Some("finance-1"),
            witness: Some("witness-1"),
        }
    }

    #[test]
    fn every_registered_kind_binds_without_losing_its_plan() {
        for kind in kinds::kinds()
            .chain(kinds::guard_kinds())
            .chain(kinds::lock_kinds())
        {
            let bound = bind(kind, &full_scope()).expect("bindable plan");
            let plan = kinds::plan(kind).unwrap();
            assert_eq!(bound.kind, kind);
            assert_eq!(bound.sql, plan.sql);
            assert_eq!(bound.binds.len(), bound.sql.matches('?').count(), "{kind}");
        }
    }

    #[test]
    fn obligation_binds_preserve_company_and_boolean_order() {
        let bound = bind(kinds::RD_OBLIGATIONS_BASE, &full_scope()).unwrap();
        assert_eq!(bound.binds, vec![Some("company-1".to_owned()), Some("true".to_owned())]);
        let scoped = ReadScope {
            is_base: Some(false),
            ..full_scope()
        };
        assert_eq!(
            bind(kinds::RD_OBLIGATIONS_PREVENTIVE, &scoped)
                .unwrap()
                .binds,
            vec![Some("company-1".to_owned()), Some("false".to_owned())]
        );
    }

    #[test]
    fn nullable_scope_nodes_bind_null_without_requiring_a_value() {
        let bound = bind(kinds::RD_FINANCIAL_PHYSICAL_LINKS, &full_scope()).unwrap();
        assert_eq!(
            bound.binds,
            vec![
                Some("company-1".to_owned()),
                Some("finance-1".to_owned()),
                None,
                None,
                Some("department-1".to_owned()),
                Some("department-1".to_owned()),
            ]
        );
        let missing = ReadScope {
            finance_asset_id: None,
            ..full_scope()
        };
        assert_eq!(
            bind(kinds::RD_FINANCIAL_PHYSICAL_LINKS, &missing)
                .unwrap_err()
                .code,
            "ASSETS_READ_SCOPE_REQUIRED"
        );
    }

    #[test]
    fn record_source_binds_follow_the_scope_order() {
        let bound = bind(kinds::RD_RECORD_ASSET_SOURCE, &full_scope()).unwrap();
        assert_eq!(
            bound.binds,
            vec![
                Some("target-1".to_owned()),
                Some("company-1".to_owned()),
                None,
                None,
                Some("department-1".to_owned()),
                Some("department-1".to_owned()),
                Some("assignment-1".to_owned()),
                Some("user-1".to_owned()),
                Some("owner".to_owned()),
            ]
        );
        for kind in [kinds::RD_RECORD_WORK_SOURCE, kinds::RD_RECORD_PLAN_SOURCE] {
            let bound = bind(kind, &full_scope()).unwrap();
            assert_eq!(bound.binds.len(), 9, "{kind}");
            assert_eq!(bound.sql.matches('?').count(), 9, "{kind}");
        }
    }

    #[test]
    fn required_scope_and_unknown_kind_are_validation_errors() {
        assert_eq!(
            bind("bogus.read", &full_scope()).unwrap_err().code,
            "ASSETS_READ_PLAN_INVALID"
        );
        assert_eq!(
            bind(kinds::RD_FS_ASSET_ATTACHMENT_IMAGE, &ReadScope::default())
                .unwrap_err()
                .code,
            "ASSETS_READ_SCOPE_REQUIRED"
        );
        assert_eq!(
            bind(kinds::RD_OBLIGATIONS_BASE, &ReadScope::default())
                .unwrap_err()
                .code,
            "ASSETS_READ_SCOPE_REQUIRED"
        );
    }
}
