//! Composition binding for the Work Projection domain probe.
//!
//! `DomainWorkProbe` is implemented here group by group: a method whose
//! owner binding has not landed yet returns `WORK_PROBE_UNAVAILABLE`, so
//! the snapshot degrades that source by its exact label — never a faked
//! empty success. Wired methods resolve actor, People and purchase facts
//! on the caller's serializable Holding transaction through the same
//! composition ports the owner HTTP assemblies use.

use erpx_benefits_server::public::benefit_work::benefit_work;
use erpx_benefits_server::public::workspace::PgBenefitsWorkspaceRead;
use erpx_collaboration_server::public::collaboration_work::ActionWork;
use erpx_customer_authority_server::public::duplicates::DuplicateReviewRow;
use erpx_customer_authority_server::public::identity::IdentityChangeRow;
use erpx_field_service_server::public::work::FieldServiceWorkItem;
use erpx_identity_access_server::public::effective_authority::AuthorizedWorkContext;
use erpx_learning_server::public::learning::AssignmentRow;
use erpx_marketing_server::public::lead_candidate::MarketingLeadCandidateRow;
use erpx_operations_server::public::field_exceptions::ExceptionWork;
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{BusinessError, FailureKind, TimestampMillis};
use erpx_quality_server::public::quality_read::QualityHold;
use erpx_support_server::public::incident::IncidentWorkItem;
use erpx_support_server::public::session::SessionWorkItem;
use erpx_support_server::public::sla_policy_read::SlaPolicyWorkItem;
use erpx_support_server::public::ticket::TicketWorkItem;
use erpx_work_projection_server::public::work_snapshot_read::{
    BenefitWorkRows, CustomerAccessWorkRows, DomainWorkProbe, ExpenseWorkRow, LeaveWorkRow,
    LegalWorkRows, QualityAlertWorkRow, StaffTaskWorkRow, StockCountWorkRow, SupportAlertWorkRows,
    TransferWorkRow,
};
use erpx_work_projection_server::public::work_snapshot_sources::BenefitElectionWorkRow;
use sqlx::PgConnection;

fn unavailable<T>() -> Result<T, PgTransactionError<BusinessError>> {
    Err(BusinessError::new(
        FailureKind::Unavailable,
        "WORK_PROBE_UNAVAILABLE",
        "This Work source binding has not landed in composition yet.",
    )
    .into())
}

pub(crate) struct WorkSnapshotProbe;

impl DomainWorkProbe for WorkSnapshotProbe {
    fn expense_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<ExpenseWorkRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn stock_count_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<StockCountWorkRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn transfer_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<TransferWorkRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn staff_task_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<StaffTaskWorkRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn leave_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<LeaveWorkRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn support_ticket_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<TicketWorkItem>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn support_incident_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<IncidentWorkItem>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn support_session_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<SessionWorkItem>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn field_service_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<FieldServiceWorkItem>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn learning_assignment_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<AssignmentRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn benefit_rows<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        current: &'a AuthorizedWorkContext,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, BenefitWorkRows, BusinessError> {
        Box::pin(async move {
            let actor = crate::benefits::benefits_actor(current)?;
            let company = actor.company_id.clone();
            let (worker, names, _person) = crate::benefits::benefits_people(
                connection,
                &company,
                current.user_id().as_str(),
                &[],
            )
            .await?;
            let (entitlement, _witness) = crate::benefits::benefits_entitlement(
                connection,
                &current.holding_id().clone(),
                &company,
                now,
            )
            .await?;
            let mut repository = PgBenefitsWorkspaceRead::new(connection);
            let mut people = crate::benefits::BenefitsPeopleSnapshot { worker, names };
            let mut entitlement_port =
                crate::benefits::BenefitsEntitlementSnapshot(entitlement);
            let rows = benefit_work(
                &actor,
                &mut repository,
                &mut people,
                &mut entitlement_port,
                now,
            )
            .await
            .map_err(PgTransactionError::Business)?;
            Ok(BenefitWorkRows {
                rows: rows
                    .rows
                    .into_iter()
                    .map(|row| BenefitElectionWorkRow {
                        election: row.election,
                        acknowledged_by: row.acknowledged_by,
                    })
                    .collect(),
                settle_existing: rows.settle_existing,
            })
        })
    }

    fn marketing_candidate_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<MarketingLeadCandidateRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn customer_duplicate_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<DuplicateReviewRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn quality_hold_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<QualityHold>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn collaboration_action_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<ActionWork>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn operations_exception_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<ExceptionWork>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn customer_access_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, CustomerAccessWorkRows, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn customer_identity_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<IdentityChangeRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn quality_alert_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<QualityAlertWorkRow>, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn legal_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, LegalWorkRows, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn support_alert_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, SupportAlertWorkRows, BusinessError> {
        Box::pin(async move { unavailable() })
    }

    fn support_policy_rows<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _current: &'a AuthorizedWorkContext,
        _now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<SlaPolicyWorkItem>, BusinessError> {
        Box::pin(async move { unavailable() })
    }
}
