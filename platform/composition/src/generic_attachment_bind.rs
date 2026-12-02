//! Files-owned standalone bind effects on an already authorized Holding unit.
use erpx_files_server::public::{
    attachment_command::GenericRecordBindKind,
    field_visit_bind::{
        CurrentGenericBindSet, FieldBindManifestItem, FieldBindSet, read_generic_bind_set,
    },
};
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{
    BusinessError, Clock, CompanyId, FailureKind, IdentifierSource,
};
use erpx_workflow_server::public::commands::{
    CommandActor, CommandEventScope, CommandField, CommandJson, PgCommandAuthority,
    PgCommandLedger, PgOwnerCommandEffects, SourceOrderedWorkflowRequest, WorkflowOutput,
    WorkflowRecordIdentity, WorkflowRequest, validate_key,
};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

type Error = PgTransactionError<BusinessError>;

/// The concrete record owner verifies its retained authority and version
/// sources inside this unit. Finance's whole-command binder has its own
/// receipt and does not implement this generic workflow.
pub trait GenericBindOwner: Send {
    fn require_sources<'a>(
        &'a mut self,
        c: &'a mut PgConnection,
    ) -> PgWorkFuture<'a, (), BusinessError>;

    fn prepare<'a>(
        &'a mut self,
        c: &'a mut PgConnection,
        actor: &'a CommandActor,
        set: &'a FieldBindSet,
        expected_version: i64,
    ) -> PgWorkFuture<'a, i64, BusinessError>;

    fn step<'a>(
        &'a mut self,
        c: &'a mut PgConnection,
        actor: &'a CommandActor,
        set: &'a FieldBindSet,
        expected_version: i64,
        next_version: i64,
    ) -> PgWorkFuture<'a, (), BusinessError>;

    fn retain<'a>(
        &'a mut self,
        c: &'a mut PgConnection,
        actor: &'a CommandActor,
        set: &'a FieldBindSet,
        version: i64,
    ) -> PgWorkFuture<'a, (), BusinessError>;

    /// Read authority for the exact retained target under the current actor.
    /// The owner adapter is constructed from the same selected work context
    /// as the Workflow authority.
    fn verify_replay<'a>(
        &'a mut self,
        c: &'a mut PgConnection,
        set: &'a FieldBindSet,
    ) -> PgWorkFuture<'a, (), BusinessError>;
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GenericBindResult {
    pub set_id: String,
    pub version: i64,
    pub manifest: Vec<FieldBindManifestItem>,
}

fn changed() -> Error {
    BusinessError::new(
        FailureKind::Conflict,
        "ATTACHMENT_SET_CHANGED",
        "The original file binding changed. Refresh before retrying.",
    )
    .into()
}

struct Effects<'a, O> {
    owner: &'a mut O,
    source: CurrentGenericBindSet,
    kind: GenericRecordBindKind,
    expected: i64,
    version: i64,
    now: i64,
    company: &'a CompanyId,
    actor_id: &'a str,
    policy_and_manifest: Option<(i64, Vec<FieldBindManifestItem>)>,
}

impl<O: GenericBindOwner> PgOwnerCommandEffects for Effects<'_, O> {
    async fn lock_sources(
        &mut self,
        c: &mut PgConnection,
        _: &WorkflowRequest,
    ) -> Result<(), Error> {
        self.owner.require_sources(c).await
    }

    async fn prepare(
        &mut self,
        c: &mut PgConnection,
        actor: &CommandActor,
        _: &WorkflowRequest,
    ) -> Result<WorkflowOutput, Error> {
        if actor.user_id.as_str() != self.actor_id || &actor.company_id != self.company {
            return Err(changed());
        }
        let set = self.source.data();
        let policy = self.owner.prepare(c, actor, set, self.expected).await?;
        let manifest = self.source.prepare(c, policy).await?;
        let result = GenericBindResult {
            set_id: set.id.clone(),
            version: self.version,
            manifest,
        };
        let output = WorkflowOutput {
            version: result.version,
            result: CommandJson::from_serializable(&result)?,
            event_scope: Some(CommandEventScope {
                company_id: self.company.clone(),
                branch_id: set
                    .branch_id
                    .clone()
                    .map_or(CommandField::Null, CommandField::Value),
                department_id: set
                    .department_id
                    .clone()
                    .map_or(CommandField::Null, CommandField::Value),
            }),
        };
        self.policy_and_manifest = Some((policy, result.manifest));
        Ok(output)
    }

    async fn apply(
        &mut self,
        c: &mut PgConnection,
        actor: &CommandActor,
        command: &WorkflowRequest,
    ) -> Result<(), Error> {
        let (policy, expected_manifest) = self.policy_and_manifest.as_ref().ok_or_else(changed)?;
        if self.kind == GenericRecordBindKind::RecordDocument {
            self.owner
                .step(c, actor, self.source.data(), self.expected, self.version)
                .await?;
        }
        let actual = self
            .source
            .apply(
                c,
                self.kind.binding_type(),
                *policy,
                self.actor_id,
                &command.key,
                self.now,
            )
            .await?;
        if actual != *expected_manifest {
            return Err(changed());
        }
        Ok(())
    }

    async fn retain(
        &mut self,
        c: &mut PgConnection,
        actor: &CommandActor,
        command: &WorkflowRequest,
    ) -> Result<(), Error> {
        self.owner
            .retain(c, actor, self.source.data(), self.version)
            .await?;
        let (_, manifest) = self.policy_and_manifest.as_ref().ok_or_else(changed)?;
        read_generic_bind_set(c, self.company, &self.source.data().id)
            .await?
            .verify_replay(
                c,
                self.kind.binding_type(),
                &command.key,
                self.actor_id,
                manifest,
            )
            .await
    }
}

/// The caller supplies live Workflow authority for execute and replay, a
/// scoped owner port, the enabled Files mode and a pre-snapshot source fence.
/// Propagate every error to the enclosing serializable transaction.
pub async fn bind_in_unit<A, C, I, O>(
    connection: &mut PgConnection,
    authority: &mut A,
    clock: &C,
    identifiers: &mut I,
    owner: &mut O,
    company: &CompanyId,
    actor_id: &str,
    set_id: &str,
    key: &str,
    expected: i64,
) -> Result<GenericBindResult, Error>
where
    A: PgCommandAuthority,
    C: Clock + Sync,
    I: IdentifierSource,
    O: GenericBindOwner,
{
    validate_key(key)?;
    owner.require_sources(connection).await?;
    let source = read_generic_bind_set(connection, company, set_id).await?;
    let set = source.data();
    let kind = GenericRecordBindKind::for_target(&set.target_type, &set.component_kind)?;
    let version = kind.bind_version(set.expected_version, expected)?;
    let input = format!(
        "{{\"setId\":{},\"expectedTargetVersion\":{expected}}}",
        serde_json::to_string(set_id).map_err(|_| changed())?
    );
    let command = SourceOrderedWorkflowRequest {
        key: key.into(),
        operation: kind.operation().into(),
        record_id: WorkflowRecordIdentity::from_utf16(set.target_id.encode_utf16().collect()),
        input: CommandJson::parse(&input)?,
    };
    let mut effects = Effects {
        owner,
        source,
        kind,
        expected,
        version,
        now: clock.now().get(),
        company,
        actor_id,
        policy_and_manifest: None,
    };
    let outcome = PgCommandLedger::new(company.clone(), connection, authority, clock, identifiers)
        .execute_source_ordered(&command, &mut effects)
        .await?;
    let result: GenericBindResult =
        serde_json::from_str(outcome.result.as_str()).map_err(|_| changed())?;
    if result.set_id != set_id || result.version != version {
        return Err(changed());
    }
    if outcome.replayed {
        effects
            .owner
            .verify_replay(connection, effects.source.data())
            .await?;
        effects
            .source
            .verify_replay(
                connection,
                kind.binding_type(),
                key,
                actor_id,
                &result.manifest,
            )
            .await?;
    }
    Ok(result)
}
