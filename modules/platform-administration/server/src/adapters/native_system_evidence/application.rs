//! Owner transaction ports and use case for the native system-evidence bind.
//! No SQL and no transport here. Attachment preparation and its commit belong
//! to the files owner (composition supplies them); lock/advance execute the
//! owner SQL in the Postgres adapter. The orchestration mirrors the retained
//! `createSystemEvidenceApplication`: strict input, Company scope with fresh
//! MFA, target permission, locked owner row, version CAS, prepare/commit,
//! then the owner version advance.

use crate::adapters::native_system_evidence::domain::{
    SystemEvidenceActor, SystemEvidenceInput, SystemEvidenceTarget, owner_not_found,
    require_company_with_fresh_mfa, require_permission, stale_version,
};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::{Value, json};
use std::{future::Future, pin::Pin};

pub type SystemEvidenceFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// One owner transaction's ports. `&mut self` keeps lock, prepare/commit and
/// advance on the same connection/unit, as in the retained transaction.
pub trait SystemEvidencePorts {
    fn authorize_company_with_mfa<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        now: i64,
    ) -> SystemEvidenceFuture<'a, ()>;
    fn authorize_permission<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
    ) -> SystemEvidenceFuture<'a, ()>;
    fn lock_target<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        id: &'a str,
    ) -> SystemEvidenceFuture<'a, Option<(i64, String)>>;
    fn prepare<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        id: &'a str,
        input: &'a SystemEvidenceInput,
        version: i64,
        purpose: &'a str,
        binding_id: &'a str,
    ) -> SystemEvidenceFuture<'a, Value>;
    fn commit_prepared<'a>(&'a mut self) -> SystemEvidenceFuture<'a, ()>;
    fn advance_target<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        id: &'a str,
        now: Option<i64>,
    ) -> SystemEvidenceFuture<'a, ()>;
}

/// Default authorize ports for adapters that hold only the actor facts:
/// Company scope with fresh MFA, then the target permission.
pub fn authorize_company_with_mfa(
    actor: &SystemEvidenceActor,
    now: i64,
) -> Result<(), BusinessError> {
    require_company_with_fresh_mfa(actor, now)
}

pub fn authorize_permission(
    actor: &SystemEvidenceActor,
    target: SystemEvidenceTarget,
) -> Result<(), BusinessError> {
    require_permission(actor, target)
}

/// Retained bind flow. Returns `{id, version, status, manifest}`.
pub async fn bind_system_evidence<P: SystemEvidencePorts + ?Sized>(
    ports: &mut P,
    actor: &SystemEvidenceActor,
    target: SystemEvidenceTarget,
    id: &str,
    raw: &Value,
    now: i64,
) -> Result<Value, BusinessError> {
    let input = SystemEvidenceInput::parse(raw)?;
    ports.authorize_company_with_mfa(actor, now).await?;
    ports.authorize_permission(actor, target).await?;
    let Some((version, status)) = ports.lock_target(actor, target, id).await? else {
        return Err(owner_not_found());
    };
    if version != input.expected_version {
        return Err(stale_version());
    }
    let next = input.expected_version + 1;
    let binding_id = format!("{id}:evidence:{next}");
    let manifest = ports
        .prepare(actor, target, id, &input, next, target.purpose(), &binding_id)
        .await?;
    ports.commit_prepared().await?;
    let advance_now = target.advance_takes_now().then_some(now);
    ports.advance_target(actor, target, id, advance_now).await?;
    Ok(json!({
        "id": id,
        "version": next,
        "status": status,
        "manifest": manifest,
    }))
}
