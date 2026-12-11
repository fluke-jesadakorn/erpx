//! In-crate Postgres implementations of the count-read ports.
//!
//! Each statement is the byte-identical owner SQL retained from the
//! replaced TypeScript chain (`inventory-counts.ts` fanning out to the
//! Workflow, Commerce and Finance owner sources), with only `?`
//! numbered into sqlx placeholders and a `jsonb` transport wrapper.
//! Both ports run on the caller's connection: no transaction is opened
//! here and no predicate is accepted from a caller.

pub use crate::adapters::marked_count_authority::PgMarkedCountAuthorityPort;
use crate::adapters::native_count_reads::application::{
    CountHistoryReadPort, CountOptionsData, CountOptionsReadPort,
};
use crate::adapters::native_count_reads::domain::unavailable;
use erpx_platform_runtime_server::public::http_support::serde_json::Value;
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::BusinessError;
use sqlx::{AssertSqlSafe, PgConnection};

/// Retained Workflow kind bound by [`PgCountHistoryReadPort`].
pub const HISTORY_KIND: &str = "wf_native_inventory_audit_history";
/// Retained Commerce kind for the active-warehouse options read.
pub const WAREHOUSES_KIND: &str = "commerce_rd_warehouses_active";
/// Retained Commerce kind for the active-product options read.
pub const PRODUCTS_KIND: &str = "commerce_rd_count_active_products";
/// Retained Commerce kind for the stock options read.
pub const STOCK_KIND: &str = "commerce_rd_count_stock_options";
/// Retained Finance kind for the functional-currency options read.
pub const CURRENCY_KIND: &str = "finance_rd_count_functional_currency";

/// `wf_native_inventory_audit_history` — binds `[company_id, count_id]`.
pub const SQL_HISTORY: &str = "SELECT a.id,a.action,a.created_at,COALESCE(p.legal_name,a.actor_id) actor_name FROM audit_events a LEFT JOIN hr_people p ON p.user_id=a.actor_id AND p.company_id=? AND p.merged_into_id IS NULL WHERE a.record_id=? ORDER BY a.created_at DESC";
/// `commerce_rd_warehouses_active` — binds
/// `[company_id, branch_id, branch_id]`.
pub const SQL_WAREHOUSES_ACTIVE: &str = "SELECT id,name,branch_id FROM commerce_warehouses WHERE company_id=? AND status='active' AND (?::text IS NULL OR branch_id=?) ORDER BY name";
/// `commerce_rd_count_active_products` — binds `[company_id]`.
pub const SQL_PRODUCTS_ACTIVE: &str = "SELECT id,sku,name,unit,tracking_mode FROM commerce_products WHERE company_id=? AND status='active' ORDER BY sku";
/// `commerce_rd_count_stock_options` — binds
/// `[company_id, branch_id, branch_id]`.
pub const SQL_STOCK_OPTIONS: &str = r#"SELECT s.* FROM (SELECT "warehouse_id","product_id","quantity_milli","value_minor","version" FROM commerce_stock) s JOIN commerce_warehouses w ON w.id=s.warehouse_id WHERE w.company_id=? AND (?::text IS NULL OR w.branch_id=?)"#;
/// `finance_rd_count_functional_currency` — binds `[company_id]`;
/// the retained chain reads `settings?.currency ?? ""`.
pub const SQL_FUNCTIONAL_CURRENCY: &str = "SELECT c.base_currency currency FROM commerce_settings s JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id WHERE s.company_id=?";

type TxResult<T> = Result<T, PgTransactionError<BusinessError>>;

/// Number the retained `?` placeholders in bind order.
fn numbered(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 16);
    let mut index = 0usize;
    for ch in sql.chars() {
        if ch == '?' {
            index += 1;
            out.push('$');
            out.push_str(&index.to_string());
        } else {
            out.push(ch);
        }
    }
    out
}

fn rows_statement(inner_sql: &str, alias: &str) -> String {
    format!(
        "SELECT COALESCE(jsonb_agg(to_jsonb({alias})),'[]'::jsonb)::text \
         FROM ({inner_sql}) {alias}"
    )
}

/// Numbered history statement wrapped for a `Vec<Value>` transport.
pub fn history_statement() -> String {
    rows_statement(&numbered(SQL_HISTORY), "__count_history")
}

/// Numbered active-warehouses statement wrapped for `Vec<Value>`.
pub fn warehouses_statement() -> String {
    rows_statement(&numbered(SQL_WAREHOUSES_ACTIVE), "__count_warehouses")
}

/// Numbered active-products statement wrapped for `Vec<Value>`.
pub fn products_statement() -> String {
    rows_statement(&numbered(SQL_PRODUCTS_ACTIVE), "__count_products")
}

/// Numbered stock-options statement wrapped for `Vec<Value>`.
pub fn stock_statement() -> String {
    rows_statement(&numbered(SQL_STOCK_OPTIONS), "__count_stock")
}

/// Numbered functional-currency statement wrapped for one row.
pub fn currency_statement() -> String {
    format!(
        "SELECT to_jsonb(__count_currency)::text FROM ({}) __count_currency",
        numbered(SQL_FUNCTIONAL_CURRENCY)
    )
}

async fn rows(
    connection: &mut PgConnection,
    sql: &str,
    binds: &[Option<String>],
) -> TxResult<Vec<Value>> {
    let mut query = sqlx::query_scalar::<_, String>(AssertSqlSafe(sql));
    for bind in binds {
        query = match bind {
            Some(text) => query.bind(text.clone()),
            None => query.bind(Option::<String>::None),
        };
    }
    let text: String = query
        .fetch_one(&mut *connection)
        .await
        .map_err(|_| PgTransactionError::Business(unavailable()))?;
    serde_json::from_str(&text).map_err(|_| PgTransactionError::Business(unavailable()))
}

/// Retained `settings?.currency ?? ""` projection.
fn currency_of(row: Option<Value>) -> String {
    match row.and_then(|value| value.get("currency").cloned()) {
        Some(Value::String(text)) => text,
        _ => String::new(),
    }
}

/// In-crate Workflow audit-history reader bound by composition
/// (`wf_native_inventory_audit_history`, binds `[company, count]`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PgCountHistoryReadPort;

impl PgCountHistoryReadPort {
    pub fn new() -> Self {
        Self
    }
}

impl CountHistoryReadPort for PgCountHistoryReadPort {
    fn count_history<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        company: &'a str,
        count_id: &'a str,
    ) -> PgWorkFuture<'a, Vec<Value>, BusinessError> {
        Box::pin(async move {
            let binds = [Some(company.to_owned()), Some(count_id.to_owned())];
            let sql = history_statement();
            rows(connection, &sql, &binds).await
        })
    }
}

/// In-crate Commerce/Finance options reader bound by composition:
/// active warehouses `[company, branch, branch]`, active products
/// `[company]`, stock options `[company, branch, branch]` and the
/// functional currency `[company]` (`""` when absent).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PgCountOptionsReadPort;

impl PgCountOptionsReadPort {
    pub fn new() -> Self {
        Self
    }
}

impl CountOptionsReadPort for PgCountOptionsReadPort {
    fn count_options<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        company: &'a str,
        branch: Option<&'a str>,
    ) -> PgWorkFuture<'a, CountOptionsData, BusinessError> {
        Box::pin(async move {
            let branch_binds = [
                Some(company.to_owned()),
                branch.map(str::to_owned),
                branch.map(str::to_owned),
            ];
            let warehouses_sql = warehouses_statement();
            let warehouses = rows(connection, &warehouses_sql, &branch_binds).await?;
            let products_sql = products_statement();
            let products = rows(connection, &products_sql, &[Some(company.to_owned())]).await?;
            let stock_sql = stock_statement();
            let stock = rows(connection, &stock_sql, &branch_binds).await?;
            let currency_sql = currency_statement();
            let mut query =
                sqlx::query_scalar::<_, String>(AssertSqlSafe(currency_sql.as_str()));
            query = query.bind(company);
            let text: Option<String> = query
                .fetch_optional(&mut *connection)
                .await
                .map_err(|_| PgTransactionError::Business(unavailable()))?;
            let row = text
                .map(|text| serde_json::from_str(&text))
                .transpose()
                .map_err(|_| PgTransactionError::Business(unavailable()))?;
            Ok(CountOptionsData {
                warehouses,
                products,
                stock,
                currency: currency_of(row),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn hash(value: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(value.as_bytes());
        hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn owner_sql_is_the_byte_identical_retained_statement() {
        // Oracle: SHA-256 of the exact SQL text in the owner modules
        // (workflow_wave3 / native_commerce_read_sql / native_finance_read_sql).
        assert_eq!(
            hash(SQL_HISTORY),
            "074bd3b253eb331aba9ee1af75eb9b05d347e2b54389d5173ed19ca4a063fdef"
        );
        assert_eq!(
            hash(SQL_WAREHOUSES_ACTIVE),
            "09bf3a60021311c6991a79072622a1efb94b2a6be5cbde16569428252d90e57d"
        );
        assert_eq!(
            hash(SQL_PRODUCTS_ACTIVE),
            "da2b441213678fbe35457faad9bdf0d1c059b652885bb54771c1419fea8d71a2"
        );
        assert_eq!(
            hash(SQL_STOCK_OPTIONS),
            "a1c952cf741ccb6aa743defc994fcd32059ee531117338c45d4fc4d420882985"
        );
        assert_eq!(
            hash(SQL_FUNCTIONAL_CURRENCY),
            "701cc169e78d0cef2017ad3aeacf02d00cbb921097cdad5d4be4416b65c7ea97"
        );
    }

    #[test]
    fn retained_kinds_and_bind_counts_are_pinned() {
        assert_eq!(HISTORY_KIND, "wf_native_inventory_audit_history");
        assert_eq!(WAREHOUSES_KIND, "commerce_rd_warehouses_active");
        assert_eq!(PRODUCTS_KIND, "commerce_rd_count_active_products");
        assert_eq!(STOCK_KIND, "commerce_rd_count_stock_options");
        assert_eq!(CURRENCY_KIND, "finance_rd_count_functional_currency");
        // Binds: history [company, count]; warehouses/stock
        // [company, branch, branch]; products/currency [company].
        assert_eq!(SQL_HISTORY.matches('?').count(), 2);
        assert_eq!(SQL_WAREHOUSES_ACTIVE.matches('?').count(), 3);
        assert_eq!(SQL_PRODUCTS_ACTIVE.matches('?').count(), 1);
        assert_eq!(SQL_STOCK_OPTIONS.matches('?').count(), 3);
        assert_eq!(SQL_FUNCTIONAL_CURRENCY.matches('?').count(), 1);
    }

    #[test]
    fn statements_number_placeholders_in_bind_order() {
        let history = history_statement();
        assert!(history.contains("p.company_id=$1"));
        assert!(history.contains("a.record_id=$2"));
        assert!(history.contains("ORDER BY a.created_at DESC"));
        assert!(!history.contains('?'));
        assert_eq!(history.matches('$').count(), 2);

        for (sql, probe) in [
            (warehouses_statement(), "($2::text IS NULL OR branch_id=$3)"),
            (stock_statement(), "($2::text IS NULL OR w.branch_id=$3)"),
        ] {
            assert!(sql.contains("w.company_id=$1") || sql.contains("company_id=$1"), "{sql}");
            assert!(sql.contains(probe), "{sql}");
            assert!(!sql.contains('?'));
            assert_eq!(sql.matches('$').count(), 3);
        }

        let products = products_statement();
        assert!(products.contains("company_id=$1"));
        assert!(products.contains("status='active' ORDER BY sku"));
        assert_eq!(products.matches('$').count(), 1);

        let currency = currency_statement();
        assert!(currency.contains("c.base_currency currency"));
        assert!(currency.contains("s.company_id=$1"));
        assert!(currency.starts_with("SELECT to_jsonb(__count_currency)::text FROM"));
        assert_eq!(currency.matches('$').count(), 1);
    }

    #[test]
    fn currency_projection_defaults_to_empty_string() {
        assert_eq!(currency_of(None), "");
        assert_eq!(currency_of(Some(serde_json::json!({}))), "");
        assert_eq!(currency_of(Some(serde_json::json!({"currency": null}))), "");
        assert_eq!(
            currency_of(Some(serde_json::json!({"currency": "THB"}))),
            "THB"
        );
    }

    #[test]
    fn pg_ports_construct_and_satisfy_their_traits() {
        fn history_port<T: CountHistoryReadPort>() {}
        fn options_port<T: CountOptionsReadPort>() {}
        fn marked_port<T: crate::adapters::marked_count_authority::MarkedCountAuthorityPort>() {}
        history_port::<PgCountHistoryReadPort>();
        options_port::<PgCountOptionsReadPort>();
        marked_port::<PgMarkedCountAuthorityPort>();
        let marked = PgMarkedCountAuthorityPort::new();
        let _marked: &dyn crate::adapters::marked_count_authority::MarkedCountAuthorityPort =
            &marked;
        assert_eq!(
            PgMarkedCountAuthorityPort::default(),
            PgMarkedCountAuthorityPort::new()
        );
        let history = PgCountHistoryReadPort::new();
        let _history: &dyn CountHistoryReadPort = &history;
        let options = PgCountOptionsReadPort::new();
        let _options: &dyn CountOptionsReadPort = &options;
        assert_eq!(PgCountHistoryReadPort::default(), PgCountHistoryReadPort::new());
        assert_eq!(PgCountOptionsReadPort::default(), PgCountOptionsReadPort::new());
    }
}
