use super::{
    pool::{DatabasePool, SessionLease},
    unit_of_work::{PgTransactionError, PgWorkFuture},
};
use sqlx::{Connection, PgConnection, Postgres, Transaction};

/// Owns the Control transaction and its pool connection until the Holding
/// operation completes. The connection is marked for closure *before* BEGIN:
/// cancellation at any await, failed BEGIN/COMMIT/ROLLBACK, or guard drop can
/// therefore never return an uncertain session or its locks to the pool.
///
/// Kept private to runtime: this guard is not an identity capability and must
/// not provide a new raw-connection API to other crates.
struct OwnedControlTransaction {
    transaction: Option<Transaction<'static, Postgres>>,
}

impl OwnedControlTransaction {
    async fn begin(pool: &DatabasePool) -> Result<Self, sqlx::Error> {
        let mut connection = pool.raw().acquire().await?;
        connection.close_on_drop();
        let transaction = Transaction::begin(
            connection,
            Some(sqlx::SqlSafeStr::into_sql_str(
                "BEGIN ISOLATION LEVEL READ COMMITTED",
            )),
        )
        .await?;
        Ok(Self {
            transaction: Some(transaction),
        })
    }

    fn connection(&mut self) -> &mut PgConnection {
        self.transaction
            .as_mut()
            .expect("a live Control transaction is required")
    }

    async fn commit(mut self) -> Result<(), sqlx::Error> {
        self.transaction
            .take()
            .expect("a live Control transaction is required")
            .commit()
            .await
    }

    async fn rollback(mut self) -> Result<(), sqlx::Error> {
        self.transaction
            .take()
            .expect("a live Control transaction is required")
            .rollback()
            .await
    }
}

/// Retain Control authorization locks until an inner Holding unit of work finishes.
/// This callback is NEVER replayed: a Holding commit cannot be undone or repeated
/// because a later Control commit failed. Only the inner Holding unit retries.
/// Composition supplies read/authorization operations; Control mutations use their own UoW.
#[derive(Clone)]
pub struct PgRequestLease {
    pool: DatabasePool,
}
impl PgRequestLease {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
    pub async fn run<T: Send + 'static, E: Send + 'static, F>(
        &self,
        action: F,
    ) -> Result<T, PgTransactionError<E>>
    where
        F: for<'c> FnOnce(&'c mut PgConnection) -> PgWorkFuture<'c, T, E> + Send,
    {
        let mut lease = SessionLease::acquire(&self.pool).await?;
        let mut transaction = lease
            .connection()
            .begin_with("BEGIN ISOLATION LEVEL READ COMMITTED")
            .await?;
        let result = match action(&mut transaction).await {
            Ok(value) => {
                transaction.commit().await?;
                Ok(value)
            }
            Err(error) => {
                transaction.rollback().await?;
                Err(error)
            }
        };
        lease.dirty = false;
        result
    }
}

#[cfg(test)]
#[path = "../../../../../../tests/integration/identity_access/rust-owned-control-lease-unit.rs"]
mod tests;
