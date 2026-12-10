//! PostgreSQL flow-resolution batch adapter.
//!
//! Owns the workflow-owned half of the retained `resolveFlow` batch:
//! the `companyAuthority(actor)` read (default `organization.manage`,
//! holding scope, bound to the actor's selected assignment — the exact
//! predicate of the Identity `pc_staff_company_authority` read plan)
//! and the aligned batch driver in
//! `application::flow_resolution`. The per-item flow read (purchase
//! guard, flow record, definitions, decoration) belongs to the owning
//! crates and is bound through [`FlowItemResolver`] by composition;
//! this adapter never fabricates a flow fact itself.
use crate::application::flow_resolution::{
    CompanyAuthorityReader, FlowItemResolver, FlowReads, resolve_flow_batch_with,
};
use crate::domain::flow_resolution::{
    FlowResolutionActor, FlowResolutionRef, ResolvedFlowFact, RoutingFlowFact,
};
use crate::domain::routing_attention::FlowKind;
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{BusinessError, TimestampMillis};
use sqlx::PgConnection;

/// The retained `companyAuthority` default permission.
pub const COMPANY_MANAGE_PERMISSION: &str = "organization.manage";

/// Reads live company authority on the caller's connection: an active,
/// unrevoked, holding-scope assignment (the actor's selected
/// assignment) whose role grants `organization.manage` for the
/// selected company at `now`. This is the retained
/// `SQL_STAFF_COMPANY_AUTHORITY` predicate with the permission and the
/// two `now` binds in their original positions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PgCompanyAuthority;

impl CompanyAuthorityReader for PgCompanyAuthority {
    fn company_authority<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, bool, BusinessError> {
        Box::pin(async move {
            let now = now.get();
            sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM assignments WHERE id=$1 AND company_id=$2 \
                 AND iam_role_allows(role,company_id,$3) \
                 AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
                 AND scope_kind='holding' AND revoked_at IS NULL \
                 AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
                 AND iam_principal_active(user_id,company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
                 AND valid_from<=$4 AND valid_until>$5)",
            )
            .bind(&actor.assignment_id)
            .bind(&actor.company_id)
            .bind(COMPANY_MANAGE_PERMISSION)
            .bind(now)
            .bind(now)
            .fetch_one(&mut *connection)
            .await
            .map_err(PgTransactionError::from)
        })
    }
}

/// The composition seam for the Work Projection routing probe: holds
/// the bound per-item resolver and resolves a whole ref batch on the
/// caller's Holding connection, attaching the one live
/// `companyAuthority` fact per the exact batch contract in
/// `application::flow_resolution`.
#[derive(Debug)]
pub struct PgFlowRouting<R> {
    resolver: R,
}

impl<R: FlowItemResolver> PgFlowRouting<R> {
    pub fn new(resolver: R) -> Self {
        Self { resolver }
    }

    pub fn resolver(&self) -> &R {
        &self.resolver
    }

    pub async fn resolve_batch(
        &self,
        connection: &mut PgConnection,
        actor: &FlowResolutionActor,
        items: &[FlowResolutionRef],
        now: TimestampMillis,
    ) -> Result<Vec<Option<RoutingFlowFact>>, PgTransactionError<BusinessError>> {
        let mut reads = PgReads {
            resolver: &self.resolver,
            authority: &PgCompanyAuthority,
            actor,
            now,
        };
        resolve_flow_batch_with(connection, &mut reads, items).await
    }
}

/// Binds the two batch reads to one caller connection for a single
/// `resolve_batch` call. Dropping it ends every borrow it created.
struct PgReads<'r> {
    resolver: &'r dyn FlowItemResolver,
    authority: &'r dyn CompanyAuthorityReader,
    actor: &'r FlowResolutionActor,
    now: TimestampMillis,
}

impl FlowReads<PgConnection> for PgReads<'_> {
    fn resolve_item<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        kind: FlowKind,
        id: &'a str,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        self.resolver
            .resolve_flow_item(connection, self.actor, kind, id, self.now)
    }

    fn read_authority<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
    ) -> PgWorkFuture<'a, bool, BusinessError> {
        self.authority
            .company_authority(connection, self.actor, self.now)
    }
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture;
    use super::*;
    use crate::domain::routing_attention::FlowKind;
    use erpx_platform_runtime_server::public::postgres::{
        DatabasePool, MigrationTrack, load_migrations, migrate_database,
    };
    use erpx_platform_shared_server::public::FailureKind;
    use sqlx::Connection;
    use std::sync::Mutex;

    const NOW: i64 = 1_700_000_000_000;

    fn now() -> TimestampMillis {
        TimestampMillis::new(NOW)
    }

    fn actor(assignment_id: &str) -> FlowResolutionActor {
        FlowResolutionActor {
            user_id: "owner-user".into(),
            company_id: "company".into(),
            assignment_id: assignment_id.into(),
        }
    }

    async fn setup(pool: &DatabasePool) {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
        let files = load_migrations(&root, MigrationTrack::HoldingWrite)
            .await
            .unwrap();
        migrate_database(pool, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES \
             ('*','owner','Owner',true,1,'active'),\
             ('*','viewer','Viewer',true,1,'active');\
             INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES \
             ('*','owner',1,'[\"organization.manage\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0),\
             ('*','viewer',1,'[\"organization.read\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-holding','owner-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-branch','owner-user','owner','[]','company','branch-1',0,9000000000000,NULL,1,'branch','branch-1',NULL,'manual',NULL),\
             ('a-viewer','viewer-user','viewer','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-expired','owner-user','owner','[]','company',NULL,0,1,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-revoked','owner-user','owner','[]','company',NULL,0,9000000000000,1,1,'holding',NULL,NULL,'manual',NULL);",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    /// Scripted per-item resolver: `exp-1` resolves blocked, `leave-1`
    /// is refused, anything else is not found.
    struct FakeResolver {
        seen: Mutex<Vec<(String, String)>>,
    }

    impl FlowItemResolver for FakeResolver {
        fn resolve_flow_item<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            kind: FlowKind,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, crate::domain::flow_resolution::ResolvedFlowFact, BusinessError>
        {
            self.seen
                .lock()
                .unwrap()
                .push((kind.as_str().to_owned(), id.to_owned()));
            let result = match (kind, id) {
                (FlowKind::Expense, "exp-1") => {
                    Ok(crate::domain::flow_resolution::ResolvedFlowFact {
                        has_current: true,
                        blocker: Some("No eligible staff member.".into()),
                    })
                }
                (FlowKind::Leave, "leave-1") => {
                    Err(
                        BusinessError::new(FailureKind::Forbidden, "PURCHASE_REQUIRED", "Refused.")
                            .into(),
                    )
                }
                _ => Err(
                    BusinessError::new(FailureKind::NotFound, "FLOW_NOT_FOUND", "Missing.").into(),
                ),
            };
            Box::pin(async move { result })
        }
    }

    #[tokio::test]
    async fn pg_company_authority_and_batch_alignment() {
        // DB-gated like the other native suites: absent locally, the
        // fixture's administrator URL filters this test out.
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let authority = PgCompanyAuthority;

            // Default organization.manage: active holding-scope owner
            // assignment only. Branch scope, a non-managing role, an
            // expired window, a revoked assignment and a foreign
            // assignment id all resolve false, never an error.
            for (assignment_id, expected) in [
                ("a-holding", true),
                ("a-branch", false),
                ("a-viewer", false),
                ("a-expired", false),
                ("a-revoked", false),
                ("a-missing", false),
            ] {
                let held = authority
                    .company_authority(&mut transaction, &actor(assignment_id), now())
                    .await
                    .unwrap();
                assert_eq!(held, expected, "{assignment_id}");
            }

            let probe = PgFlowRouting::new(FakeResolver {
                seen: Mutex::new(Vec::new()),
            });
            let items = vec![
                FlowResolutionRef {
                    flow_kind: "expense".into(),
                    id: "exp-1".into(),
                },
                FlowResolutionRef {
                    flow_kind: "leave".into(),
                    id: "leave-1".into(),
                },
                FlowResolutionRef {
                    flow_kind: "landed_cost".into(),
                    id: "landed-1".into(),
                },
                FlowResolutionRef {
                    flow_kind: "order".into(),
                    id: "order-1".into(),
                },
            ];
            let facts = probe
                .resolve_batch(&mut transaction, &actor("a-holding"), &items, now())
                .await
                .unwrap();
            assert_eq!(
                facts,
                vec![
                    Some(RoutingFlowFact {
                        can_manage: true,
                        has_current: true,
                        blocker: Some("No eligible staff member.".into()),
                    }),
                    None,
                    None,
                    None,
                ]
            );
            assert_eq!(
                probe.resolver().seen.lock().unwrap().clone(),
                vec![
                    ("expense".to_owned(), "exp-1".to_owned()),
                    ("leave".to_owned(), "leave-1".to_owned()),
                    ("order".to_owned(), "order-1".to_owned()),
                ],
                "unknown kinds never reach the resolver"
            );

            // A non-manager actor still resolves flows, with
            // can_manage=false attached (never a manager refusal).
            let facts = probe
                .resolve_batch(&mut transaction, &actor("a-branch"), &items[..1], now())
                .await
                .unwrap();
            assert_eq!(
                facts,
                vec![Some(RoutingFlowFact {
                    can_manage: false,
                    has_current: true,
                    blocker: Some("No eligible staff member.".into()),
                })]
            );
            transaction.rollback().await.unwrap();
        })
        .await;
    }
}
