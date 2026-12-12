//! Owner transaction ports and use cases for the native release-acceptance
//! writes. No SQL and no transport here. The orchestration mirrors the
//! retained `createReleaseAcceptanceApplication` exactly: reviewer authority,
//! command replay, current-input comparison, independent-review and
//! superseded checks, then the owner write. Attachment preparation for the
//! evidence bind belongs to the files owner (composition port), as in the
//! native system-evidence bind. Release *reads* stay in
//! `native_release_acceptance_read`; status assembly over them is unchanged.

use crate::public::native_release_acceptance_read::{
    ReleaseEvidenceRow, ReleaseInputFacts, ReleaseRow,
};
use crate::adapters::native_release_acceptance_write::domain::{
    EvidenceBindInput, ReleaseAcceptanceActor, ReviewInput, RevokeInput, SubmitInput,
    build_required, criterion_permission, criterion_scope, idempotency_conflict,
    independent_review_required, inputs_changed, not_found, parse_scope, require_reviewer,
    stale_version, superseded,
};
use crate::adapters::release_predicate::ReleaseScopeVersion;
use erpx_platform_shared_server::public::BusinessError;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{future::Future, pin::Pin};

pub type ReleaseAcceptanceWriteFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub const OP_SUBMIT: &str = "release.acceptance.submit";
pub const OP_REVIEW: &str = "release.acceptance.review";
pub const OP_REVOKE: &str = "release.acceptance.revoke";
pub const OP_EVIDENCE: &str = "release.acceptance.evidence.bind";

/// Current inputs (`currentReleaseInputs`) resolved from the read facts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseInputs {
    pub scope: ReleaseScopeVersion,
    pub software_version: String,
    pub configuration_revision: i64,
    pub setup_version: i64,
    pub setup_accepted: bool,
    pub establishment_count: i64,
    pub currency_compatible: bool,
}

/// `inputBlockers(row, inputs)` from the retained domain module.
pub fn input_blockers(row: &ReleaseRow, inputs: &ReleaseInputs) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if row.revoked_at.is_some() {
        blockers.push("Release acceptance was revoked.");
    }
    if inputs.software_version == "unbuilt" {
        blockers.push("Use an isolated production release build for release acceptance.");
    }
    if row.scope_version != inputs.scope.version() {
        blockers.push("The release scope changed.");
    }
    if row.software_version != inputs.software_version {
        blockers.push("The software build changed.");
    }
    if row.configuration_revision != inputs.configuration_revision {
        blockers.push("Material Company configuration changed.");
    }
    if !inputs.setup_accepted || row.setup_version != inputs.setup_version {
        blockers.push("Company setup needs current independent acceptance.");
    }
    if inputs.scope == ReleaseScopeVersion::Production && inputs.establishment_count != 1 {
        blockers.push("This release requires exactly one active establishment.");
    }
    if !inputs.currency_compatible {
        blockers.push("Company settings must use THB and Thai payroll jurisdiction.");
    }
    blockers
}

/// One owner transaction's ports. `&mut self` keeps the replay lookup, reads,
/// lock and writes on the same connection/unit, as in the retained
/// transaction. Each write port also stores the command receipt the retained
/// `executeReleaseCommand` ledger wrote, so replay is durable.
pub trait ReleaseAcceptanceWritePorts {
    fn authorize<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        permission: &'a str,
    ) -> ReleaseAcceptanceWriteFuture<'a, ()>;

    fn replay<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        key: &'a str,
        operation: &str,
        record_id: &str,
        input: &'a Value,
    ) -> ReleaseAcceptanceWriteFuture<'a, Option<Value>>;

    fn input_facts<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        scope: ReleaseScopeVersion,
    ) -> ReleaseAcceptanceWriteFuture<'a, ReleaseInputFacts>;

    fn row<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        release_id: Option<&'a str>,
        scope: ReleaseScopeVersion,
    ) -> ReleaseAcceptanceWriteFuture<'a, Option<ReleaseRow>>;

    fn latest<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        scope: ReleaseScopeVersion,
    ) -> ReleaseAcceptanceWriteFuture<'a, Option<String>>;

    fn evidence_row<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        release_id: &'a str,
    ) -> ReleaseAcceptanceWriteFuture<'a, Option<ReleaseEvidenceRow>>;

    #[allow(clippy::too_many_arguments)]
    fn submit_write<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        key: &'a str,
        raw: &'a Value,
        input: &'a SubmitInput,
        release_id: &'a str,
        evidence_json: &'a str,
        digest: &'a str,
        now: i64,
    ) -> ReleaseAcceptanceWriteFuture<'a, Value>;

    #[allow(clippy::too_many_arguments)]
    fn review_write<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        key: &'a str,
        release_id: &'a str,
        raw: &'a Value,
        input: &'a ReviewInput,
        permission: &'a str,
        version: i64,
        now: i64,
    ) -> ReleaseAcceptanceWriteFuture<'a, Value>;

    fn revoke_write<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        key: &'a str,
        release_id: &'a str,
        raw: &'a Value,
        version: i64,
        now: i64,
    ) -> ReleaseAcceptanceWriteFuture<'a, Value>;

    fn prepare_evidence<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        key: &'a str,
        release_id: &'a str,
        input: &'a EvidenceBindInput,
        version: i64,
    ) -> ReleaseAcceptanceWriteFuture<'a, Value>;

    fn commit_evidence<'a>(
        &'a mut self,
        actor: &'a ReleaseAcceptanceActor,
        key: &'a str,
        release_id: &'a str,
        raw: &'a Value,
        version: i64,
        manifest: Value,
        now: i64,
    ) -> ReleaseAcceptanceWriteFuture<'a, Value>;
}

/// Default authorize port for adapters holding only the actor facts.
pub fn authorize(actor: &ReleaseAcceptanceActor, permission: &str) -> Result<(), BusinessError> {
    require_reviewer(actor, permission)
}

/// The retained receipt fingerprint over the actor facts this owner holds,
/// the operation, the record and the parsed input. A stored receipt whose
/// fingerprint differs is `IDEMPOTENCY_CONFLICT`, as in `replayCommand`.
pub fn fingerprint(
    actor: &ReleaseAcceptanceActor,
    operation: &str,
    record_id: &str,
    input: &Value,
) -> String {
    let canonical = json!({
        "userId": actor.user_id,
        "assignmentId": actor.assignment_id,
        "companyId": actor.company_id,
        "operation": operation,
        "recordId": record_id,
        "input": input,
    })
    .to_string();
    hex::encode(Sha256::digest(canonical.as_bytes()))
}

async fn current_inputs<P: ReleaseAcceptanceWritePorts + ?Sized>(
    ports: &mut P,
    actor: &ReleaseAcceptanceActor,
    scope: ReleaseScopeVersion,
) -> Result<ReleaseInputs, BusinessError> {
    let facts = ports.input_facts(actor, scope).await?;
    Ok(ReleaseInputs {
        scope,
        software_version: actor.software_version.clone(),
        configuration_revision: facts.revision.map(|fact| fact.revision).unwrap_or(0),
        setup_version: facts.setup.as_ref().map(|fact| fact.version).unwrap_or(0),
        setup_accepted: facts.setup.as_ref().is_some_and(|fact| fact.status == "accepted"),
        establishment_count: facts.branches.map(|fact| fact.count).unwrap_or(0),
        currency_compatible: scope == ReleaseScopeVersion::Legal
            || facts.currency.as_ref().is_some_and(|fact| fact.compatible),
    })
}

/// Retained `submitReleaseAcceptance`. Returns `{id, version: 1, state}`.
pub async fn submit_release_acceptance<P: ReleaseAcceptanceWritePorts + ?Sized>(
    ports: &mut P,
    actor: &ReleaseAcceptanceActor,
    raw: &Value,
    key: &str,
    new_release_id: &str,
    now: i64,
) -> Result<Value, BusinessError> {
    ports.authorize(actor, "organization.manage").await?;
    let input = SubmitInput::parse(raw)?;
    if let Some(prior) = ports
        .replay(actor, key, OP_SUBMIT, &actor.company_id, raw)
        .await?
    {
        return Ok(prior);
    }
    let current = current_inputs(ports, actor, input.scope).await?;
    if current.software_version == "unbuilt" {
        return Err(build_required());
    }
    if input.software_version != current.software_version
        || input.expected_configuration_revision != current.configuration_revision
        || input.expected_setup_version != current.setup_version
        || !current.setup_accepted
        || (input.scope == ReleaseScopeVersion::Production && current.establishment_count != 1)
        || !current.currency_compatible
    {
        return Err(inputs_changed());
    }
    let evidence_json = input.evidence_json();
    let digest = hex::encode(Sha256::digest(evidence_json.as_bytes()));
    ports
        .submit_write(actor, key, raw, &input, new_release_id, &evidence_json, &digest, now)
        .await
}

/// Retained `reviewReleaseAcceptance`. Returns
/// `{id, version, criterionId, state}`.
pub async fn review_release_acceptance<P: ReleaseAcceptanceWritePorts + ?Sized>(
    ports: &mut P,
    actor: &ReleaseAcceptanceActor,
    release_id: &str,
    raw: &Value,
    key: &str,
    now: i64,
) -> Result<Value, BusinessError> {
    let input = ReviewInput::parse(raw)?;
    let permission = criterion_permission(&input.criterion_id)
        .ok_or_else(crate::adapters::native_release_acceptance_write::domain::input_invalid)?;
    ports.authorize(actor, permission).await?;
    if let Some(prior) = ports
        .replay(actor, key, OP_REVIEW, release_id, raw)
        .await?
    {
        return Ok(prior);
    }
    let row = ports
        .row(actor, Some(release_id), ReleaseScopeVersion::Production)
        .await?
        .ok_or_else(not_found)?;
    let scope = parse_scope(&row.scope_version)?;
    if !scope.criteria().iter().any(|(id, _)| *id == input.criterion_id) {
        return Err(criterion_scope());
    }
    let latest = ports.latest(actor, scope).await?;
    if latest.as_deref() != Some(release_id) {
        return Err(superseded());
    }
    if actor.same_person(&row.requested_by) {
        return Err(independent_review_required());
    }
    if row.version != input.expected_version {
        return Err(stale_version());
    }
    let inputs = current_inputs(ports, actor, scope).await?;
    if !input_blockers(&row, &inputs).is_empty() {
        return Err(BusinessError::new(
            erpx_platform_shared_server::public::FailureKind::Conflict,
            "RELEASE_INPUTS_CHANGED",
            "Submit a new release after build, scope or configuration changes.",
        ));
    }
    ports
        .review_write(
            actor, key, release_id, raw, &input, permission,
            input.expected_version + 1, now,
        )
        .await
}

/// Retained `revokeReleaseAcceptance`. Returns `{id, version, state}`.
pub async fn revoke_release_acceptance<P: ReleaseAcceptanceWritePorts + ?Sized>(
    ports: &mut P,
    actor: &ReleaseAcceptanceActor,
    release_id: &str,
    raw: &Value,
    key: &str,
    now: i64,
) -> Result<Value, BusinessError> {
    ports.authorize(actor, "organization.manage").await?;
    let input = RevokeInput::parse(raw)?;
    if let Some(prior) = ports
        .replay(actor, key, OP_REVOKE, release_id, raw)
        .await?
    {
        return Ok(prior);
    }
    ports
        .revoke_write(actor, key, release_id, raw, input.expected_version + 1, now)
        .await
}

/// Retained `bindReleaseEvidence`. Returns `{id, version, manifest}`.
pub async fn bind_release_evidence<P: ReleaseAcceptanceWritePorts + ?Sized>(
    ports: &mut P,
    actor: &ReleaseAcceptanceActor,
    release_id: &str,
    raw: &Value,
    key: &str,
    now: i64,
) -> Result<Value, BusinessError> {
    ports.authorize(actor, "organization.manage").await?;
    let input = EvidenceBindInput::parse(raw)?;
    if let Some(prior) = ports
        .replay(actor, key, OP_EVIDENCE, release_id, raw)
        .await?
    {
        return Ok(prior);
    }
    let row = ports.evidence_row(actor, release_id).await?;
    match &row {
        Some(row) if row.revoked_at.is_none() => {}
        _ => return Err(not_found()),
    }
    let row = row.unwrap();
    if row.version != input.expected_version {
        return Err(stale_version());
    }
    let version = input.expected_version + 1;
    let manifest = ports
        .prepare_evidence(actor, key, release_id, &input, version)
        .await?;
    ports
        .commit_evidence(actor, key, release_id, raw, version, manifest, now)
        .await
}

pub fn conflict_error() -> BusinessError {
    idempotency_conflict()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blockers_mirror_the_retained_domain() {
        let row = ReleaseRow {
            id: "release-1".into(), company_id: "company-001".into(),
            scope_version: "thai-hotel-v1-crm-analytics".into(),
            software_version: "release-old".into(), configuration_revision: 1,
            setup_version: 1, evidence_sha256: "x".into(), evidence_json: "[]".into(),
            requested_by: "user-1".into(), version: 1, revoked_at: None,
            reason: "A release reason.".into(), created_at: 1, updated_at: 1,
        };
        let inputs = ReleaseInputs {
            scope: ReleaseScopeVersion::Production,
            software_version: "release-new".into(), configuration_revision: 1,
            setup_version: 1, setup_accepted: true, establishment_count: 1,
            currency_compatible: true,
        };
        assert_eq!(input_blockers(&row, &inputs), vec!["The software build changed."]);
    }
}
