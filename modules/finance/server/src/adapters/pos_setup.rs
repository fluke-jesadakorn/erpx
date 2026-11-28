//! Finance-owned validation of POS accounting setup on the caller transaction.
use erpx_platform_shared_server::public::CompanyId;
use sqlx::PgConnection;
use std::collections::BTreeSet;

pub async fn validate_pos_setup_accounts(
    connection: &mut PgConnection,
    company: &CompanyId,
    chart: &str,
    currency: &str,
    account_ids: &[String],
) -> Result<bool, sqlx::Error> {
    let chart_currency: Option<String> = sqlx::query_scalar(
        "SELECT base_currency FROM finance_charts WHERE id=$1 AND company_id=$2 AND status='active' FOR SHARE",
    )
    .bind(chart)
    .bind(company.as_str())
    .fetch_optional(&mut *connection)
    .await?;
    if chart_currency.as_deref() != Some(currency) || account_ids.is_empty() {
        return Ok(false);
    }
    let accounts: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM finance_accounts WHERE company_id=$1 AND chart_id=$2 AND status='active' AND id=ANY($3) AND (currency IS NULL OR currency=$4) ORDER BY id FOR SHARE",
    )
    .bind(company.as_str())
    .bind(chart)
    .bind(account_ids)
    .bind(currency)
    .fetch_all(connection)
    .await?;
    Ok(accounts.into_iter().collect::<BTreeSet<_>>() == account_ids.iter().cloned().collect())
}
