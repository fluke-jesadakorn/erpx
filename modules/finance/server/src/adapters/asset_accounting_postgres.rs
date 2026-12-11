//! Postgres `AssetAccountingPorts` for the Finance asset accounting unit.
//!
//! The composition owner builds one instance per command (or per request)
//! from the Holding `PgPool`; [`PgAssetAccountingPorts::transaction`] opens
//! the serializable owner unit here, and every port below runs on that same
//! connection. Nested `transaction` calls (the disposal flows open one
//! inside the backend's unit) run directly via a task-local, mirroring the
//! TS `providedOwned` branch. Commits reuse the admitted `collab_asset_*`
//! owner-write plans from `finance-assets.ts` through
//! [`PgFinanceOwnerWriteRepository`], so DML, the `command_receipts`
//! idempotency ledger, audit and outbox share the caller's unit;
//! [`PgAssetAccountingPorts::replay`] reads that same ledger back.
//!
//! Cross-owner preparation fails closed until composition injects the real
//! port: Identity authorization (`require`), journal planning
//! (`prepare_journal`, which must also persist the journal through
//! `PgJournalStore` on the unit connection), Money snapshots
//! (`prepare_money`), reviewed book-policy disposals
//! (`prepare_policy_disposal`) and the Workflow reviewed-decision effect
//! (`commit_activate`/`commit_disposal`). The session authority and the
//! posting-setup (configuration) prerequisite are likewise traits with
//! fail-closed defaults: [`FailClosedAssetSessionAuthority`] and
//! [`FailClosedAssetConfigurationPrerequisite`].
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgPool, Row, pool::PoolConnection};

use super::asset_accounting_backend::unavailable;
use super::finance_owner_write_postgres::PgFinanceOwnerWriteRepository;
use crate::application::assets_accounting::{
    AssetAccountIds, AssetAccountingActor, AssetAccountingAuthorityPort, AssetAccountingPorts,
    AssetPermission, AssetPortFuture, AssetPostingPrerequisitePort, AssetWork, CommitActivate,
    CommitCancel, CommitCreate, CommitDepreciation, CommitDisposal, CommitEdit,
    CommitPrepareDisposal, DepreciationHistoryRow, DisposalAction, JournalPreparationInput,
    MoneySnapshotInput, PolicyDisposalStatus, PreparedJournal,
};
use crate::application::finance_owner_write::execute_command;
use crate::domain::assets_accounting::{
    Asset, AssetAccount, AssetDisposalInput, AssetPolicyDisposal, AssetPolicyDisposalInput,
    Disposal, DisposalAccount, changed,
};
use crate::domain::assets_posting_setup::AssetPostingSetupRequest;

tokio::task_local! {
    static INSIDE_ASSET_UNIT: ();
}

fn conflict() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "IDEMPOTENCY_CONFLICT",
        "This command key belongs to a different request.",
    )
}

/// Receipt fingerprint: sha256 of `{key,operation,recordId,input}` JSON,
/// identical to the in-memory ports and to the `request_hash` written by
/// the owner-write receipt ledger.
pub(crate) fn preflight_hash(key: &str, operation: &str, record_id: &str, input: &Value) -> String {
    let payload = json!({
        "key": key,
        "operation": operation,
        "recordId": record_id,
        "input": input,
    })
    .to_string();
    let mut hasher = Sha256::new();
    hasher.update(payload.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Pure replay decision over a stored receipt row.
pub(crate) fn replay_decision(
    stored_hash: Option<String>,
    stored_result: Option<Value>,
    expected_hash: &str,
) -> Result<Option<Value>, BusinessError> {
    match (stored_hash, stored_result) {
        (None, _) => Ok(None),
        (Some(hash), Some(result)) if hash == expected_hash => Ok(Some(result)),
        _ => Err(conflict()),
    }
}

fn event_values(
    key: &str,
    asset_id: &str,
    company_id: &str,
    event_type: &str,
    asset_version: i64,
    payload: Value,
    user_id: &str,
    now: i64,
) -> Vec<Value> {
    vec![
        json!(format!("asset-event-{key}")),
        json!(asset_id),
        json!(company_id),
        json!(event_type),
        json!(asset_version),
        json!(key),
        json!(payload.to_string()),
        json!(user_id),
        json!(now),
    ]
}

fn input_json<T: serde::Serialize>(input: &T) -> Value {
    serde_json::to_value(input).unwrap_or(Value::Null)
}

/// `collab_asset_create` positional values (24), mirroring `finance-assets.ts`.
pub(crate) fn create_plan(facts: &CommitCreate) -> Vec<Value> {
    let mut values = vec![
        json!(facts.id),
        json!(facts.actor.company_id),
        json!(facts.input.asset_number),
        json!(facts.input.name),
        json!(facts.input.account_id),
        json!(facts.input.depreciation_account_id),
        json!(facts.input.depreciation_expense_account_id),
        json!(facts.input.currency),
        json!(facts.cost_minor),
        json!(facts.residual_minor),
        json!(facts.input.useful_life_months),
        json!(facts.input.in_service_date),
        json!(facts.actor.user_id),
        json!(facts.now),
        json!(facts.now),
    ];
    values.extend(event_values(
        &facts.key,
        &facts.id,
        &facts.actor.company_id,
        "created",
        1,
        input_json(&facts.input),
        &facts.actor.user_id,
        facts.now,
    ));
    values
}

/// `collab_asset_edit` positional values (22).
pub(crate) fn edit_plan(facts: &CommitEdit) -> Vec<Value> {
    let input = facts.input.asset_input();
    let mut values = vec![
        json!(input.asset_number),
        json!(input.name),
        json!(input.account_id),
        json!(input.depreciation_account_id),
        json!(input.depreciation_expense_account_id),
        json!(input.currency),
        json!(facts.cost_minor),
        json!(facts.residual_minor),
        json!(input.useful_life_months),
        json!(input.in_service_date),
        json!(facts.next),
        json!(facts.now),
        json!(facts.id),
    ];
    values.extend(event_values(
        &facts.key,
        &facts.id,
        &facts.actor.company_id,
        "edited",
        facts.next,
        input_json(&facts.input),
        &facts.actor.user_id,
        facts.now,
    ));
    values
}

/// `collab_asset_cancel` positional values (12).
pub(crate) fn cancel_plan(facts: &CommitCancel) -> Vec<Value> {
    let version = facts
        .result
        .get("version")
        .and_then(Value::as_i64)
        .unwrap_or(facts.asset.version + 1);
    let mut values = vec![json!(version), json!(facts.now), json!(facts.id)];
    values.extend(event_values(
        &facts.key,
        &facts.id,
        &facts.actor.company_id,
        "cancelled",
        version,
        input_json(&facts.input),
        &facts.actor.user_id,
        facts.now,
    ));
    values
}

/// `collab_asset_activate` positional values (14).
pub(crate) fn activate_plan(facts: &CommitActivate) -> Vec<Value> {
    let mut payload = input_json(&facts.input);
    if let Some(object) = payload.as_object_mut() {
        object.insert("journalId".to_owned(), json!(facts.journal_id));
    }
    let mut values = vec![
        json!(facts.journal_id),
        json!(facts.actor.user_id),
        json!(facts.next),
        json!(facts.now),
        json!(facts.id),
    ];
    values.extend(event_values(
        &facts.key,
        &facts.id,
        &facts.actor.company_id,
        "activated",
        facts.next,
        payload,
        &facts.actor.user_id,
        facts.now,
    ));
    values
}

/// `collab_asset_depreciate` positional values (25).
pub(crate) fn depreciation_plan(facts: &CommitDepreciation) -> Vec<Value> {
    let mut payload = input_json(&facts.input);
    if let Some(object) = payload.as_object_mut() {
        object.insert("amountMinor".to_owned(), json!(facts.amount_minor));
        object.insert("journalId".to_owned(), json!(facts.journal_id));
    }
    let company = facts.actor.company_id.clone();
    let mut values = vec![
        json!(format!("asset-depreciation-{}", facts.key)),
        json!(facts.id),
        json!(company),
        json!(facts.input.entry_date[..7].to_owned()),
        json!(facts.index + 1),
        json!(facts.input.period_id),
        json!(facts.input.entry_date),
        json!(facts.amount_minor),
        json!(facts.journal_id),
        json!(facts.next),
        json!(facts.key),
        json!(facts.now),
        json!(facts.target_minor),
        json!(facts.next),
        json!(facts.now),
        json!(facts.id),
    ];
    values.extend(event_values(
        &facts.key,
        &facts.id,
        &facts.actor.company_id,
        "depreciated",
        facts.next,
        payload,
        &facts.actor.user_id,
        facts.now,
    ));
    values
}

/// `collab_asset_disposal_prepare` positional values (24).
pub(crate) fn disposal_prepare_plan(facts: &CommitPrepareDisposal) -> Vec<Value> {
    let mut payload = input_json(&facts.input);
    if let Some(object) = payload.as_object_mut() {
        object.insert("disposalId".to_owned(), json!(facts.disposal_id));
    }
    let mut values = vec![
        json!(facts.disposal_id),
        json!(facts.id),
        json!(facts.actor.company_id),
        json!(facts.asset.version),
        json!(facts.input.period_id),
        json!(facts.input.entry_date),
        json!(facts.proceeds_minor),
        json!(facts.input.proceeds_account_id),
        json!(facts.input.gain_account_id),
        json!(facts.input.loss_account_id),
        json!(facts.input.evidence_ref),
        json!(facts.actor.user_id),
        json!(facts.now),
        json!(facts.now),
        json!(facts.policy.hash),
    ];
    values.extend(event_values(
        &facts.key,
        &facts.id,
        &facts.actor.company_id,
        "disposal_prepared",
        facts.asset.version,
        payload,
        &facts.actor.user_id,
        facts.now,
    ));
    values
}

/// `collab_asset_disposal_decide` positional values (17). The retire
/// statement is part of the admitted plan for both actions, exactly as in
/// `finance-assets.ts`; the disposal status/journal carry the decision.
pub(crate) fn disposal_decide_plan(facts: &CommitDisposal) -> Vec<Value> {
    let status = if facts.action == DisposalAction::Post {
        "posted"
    } else {
        "cancelled"
    };
    let version = facts
        .result
        .get("version")
        .and_then(Value::as_i64)
        .unwrap_or(facts.disposal.version + 1);
    let asset_version = facts
        .result
        .get("assetVersion")
        .and_then(Value::as_i64)
        .unwrap_or(facts.asset.version + i64::from(status == "posted"));
    let mut payload = input_json(&facts.input);
    if let Some(object) = payload.as_object_mut() {
        object.insert("disposalId".to_owned(), json!(facts.id));
        object.insert("journalId".to_owned(), json!(facts.journal_id));
        object.insert(
            "secondaryJournalIds".to_owned(),
            json!(facts.secondary_journal_ids),
        );
    }
    let mut values = vec![
        json!(facts.now),
        json!(facts.asset.id),
        json!(status),
        json!(facts.journal_id),
        json!(facts.actor.user_id),
        json!(version),
        json!(facts.now),
        json!(facts.id),
    ];
    values.extend(event_values(
        &facts.key,
        &facts.asset.id,
        &facts.actor.company_id,
        if facts.action == DisposalAction::Post {
            "disposed"
        } else {
            "disposal_cancelled"
        },
        asset_version,
        payload,
        &facts.actor.user_id,
        facts.now,
    ));
    values
}

/// Identity authorization for `require`. Cross-owner: composition injects
/// the Identity-backed port. The default (no port injected) fails closed.
pub trait AssetAuthorizationPort: Send + Sync {
    fn require(
        &self,
        actor: &AssetAccountingActor,
        permission: AssetPermission,
    ) -> Result<AssetAccountingActor, BusinessError>;
}

/// Journal planning + persistence on the unit connection. Cross-owner:
/// composition binds the Finance journal planner (`PgJournalStore`).
pub trait AssetJournalPort: Send + Sync {
    fn prepare<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a AssetAccountingActor,
        input: &'a JournalPreparationInput,
        key: &'a str,
    ) -> AssetPortFuture<'a, PreparedJournal>;
}

/// Money snapshot preparation + persistence on the unit connection.
pub trait AssetMoneyPort: Send + Sync {
    fn prepare<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a AssetAccountingActor,
        input: &'a MoneySnapshotInput,
    ) -> AssetPortFuture<'a, ()>;
}

/// Reviewed book-policy disposal preparation on the unit connection.
pub trait AssetPolicyDisposalPort: Send + Sync {
    fn prepare<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a AssetAccountingActor,
        asset_id: &'a str,
        input: &'a AssetPolicyDisposalInput,
        key: &'a str,
        status: PolicyDisposalStatus,
    ) -> AssetPortFuture<'a, AssetPolicyDisposal>;
}

/// Workflow reviewed-decision effect (`appendReviewedDecision` in TS).
pub trait AssetDecisionPort: Send + Sync {
    fn record<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a AssetAccountingActor,
        decision_id: &'a str,
        key: &'a str,
        record_id: &'a str,
        action: &'a str,
        reviewed_version: i64,
        decision_hash: &'a str,
        now: i64,
    ) -> AssetPortFuture<'a, ()>;
}

/// Fail-closed session authority: no verified Identity session port is
/// wired, so no actor is ever minted.
pub struct FailClosedAssetSessionAuthority;

impl AssetAccountingAuthorityPort for FailClosedAssetSessionAuthority {
    fn actor<'a>(
        &'a self,
        _company: &'a str,
        _headers: &'a erpx_platform_runtime_server::public::http_support::HeaderMap,
    ) -> AssetPortFuture<'a, AssetAccountingActor> {
        Box::pin(async move { Err(unavailable()) })
    }
}

/// Fail-closed configuration prerequisites: chart/account/period/rate
/// setup persistence belongs to the configuration owner unit.
pub struct FailClosedAssetConfigurationPrerequisite;

impl AssetPostingPrerequisitePort for FailClosedAssetConfigurationPrerequisite {
    fn confirm<'a>(
        &'a self,
        _actor: &'a AssetAccountingActor,
        _request: &'a AssetPostingSetupRequest,
        _key: &'a str,
    ) -> AssetPortFuture<'a, Value> {
        Box::pin(async move { Err(unavailable()) })
    }
}

/// Optional cross-owner ports. Every `None` fails its operation closed.
#[derive(Default)]
pub struct PgAssetAccountingPortsOptions {
    pub authorization: Option<Arc<dyn AssetAuthorizationPort>>,
    pub journal: Option<Arc<dyn AssetJournalPort>>,
    pub money: Option<Arc<dyn AssetMoneyPort>>,
    pub policy: Option<Arc<dyn AssetPolicyDisposalPort>>,
    pub decision: Option<Arc<dyn AssetDecisionPort>>,
    /// Fixed clock for tests; wall-clock milliseconds otherwise.
    pub fixed_now: Option<i64>,
}

/// Postgres ports over one Holding pool. One instance serves one command
/// unit at a time (the unit gate serializes outer transactions);
/// composition should still build a fresh instance per command.
pub struct PgAssetAccountingPorts {
    pool: Option<PgPool>,
    options: PgAssetAccountingPortsOptions,
    slot: Arc<tokio::sync::Mutex<Option<PoolConnection<sqlx::Postgres>>>>,
    gate: Arc<tokio::sync::Mutex<()>>,
    id_counter: AtomicI64,
}

impl PgAssetAccountingPorts {
    pub fn new(pool: PgPool, options: PgAssetAccountingPortsOptions) -> Self {
        Self {
            pool: Some(pool),
            options,
            slot: Arc::new(tokio::sync::Mutex::new(None)),
            gate: Arc::new(tokio::sync::Mutex::new(())),
            id_counter: AtomicI64::new(0),
        }
    }

    /// No pool and no cross-owner ports: every operation fails closed.
    pub fn fail_closed() -> Self {
        Self {
            pool: None,
            options: PgAssetAccountingPortsOptions::default(),
            slot: Arc::new(tokio::sync::Mutex::new(None)),
            gate: Arc::new(tokio::sync::Mutex::new(())),
            id_counter: AtomicI64::new(0),
        }
    }

    async fn connection_ready(&self) -> Result<(), BusinessError> {
        let mut slot = self.slot.lock().await;
        let Some(connection) = slot.as_mut() else {
            return Err(unavailable());
        };
        if !connection.is_in_transaction() {
            return Err(unavailable());
        }
        let isolation: String = sqlx::query_scalar("SHOW transaction_isolation")
            .fetch_one(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
        if isolation != "serializable" {
            return Err(unavailable());
        }
        Ok(())
    }

    /// Row-version guard realized on the unit connection (the TS
    /// `assetGuards` lock + version assertion): the row is locked
    /// `FOR UPDATE` and its version must still equal the prepared fact.
    async fn guard_asset(
        connection: &mut PgConnection,
        actor: &AssetAccountingActor,
        asset: &Asset,
    ) -> Result<(), BusinessError> {
        let current: Option<i64> = sqlx::query_scalar(
            "SELECT version FROM finance_assets WHERE id=$1 AND company_id=$2 FOR UPDATE",
        )
        .bind(&asset.id)
        .bind(&actor.company_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(|_| unavailable())?;
        match current {
            Some(version) if version == asset.version => Ok(()),
            _ => Err(changed()),
        }
    }

    async fn guard_disposal(
        connection: &mut PgConnection,
        actor: &AssetAccountingActor,
        disposal: &Disposal,
    ) -> Result<(), BusinessError> {
        let current: Option<i64> = sqlx::query_scalar(
            "SELECT version FROM finance_asset_disposals WHERE id=$1 AND company_id=$2 FOR UPDATE",
        )
        .bind(&disposal.id)
        .bind(&actor.company_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(|_| unavailable())?;
        match current {
            Some(version) if version == disposal.version => Ok(()),
            _ => Err(changed()),
        }
    }

    /// Run one admitted `collab_asset_*` plan plus its receipt envelope on
    /// the slot connection. This locks the slot briefly per commit.
    #[allow(clippy::too_many_arguments)]
    async fn execute_plan(
        &self,
        kind: &'static str,
        values: Vec<Value>,
        key: &str,
        now: i64,
        actor: &AssetAccountingActor,
        operation: &str,
        record_id: &str,
        input: &Value,
        result: Value,
    ) -> Result<Value, BusinessError> {
        let company = CompanyId::new(actor.company_id.clone()).map_err(|_| unavailable())?;
        let mut slot = self.slot.lock().await;
        let Some(connection) = slot.as_mut() else {
            return Err(unavailable());
        };
        let mut repository = PgFinanceOwnerWriteRepository::new(&mut **connection, company);
        let envelope = repository.envelope_mut();
        envelope.operation = Some(operation.to_owned());
        envelope.record_id = Some(record_id.to_owned());
        envelope.request_hash = Some(preflight_hash(key, operation, record_id, input));
        envelope.result = Some(result.clone());
        envelope.authority = Some(json!({
            "companyId": actor.company_id,
            "userId": actor.user_id,
        }));
        execute_command(kind, values, key, now, &mut repository).await?;
        Ok(result)
    }

    async fn record_decision(
        &self,
        actor: &AssetAccountingActor,
        decision_id: &str,
        key: &str,
        record_id: &str,
        action: &str,
        reviewed_version: i64,
        decision_hash: &str,
        now: i64,
    ) -> Result<(), BusinessError> {
        let Some(port) = &self.options.decision else {
            return Err(unavailable());
        };
        let mut slot = self.slot.lock().await;
        let Some(connection) = slot.as_mut() else {
            return Err(unavailable());
        };
        port.record(
            &mut **connection,
            actor,
            decision_id,
            key,
            record_id,
            action,
            reviewed_version,
            decision_hash,
            now,
        )
        .await
    }
}

impl AssetAccountingPorts for PgAssetAccountingPorts {
    fn require(
        &self,
        actor: &AssetAccountingActor,
        permission: AssetPermission,
    ) -> Result<AssetAccountingActor, BusinessError> {
        match &self.options.authorization {
            Some(port) => port.require(actor, permission),
            None => Err(unavailable()),
        }
    }

    fn ready<'a>(&'a self, _actor: &'a AssetAccountingActor) -> AssetPortFuture<'a, ()> {
        Box::pin(async move { self.connection_ready().await })
    }

    fn transaction<'a>(
        &'a self,
        _actor: &'a AssetAccountingActor,
        work: AssetWork<'a>,
    ) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            if INSIDE_ASSET_UNIT.try_with(|| ()).is_ok() {
                return work().await;
            }
            let Some(pool) = &self.pool else {
                return Err(unavailable());
            };
            let _gate = self.gate.lock().await;
            let mut connection = pool.acquire().await.map_err(|_| unavailable())?;
            sqlx::query("BEGIN ISOLATION LEVEL SERIALIZABLE")
                .execute(&mut *connection)
                .await
                .map_err(|_| unavailable())?;
            {
                let mut slot = self.slot.lock().await;
                *slot = Some(connection);
            }
            let outcome = INSIDE_ASSET_UNIT.scope((), work()).await;
            let mut slot = self.slot.lock().await;
            if let Some(mut connection) = slot.take() {
                match &outcome {
                    Ok(_) => {
                        let _ = sqlx::query("COMMIT").execute(&mut *connection).await;
                    }
                    Err(_) => {
                        let _ = sqlx::query("ROLLBACK").execute(&mut *connection).await;
                    }
                }
            }
            outcome
        })
    }

    fn now(&self) -> i64 {
        match self.options.fixed_now {
            Some(now) => now,
            None => SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0),
        }
    }

    fn new_id(&self) -> String {
        let next = self.id_counter.fetch_add(1, Ordering::SeqCst) + 1;
        format!("00000000-0000-4000-8000-{next:012}")
    }

    fn replay<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        key: &'a str,
        operation: &'a str,
        record_id: &'a str,
        input: &'a Value,
    ) -> AssetPortFuture<'a, Option<Value>> {
        Box::pin(async move {
            let expected = preflight_hash(key, operation, record_id, input);
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            let row: Option<(String, Value)> = sqlx::query_as(
                "SELECT request_hash, result_json FROM command_receipts \
                 WHERE command_id=$1 AND operation=$2 AND record_id=$3",
            )
            .bind(key)
            .bind(operation)
            .bind(record_id)
            .fetch_optional(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
            let _ = actor;
            match row {
                None => Ok(None),
                Some((hash, result)) => replay_decision(Some(hash), Some(result), &expected),
            }
        })
    }

    fn asset<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        id: &'a str,
    ) -> AssetPortFuture<'a, Option<Asset>> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            let row: Option<Value> = sqlx::query_scalar(
                "SELECT to_jsonb(a) FROM finance_assets a WHERE id=$1 AND company_id=$2",
            )
            .bind(id)
            .bind(&actor.company_id)
            .fetch_optional(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
            row.map(|value| serde_json::from_value(value).map_err(|_| unavailable()))
                .transpose()
        })
    }

    fn account_rows<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        ids: &'a AssetAccountIds,
    ) -> AssetPortFuture<'a, Vec<AssetAccount>> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            let rows = sqlx::query(
                "SELECT id,chart_id,category FROM finance_accounts \
                 WHERE company_id=$1 AND status='active' AND id IN ($2,$3,$4)",
            )
            .bind(&actor.company_id)
            .bind(&ids.cost)
            .bind(&ids.accumulated)
            .bind(&ids.expense)
            .fetch_all(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
            rows.iter()
                .map(|row| {
                    Ok(AssetAccount {
                        id: row.try_get("id").map_err(|_| unavailable())?,
                        chart_id: row.try_get("chart_id").map_err(|_| unavailable())?,
                        category: row.try_get("category").map_err(|_| unavailable())?,
                    })
                })
                .collect::<Result<Vec<_>, BusinessError>>()
        })
    }

    fn secondary_chart<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        chart_id: &'a str,
    ) -> AssetPortFuture<'a, bool> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM finance_book_rules \
                 WHERE company_id=$1 AND secondary_chart_id=$2 AND status='approved')",
            )
            .bind(&actor.company_id)
            .bind(chart_id)
            .fetch_one(&mut **connection)
            .await
            .map_err(|_| unavailable())
        })
    }

    fn reviewed_policy<'a>(
        &'a self,
        _actor: &'a AssetAccountingActor,
        asset_id: &'a str,
    ) -> AssetPortFuture<'a, bool> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM finance_asset_policy_editions \
                 WHERE asset_id=$1 AND status IN ('active','superseded'))",
            )
            .bind(asset_id)
            .fetch_one(&mut **connection)
            .await
            .map_err(|_| unavailable())
        })
    }

    fn pending_disposal<'a>(
        &'a self,
        _actor: &'a AssetAccountingActor,
        asset_id: &'a str,
    ) -> AssetPortFuture<'a, bool> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM finance_asset_disposals \
                 WHERE asset_id=$1 AND status='draft')",
            )
            .bind(asset_id)
            .fetch_one(&mut **connection)
            .await
            .map_err(|_| unavailable())
        })
    }

    fn depreciation_history<'a>(
        &'a self,
        _actor: &'a AssetAccountingActor,
        asset_id: &'a str,
    ) -> AssetPortFuture<'a, Vec<DepreciationHistoryRow>> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            let rows = sqlx::query(
                "SELECT ordinal,amount_minor FROM finance_asset_depreciations \
                 WHERE asset_id=$1 ORDER BY ordinal",
            )
            .bind(asset_id)
            .fetch_all(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
            rows.iter()
                .map(|row| {
                    Ok(DepreciationHistoryRow {
                        ordinal: row.try_get("ordinal").map_err(|_| unavailable())?,
                        amount_minor: row
                            .try_get("amount_minor")
                            .map_err(|_| unavailable())?,
                    })
                })
                .collect::<Result<Vec<_>, BusinessError>>()
        })
    }

    fn latest_depreciation<'a>(
        &'a self,
        _actor: &'a AssetAccountingActor,
        asset_id: &'a str,
    ) -> AssetPortFuture<'a, Option<String>> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            sqlx::query_scalar::<_, Option<String>>(
                "SELECT MAX(entry_date)::text FROM finance_asset_depreciations WHERE asset_id=$1",
            )
            .bind(asset_id)
            .fetch_one(&mut **connection)
            .await
            .map_err(|_| unavailable())
        })
    }

    fn disposal_accounts<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        chart_id: &'a str,
        input: &'a AssetDisposalInput,
    ) -> AssetPortFuture<'a, Vec<DisposalAccount>> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            let rows = sqlx::query(
                "SELECT id,category FROM finance_accounts \
                 WHERE company_id=$1 AND chart_id=$2 AND status='active' AND id IN ($3,$4,$5)",
            )
            .bind(&actor.company_id)
            .bind(chart_id)
            .bind(&input.proceeds_account_id)
            .bind(&input.gain_account_id)
            .bind(&input.loss_account_id)
            .fetch_all(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
            rows.iter()
                .map(|row| {
                    Ok(DisposalAccount {
                        id: row.try_get("id").map_err(|_| unavailable())?,
                        category: row.try_get("category").map_err(|_| unavailable())?,
                    })
                })
                .collect::<Result<Vec<_>, BusinessError>>()
        })
    }

    fn disposal<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        id: &'a str,
    ) -> AssetPortFuture<'a, Option<Disposal>> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            let row: Option<Value> = sqlx::query_scalar(
                "SELECT to_jsonb(d) FROM finance_asset_disposals d WHERE id=$1 AND company_id=$2",
            )
            .bind(id)
            .bind(&actor.company_id)
            .fetch_optional(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
            row.map(|value| serde_json::from_value(value).map_err(|_| unavailable()))
                .transpose()
        })
    }

    fn retained_policy_hash<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        disposal_id: &'a str,
    ) -> AssetPortFuture<'a, Option<String>> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            let row: Option<Option<String>> = sqlx::query_scalar(
                "SELECT policy_source_hash FROM finance_asset_disposals \
                 WHERE id=$1 AND company_id=$2",
            )
            .bind(disposal_id)
            .bind(&actor.company_id)
            .fetch_optional(&mut **connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(row.flatten())
        })
    }

    fn prepare_policy_disposal<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        asset_id: &'a str,
        input: &'a AssetPolicyDisposalInput,
        key: &'a str,
        status: PolicyDisposalStatus,
    ) -> AssetPortFuture<'a, AssetPolicyDisposal> {
        Box::pin(async move {
            let Some(port) = &self.options.policy else {
                return Err(unavailable());
            };
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            port.prepare(&mut **connection, actor, asset_id, input, key, status)
                .await
        })
    }

    fn prepare_journal<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        input: &'a JournalPreparationInput,
        key: &'a str,
    ) -> AssetPortFuture<'a, PreparedJournal> {
        Box::pin(async move {
            let Some(port) = &self.options.journal else {
                return Err(unavailable());
            };
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            port.prepare(&mut **connection, actor, input, key).await
        })
    }

    fn prepare_money<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        input: &'a MoneySnapshotInput,
    ) -> AssetPortFuture<'a, ()> {
        Box::pin(async move {
            let Some(port) = &self.options.money else {
                return Err(unavailable());
            };
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            port.prepare(&mut **connection, actor, input).await
        })
    }

    fn prepare_decision<'a>(
        &'a self,
        actor: &'a AssetAccountingActor,
        disposal_id: &'a str,
        _key: &'a str,
        asset: &'a Asset,
        disposal: &'a Disposal,
    ) -> AssetPortFuture<'a, ()> {
        Box::pin(async move {
            let mut slot = self.slot.lock().await;
            let Some(connection) = slot.as_mut() else {
                return Err(unavailable());
            };
            Self::guard_asset(&mut **connection, actor, asset).await?;
            Self::guard_disposal(&mut **connection, actor, disposal).await?;
            if disposal.id != disposal_id {
                return Err(changed());
            }
            Ok(())
        })
    }

    fn commit_create<'a>(&'a self, facts: CommitCreate) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            {
                let mut slot = self.slot.lock().await;
                let Some(connection) = slot.as_mut() else {
                    return Err(unavailable());
                };
                let exists: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM finance_assets WHERE id=$1)",
                )
                .bind(&facts.id)
                .fetch_one(&mut **connection)
                .await
                .map_err(|_| unavailable())?;
                if exists {
                    return Err(changed());
                }
            }
            let input = input_json(&facts.input);
            self.execute_plan(
                "collab_asset_create",
                create_plan(&facts),
                &facts.key,
                facts.now,
                &facts.actor,
                "finance.asset.create",
                &facts.id.clone(),
                &input,
                facts.result,
            )
            .await
        })
    }

    fn commit_edit<'a>(&'a self, facts: CommitEdit) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            {
                let mut slot = self.slot.lock().await;
                let Some(connection) = slot.as_mut() else {
                    return Err(unavailable());
                };
                Self::guard_asset(&mut **connection, &facts.actor, &facts.asset).await?;
            }
            let input = input_json(&facts.input);
            self.execute_plan(
                "collab_asset_edit",
                edit_plan(&facts),
                &facts.key,
                facts.now,
                &facts.actor,
                "finance.asset.edit",
                &facts.id.clone(),
                &input,
                facts.result,
            )
            .await
        })
    }

    fn commit_cancel<'a>(&'a self, facts: CommitCancel) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            {
                let mut slot = self.slot.lock().await;
                let Some(connection) = slot.as_mut() else {
                    return Err(unavailable());
                };
                Self::guard_asset(&mut **connection, &facts.actor, &facts.asset).await?;
            }
            let input = input_json(&facts.input);
            self.execute_plan(
                "collab_asset_cancel",
                cancel_plan(&facts),
                &facts.key,
                facts.now,
                &facts.actor,
                "finance.asset.cancel",
                &facts.id.clone(),
                &input,
                facts.result,
            )
            .await
        })
    }

    fn commit_activate<'a>(&'a self, facts: CommitActivate) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            if self.options.decision.is_none() {
                return Err(unavailable());
            }
            {
                let mut slot = self.slot.lock().await;
                let Some(connection) = slot.as_mut() else {
                    return Err(unavailable());
                };
                Self::guard_asset(&mut **connection, &facts.actor, &facts.asset).await?;
            }
            self.record_decision(
                &facts.actor,
                &facts.decision_id,
                &facts.key,
                &facts.id,
                "activate",
                facts.asset.version,
                &facts.decision_hash,
                facts.now,
            )
            .await?;
            let input = input_json(&facts.input);
            self.execute_plan(
                "collab_asset_activate",
                activate_plan(&facts),
                &facts.key,
                facts.now,
                &facts.actor,
                "finance.asset.activate",
                &facts.id.clone(),
                &input,
                facts.result,
            )
            .await
        })
    }

    fn commit_depreciation<'a>(
        &'a self,
        facts: CommitDepreciation,
    ) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            {
                let mut slot = self.slot.lock().await;
                let Some(connection) = slot.as_mut() else {
                    return Err(unavailable());
                };
                Self::guard_asset(&mut **connection, &facts.actor, &facts.asset).await?;
            }
            let input = input_json(&facts.input);
            self.execute_plan(
                "collab_asset_depreciate",
                depreciation_plan(&facts),
                &facts.key,
                facts.now,
                &facts.actor,
                "finance.asset.depreciate",
                &facts.id.clone(),
                &input,
                facts.result,
            )
            .await
        })
    }

    fn commit_prepare_disposal<'a>(
        &'a self,
        facts: CommitPrepareDisposal,
    ) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            {
                let mut slot = self.slot.lock().await;
                let Some(connection) = slot.as_mut() else {
                    return Err(unavailable());
                };
                Self::guard_asset(&mut **connection, &facts.actor, &facts.asset).await?;
                let exists: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM finance_asset_disposals WHERE id=$1)",
                )
                .bind(&facts.disposal_id)
                .fetch_one(&mut **connection)
                .await
                .map_err(|_| unavailable())?;
                if exists {
                    return Err(changed());
                }
            }
            let input = input_json(&facts.input);
            self.execute_plan(
                "collab_asset_disposal_prepare",
                disposal_prepare_plan(&facts),
                &facts.key,
                facts.now,
                &facts.actor,
                "finance.asset.disposal.prepare",
                &facts.disposal_id.clone(),
                &input,
                facts.result,
            )
            .await
        })
    }

    fn commit_disposal<'a>(&'a self, facts: CommitDisposal) -> AssetPortFuture<'a, Value> {
        Box::pin(async move {
            if self.options.decision.is_none() {
                return Err(unavailable());
            }
            {
                let mut slot = self.slot.lock().await;
                let Some(connection) = slot.as_mut() else {
                    return Err(unavailable());
                };
                Self::guard_asset(&mut **connection, &facts.actor, &facts.asset).await?;
                Self::guard_disposal(&mut **connection, &facts.actor, &facts.disposal).await?;
            }
            self.record_decision(
                &facts.actor,
                &facts.decision_id,
                &facts.key,
                &facts.id,
                facts.action.as_str(),
                facts.disposal.version,
                &facts.decision_hash,
                facts.now,
            )
            .await?;
            let input = input_json(&facts.input);
            self.execute_plan(
                "collab_asset_disposal_decide",
                disposal_decide_plan(&facts),
                &facts.key,
                facts.now,
                &facts.actor,
                facts.operation,
                &facts.id.clone(),
                &input,
                facts.result,
            )
            .await
        })
    }
}


