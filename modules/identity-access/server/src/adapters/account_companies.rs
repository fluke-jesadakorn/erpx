//! Eligible Company choices require a live native Holding account, not a
//! preselected Company or a serialized account/grant list supplied by Next.
use super::{
    account_work_roles::lock_account_work_roles, holding_work_context::HoldingAccountScope,
};
use erpx_organization_server::public::{PgOrganizationReader, read_company_context};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind};
use sqlx::PgConnection;
type Error = PgTransactionError<BusinessError>;
#[derive(Clone, Debug, serde::Serialize)]
#[cfg_attr(feature = "contracts", derive(ts_rs::TS, utoipa::ToSchema))]
pub struct AccountCompanyChoice {
    pub id: String,
    pub slug: String,
    pub name: String,
}
/// Picker bound mirrored by the retained TS consumer, which rejects a
/// Company selection longer than 256 and duplicate Company ids. The SQL
/// below fetches at most one extra row (LIMIT 257) to detect the overflow.
const MAX_COMPANY_CHOICES: usize = 256;
fn exceeds_choice_bound(count: usize) -> bool {
    count > MAX_COMPANY_CHOICES
}
fn too_many_choices() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "ACCOUNT_COMPANIES_UNAVAILABLE",
        "The Company selection exceeds this bounded read.",
    )
    .into()
}
fn sort_choices(choices: &mut Vec<AccountCompanyChoice>) {
    choices.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
}
pub async fn lock_account_company_sources(c: &mut PgConnection) -> Result<(), Error> {
    lock_account_work_roles(c, false).await
}
pub async fn read_account_companies(
    c: &mut PgConnection,
    account: &HoldingAccountScope,
    now: i64,
) -> Result<Vec<AccountCompanyChoice>, Error> {
    account.require_current(c, now).await?;
    // This is the original Company-picker rule: current Holding-scoped grants,
    // current published Holding scope and a current principal. Branch-only grants
    // do not silently expose the whole Company in a Company picker.
    let companies:Vec<String>=sqlx::query_scalar("SELECT DISTINCT a.company_id FROM assignments a WHERE a.user_id=$1 AND a.scope_kind='holding' AND a.revoked_at IS NULL AND a.valid_from<=$2 AND a.valid_until>$2 AND iam_assignment_active(a.id,$2) AND iam_principal_active(a.user_id,a.company_id,$2) AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions r WHERE r.session_id=$3 AND r.user_id=a.user_id AND r.company_id=a.company_id) AND EXISTS(SELECT 1 FROM iam_roles role JOIN iam_role_revisions revision ON revision.company_id=role.company_id AND revision.role_id=role.id AND revision.revision=role.published_revision WHERE role.id=a.role AND role.company_id IN('*',a.company_id) AND role.status='active' AND revision.scopes_json @> '[\"holding\"]'::jsonb) ORDER BY a.company_id LIMIT 257")
 .bind(account.user_id().as_str()).bind(now).bind(account.session_id().as_str()).fetch_all(&mut *c).await?;
    if exceeds_choice_bound(companies.len()) {
        return Err(too_many_choices());
    }
    let mut choices = Vec::new();
    for company in companies {
        let id = CompanyId::new(company)?;
        let context = read_company_context(
            &mut PgOrganizationReader::new(account.holding_id().clone(), c),
            &id,
        )
        .await;
        match context {
            Ok(context) => {
                let n = context.company();
                choices.push(AccountCompanyChoice {
                    id: id.as_str().into(),
                    slug: n.slug.clone(),
                    name: n.display_name.clone(),
                });
            }
            Err(Error::Business(e)) if e.kind == FailureKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    sort_choices(&mut choices);
    account.require_current(c, now).await?;
    Ok(choices)
}

#[cfg(test)]
mod tests {
    use super::{AccountCompanyChoice, exceeds_choice_bound, sort_choices, too_many_choices};
    use erpx_platform_shared_server::public::FailureKind;

    fn choice(id: &str, name: &str) -> AccountCompanyChoice {
        AccountCompanyChoice {
            id: id.into(),
            slug: format!("{id}-slug"),
            name: name.into(),
        }
    }

    /// Retained TS consumer bound: at most 256 Companies; 257 overflows.
    #[test]
    fn choice_bound_matches_retained_ts_consumer() {
        assert!(!exceeds_choice_bound(0));
        assert!(!exceeds_choice_bound(256));
        assert!(exceeds_choice_bound(257));
    }

    #[test]
    fn overflow_error_keeps_code_and_kind() {
        let super::Error::Business(error) = too_many_choices() else {
            panic!("expected business error");
        };
        assert_eq!(error.code, "ACCOUNT_COMPANIES_UNAVAILABLE");
        assert_eq!(error.kind, FailureKind::Unavailable);
    }

    /// Picker order is display name, then Company id as tie-break. An empty
    /// name is still a string choice, matching the TS consumer validation.
    #[test]
    fn choices_sort_by_name_then_id() {
        let mut choices = vec![
            choice("c-2", "Beta"),
            choice("c-1", "Beta"),
            choice("c-3", "alpha"),
            choice("c-0", ""),
        ];
        sort_choices(&mut choices);
        let ids: Vec<&str> = choices.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["c-0", "c-1", "c-2", "c-3"]);
    }

    /// Wire shape is exactly the fields the retained TS consumer reads.
    #[test]
    fn choice_serializes_id_slug_name_only() {
        let value = serde_json::to_value(choice("c-1", "Acme")).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"id": "c-1", "slug": "c-1-slug", "name": "Acme"})
        );
    }
}
