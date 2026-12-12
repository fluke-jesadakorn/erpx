//! PostgreSQL read adapter for the Billing target assignment/price slice.
use crate::application::target_assignment::TargetAssignmentRepository;
use crate::domain::target_assignment::{TargetAssignmentRow, TargetPriceRow};
use erpx_platform_shared_server::public::{BusinessError, HoldingId};
use sqlx::{PgConnection, Row};
use std::future::Future;

// Retained TS owner SQL (adapters/billing_owner_write.rs):
// `billing_rd_target_assignment` and `selected_target_price`.
const ASSIGNMENT_SQL: &str = "SELECT holding_id,effective_month,price_id,mode,\
     service_started_at::text service_started_at \
     FROM billing_target_assignments WHERE holding_id=$1 AND effective_month<=$2 \
     ORDER BY effective_month DESC LIMIT 1";
const ASSIGNED_PRICE_SQL: &str = "SELECT id,effective_month,base_monthly_satang::text base_monthly_satang,\
     included_original_bytes::text included_original_bytes,\
     storage_satang_per_gb_month::text storage_satang_per_gb_month,\
     ai_markup_percent,seat_terms_status,included_seats,\
     seat_monthly_satang::text seat_monthly_satang,storage_allowance_mode,rating_enabled \
     FROM billing_target_prices WHERE id=$1 AND effective_month<=$2";

pub struct PgTargetAssignmentRepository<'c> {
    connection: &'c mut PgConnection,
}

impl<'c> PgTargetAssignmentRepository<'c> {
    pub fn new(connection: &'c mut PgConnection) -> Self {
        Self { connection }
    }
}

impl TargetAssignmentRepository for PgTargetAssignmentRepository<'_> {
    type Error = erpx_platform_runtime_server::public::postgres::PgTransactionError<BusinessError>;

    fn assignment(
        &mut self,
        holding: &HoldingId,
        month: &str,
    ) -> impl Future<Output = Result<Option<TargetAssignmentRow>, Self::Error>> + Send {
        async move {
            let row = sqlx::query(ASSIGNMENT_SQL)
            .bind(holding.as_str())
            .bind(month)
            .fetch_optional(&mut *self.connection)
            .await?;
            row.map(|row| {
                Ok(TargetAssignmentRow {
                    holding_id: row.try_get("holding_id")?,
                    effective_month: row.try_get("effective_month")?,
                    price_id: row.try_get("price_id")?,
                    mode: row.try_get("mode")?,
                    service_started_at: row.try_get("service_started_at")?,
                })
            })
            .transpose()
        }
    }

    fn assigned_price(
        &mut self,
        price_id: &str,
        month: &str,
    ) -> impl Future<Output = Result<Option<TargetPriceRow>, Self::Error>> + Send {
        async move {
            let row = sqlx::query(ASSIGNED_PRICE_SQL)
            .bind(price_id)
            .bind(month)
            .fetch_optional(&mut *self.connection)
            .await?;
            row.map(|row| {
                Ok(TargetPriceRow {
                    id: row.try_get("id")?,
                    effective_month: row.try_get("effective_month")?,
                    base_monthly_satang: row.try_get("base_monthly_satang")?,
                    included_original_bytes: row.try_get("included_original_bytes")?,
                    storage_satang_per_gb_month: row.try_get("storage_satang_per_gb_month")?,
                    ai_markup_percent: row.try_get("ai_markup_percent")?,
                    seat_terms_status: row.try_get("seat_terms_status")?,
                    included_seats: row.try_get("included_seats")?,
                    seat_monthly_satang: row.try_get("seat_monthly_satang")?,
                    storage_allowance_mode: row.try_get("storage_allowance_mode")?,
                    rating_enabled: row.try_get("rating_enabled")?,
                })
            })
            .transpose()
        }
    }
}

pub async fn read_target_assignment(
    connection: &mut PgConnection,
    holding: &HoldingId,
    month: &str,
) -> Result<
    crate::domain::target_assignment::TargetAssignmentRead,
    erpx_platform_runtime_server::public::postgres::PgTransactionError<BusinessError>,
> {
    crate::application::target_assignment::read_target_assignment(
        &mut PgTargetAssignmentRepository::new(connection),
        holding,
        month,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_assignment_sql_matches_ts_billing_rd_target_assignment() {
        // TS: SELECT * FROM billing_target_assignments WHERE holding_id=$1
        // AND effective_month<=$2 ORDER BY effective_month DESC LIMIT 1.
        assert!(ASSIGNMENT_SQL.contains("FROM billing_target_assignments"));
        assert!(ASSIGNMENT_SQL.contains("WHERE holding_id=$1 AND effective_month<=$2"));
        assert!(ASSIGNMENT_SQL.contains("ORDER BY effective_month DESC LIMIT 1"));
        // TS pg returns BIGINT as string; the ::text cast keeps the Rust
        // row field the same String the TS AssignmentRow carries.
        assert!(ASSIGNMENT_SQL.contains("service_started_at::text service_started_at"));
    }

    #[test]
    fn target_assignment_price_sql_matches_ts_selected_target_price() {
        // TS: SELECT * FROM billing_target_prices WHERE id=$1 AND
        // effective_month<=$2 (rows[0]; id is the primary key).
        assert!(ASSIGNED_PRICE_SQL.contains("FROM billing_target_prices"));
        assert!(ASSIGNED_PRICE_SQL.contains("WHERE id=$1 AND effective_month<=$2"));
        assert!(!ASSIGNED_PRICE_SQL.contains("ORDER BY"));
        for column in [
            "base_monthly_satang::text base_monthly_satang",
            "included_original_bytes::text included_original_bytes",
            "storage_satang_per_gb_month::text storage_satang_per_gb_month",
            "seat_monthly_satang::text seat_monthly_satang",
        ] {
            assert!(ASSIGNED_PRICE_SQL.contains(column), "{column}");
        }
    }

    #[test]
    fn target_assignment_sql_selects_every_mapped_column() {
        for column in ["holding_id", "effective_month", "price_id", "mode"] {
            assert!(ASSIGNMENT_SQL.contains(column), "{column}");
        }
        for column in [
            "id",
            "ai_markup_percent",
            "seat_terms_status",
            "included_seats",
            "storage_allowance_mode",
            "rating_enabled",
        ] {
            assert!(ASSIGNED_PRICE_SQL.contains(column), "{column}");
        }
    }

    #[test]
    fn target_assignment_sql_binds_key_then_month() {
        for sql in [ASSIGNMENT_SQL, ASSIGNED_PRICE_SQL] {
            let first = sql.find("$1").expect("$1 bind");
            let second = sql.find("$2").expect("$2 bind");
            assert!(first < second, "{sql}");
        }
    }
}
