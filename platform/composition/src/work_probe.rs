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
use erpx_commercial_server::public::purchases::{
    CapabilityPurpose, PackageEnforcementMode, PgCompanyPurchaseReader, PurchaseRequest,
    current_package_catalogue,
};
use erpx_customer_authority_server::public::duplicates::DuplicateReviewRow;
use erpx_customer_authority_server::public::identity::IdentityChangeRow;
use erpx_field_service_server::public::work::FieldServiceWorkItem;
use erpx_finance_server::public::finance_expansion_work::{
    FinanceExpansionPurchaseCapability, FinanceExpansionWorkActor,
    FinanceExpansionWorkPurchaseAccess, read_finance_expansion_work_bundle,
};
use erpx_finance_server::public::refund_work::{
    RefundSourcePurchaseFact, RefundWorkActor, RefundWorkPurchaseAccess, read_refund_work_rows,
};
use erpx_identity_access_server::public::effective_authority::AuthorizedWorkContext;
use erpx_identity_access_server::public::work_context::WorkScopeKind;
use erpx_learning_server::public::learning::AssignmentRow;
use erpx_marketing_server::public::lead_candidate::MarketingLeadCandidateRow;
use erpx_operations_server::public::field_exceptions::ExceptionWork;
use erpx_people_payroll_server::public::overtime_work::{
    OvertimeWorkActor, OvertimeWorkPurchase, overtime_work_item, read_overtime_work_rows_pg,
};
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{
    BusinessError, CompanyId, FailureKind, HoldingId, TimestampMillis,
};
use erpx_quality_server::public::quality_read::QualityHold;
use erpx_support_server::public::incident::IncidentWorkItem;
use erpx_support_server::public::session::SessionWorkItem;
use erpx_support_server::public::sla_policy_read::SlaPolicyWorkItem;
use erpx_support_server::public::ticket::TicketWorkItem;
use erpx_work_projection_server::public::work_capability_probes::{
    PeopleEnforcementMode, people_package_enforcement_mode,
};
use erpx_work_projection_server::public::work_snapshot_read::{
    BenefitWorkRows, CustomerAccessWorkRows, DomainWorkProbe, ExpenseWorkRow,
    FinanceExpansionWorkRows, LeaveWorkRow, LegalWorkRows, OvertimeWorkPresentationRow,
    QualityAlertWorkRow, RefundWorkRows, StaffTaskWorkRow, StockCountWorkRow,
    SupportAlertWorkRows,
    TransferWorkRow,
};
use erpx_work_projection_server::public::work_snapshot_sources::BenefitElectionWorkRow;
use sqlx::{PgConnection, Row};

type Error = PgTransactionError<BusinessError>;

fn unavailable<T>() -> Result<T, PgTransactionError<BusinessError>> {
    Err(BusinessError::new(
        FailureKind::Unavailable,
        "WORK_PROBE_UNAVAILABLE",
        "This Work source binding has not landed in composition yet.",
    )
    .into())
}

/// Resolve purchased axes for `capabilities` across `purposes` on the
/// caller's connection. Each entry is `(capability, purpose, allowed)` with
/// the retained mode semantics: disabled/shadow permit observationally,
/// enforced requires the Company grant. Returns one row per pair.
async fn purchase_axes(
    connection: &mut PgConnection,
    holding: &HoldingId,
    company: &CompanyId,
    capabilities: &[&str],
    purposes: &[CapabilityPurpose],
    mode: PackageEnforcementMode,
    now: TimestampMillis,
) -> Result<Vec<(String, CapabilityPurpose, bool)>, Error> {
    let catalogue = current_package_catalogue()?;
    let mut values = Vec::new();
    for purpose in purposes {
        let mut reader = PgCompanyPurchaseReader::new(
            holding.clone(),
            company.clone(),
            connection,
            &catalogue,
        );
        let inspection = reader
            .inspect(
                &PurchaseRequest {
                    capabilities: capabilities.iter().map(|cap| (*cap).to_owned()).collect(),
                    purpose: *purpose,
                    mode,
                },
                now,
            )
            .await?;
        for capability in capabilities {
            let allowed = inspection
                .access
                .iter()
                .find(|access| access.capability == *capability)
                .is_some_and(|access| access.allowed_by_mode);
            values.push(((*capability).to_owned(), *purpose, allowed));
        }
    }
    Ok(values)
}

fn axis(
    values: &[(String, CapabilityPurpose, bool)],
    capability: &str,
    purpose: CapabilityPurpose,
) -> bool {
    values
        .iter()
        .find(|(cap, kept, _)| cap == capability && *kept == purpose)
        .is_some_and(|(_, _, allowed)| *allowed)
}

/// The retained Finance current-assignment scope verdict
/// (`FINANCE_RD_SOURCE_ACCESS_SCOPE`): the selected assignment must still
/// be active for this user/role/company/scope with `finance.read`.
async fn finance_current_scope(
    connection: &mut PgConnection,
    current: &AuthorizedWorkContext,
) -> Result<bool, Error> {
    let statement = erpx_finance_server::public::native_finance_read::read_statement(
        "finance_rd_source_access_scope",
    )
    .ok_or_else(|| -> Error { unavailable::<()>().unwrap_err() })?;
    let mut sql = String::with_capacity(statement.sql.len() + 16);
    let mut index = 0usize;
    for ch in statement.sql.chars() {
        if ch == '?' {
            index += 1;
            sql.push('$');
            sql.push_str(&index.to_string());
        } else {
            sql.push(ch);
        }
    }
    let selected = current.selection();
    let workspace = selected.workspace();
    let assignment = selected.assignment();
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(assignment.id.as_str())
        .bind(current.user_id().as_str())
        .bind(assignment.role.as_str())
        .bind(workspace.company_id.as_str())
        .bind(workspace.branch_id.as_ref().map(|id| id.as_str()))
        .bind(workspace.department_id.as_ref().map(|id| id.as_str()))
        .fetch_one(connection)
        .await?;
    Ok(row.try_get::<bool, _>("allowed")?)
}

/// Asia/Bangkok civil date (`YYYY-MM-DD`) for a UTC instant: fixed UTC+7,
/// no DST transitions in the retained rollout.
fn bangkok_today(now: TimestampMillis) -> String {
    let shifted_ms = now.get() + 7 * 3_600_000;
    let days = shifted_ms.div_euclid(86_400_000);
    // civil_from_days (Howard Hinnant's algorithm), proleptic Gregorian.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!("{year:04}-{month:02}-{day:02}")
}

/// Granted-decision axes (TS `codes[purpose] === "GRANTED"`), independent
/// of enforcement mode — the document-history capability selection reads
/// grants, then checks the selected capability against the mode.
async fn purchase_grants(
    connection: &mut PgConnection,
    holding: &HoldingId,
    company: &CompanyId,
    capabilities: &[&str],
    mode: PackageEnforcementMode,
    now: TimestampMillis,
) -> Result<Vec<(String, bool)>, Error> {
    let catalogue = current_package_catalogue()?;
    let mut reader =
        PgCompanyPurchaseReader::new(holding.clone(), company.clone(), connection, &catalogue);
    let inspection = reader
        .inspect(
            &PurchaseRequest {
                capabilities: capabilities.iter().map(|cap| (*cap).to_owned()).collect(),
                purpose: CapabilityPurpose::History,
                mode,
            },
            now,
        )
        .await?;
    Ok(capabilities
        .iter()
        .map(|capability| {
            let granted = inspection
                .access
                .iter()
                .find(|access| access.capability == *capability)
                .is_some_and(|access| {
                    access.decision.code
                        == erpx_commercial_server::public::purchases::PackageDecisionCode::Granted
                });
            ((*capability).to_owned(), granted)
        })
        .collect())
}

/// One retained document-history probe (`[id, companyId]` binds): the
/// obligation's source document selects its history capability.
async fn document_history_probe(
    connection: &mut PgConnection,
    kind: &str,
    id: &str,
    company_id: &str,
) -> Result<bool, Error> {
    let statement = erpx_finance_server::public::native_finance_read::read_statement(kind)
        .ok_or_else(|| -> Error { unavailable::<()>().unwrap_err() })?;
    let mut sql = String::with_capacity(statement.sql.len() + 8);
    let mut index = 0usize;
    for ch in statement.sql.chars() {
        if ch == '?' {
            index += 1;
            sql.push('$');
            sql.push_str(&index.to_string());
        } else {
            sql.push(ch);
        }
    }
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(company_id)
        .fetch_optional(connection)
        .await?;
    Ok(row.is_some())
}

fn scope_kind(kind: WorkScopeKind) -> &'static str {
    match kind {
        WorkScopeKind::Holding => "holding",
        WorkScopeKind::Branch => "branch",
        WorkScopeKind::Department => "department",
    }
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

    fn refund_rows<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        current: &'a AuthorizedWorkContext,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, RefundWorkRows, BusinessError>
    {
        Box::pin(async move {
            let selected = current.selection();
            let workspace = selected.workspace();
            let actor = RefundWorkActor {
                user_id: current.user_id().as_str().to_owned(),
                company_id: workspace.company_id.as_str().to_owned(),
                branch_id: workspace
                    .branch_id
                    .as_ref()
                    .map(|id| id.as_str().to_owned()),
                department_id: workspace
                    .department_id
                    .as_ref()
                    .map(|id| id.as_str().to_owned()),
                person_user_ids: current
                    .command_iam_metadata()
                    .person_user_ids
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect(),
                has_finance_read: current.has_permission("finance.read"),
                has_finance_approve: current.has_permission("finance.approve"),
                has_finance_pay: current.has_permission("finance.pay"),
            };
            let mode = crate::finance_supplier_batch::supplier_batch_purchase_mode()
                .map_err(PgTransactionError::Business)?;
            let capabilities = [
                "finance.banking",
                "finance.sales-posting",
                "finance.inventory-valuation",
            ];
            let (access, axes) = match mode {
                PackageEnforcementMode::Disabled => (None, Vec::new()),
                _ => {
                    let axes = purchase_axes(
                        connection,
                        current.holding_id(),
                        &workspace.company_id,
                        &capabilities,
                        &[CapabilityPurpose::History, CapabilityPurpose::SettleExisting],
                        mode,
                        now,
                    )
                    .await?;
                    let in_scope = finance_current_scope(connection, current).await?;
                    let any_history = in_scope
                        && capabilities.iter().any(|cap| {
                            axis(&axes, cap, CapabilityPurpose::History)
                        });
                    (
                        Some(RefundWorkPurchaseAccess {
                            any_history,
                            enforced: mode == PackageEnforcementMode::Enforced,
                        }),
                        axes,
                    )
                }
            };
            let rows = read_refund_work_rows(connection, &actor, access.as_ref()).await?;
            if mode == PackageEnforcementMode::Disabled {
                return Ok(RefundWorkRows {
                    rows: rows.into_iter().map(|row| (row, None)).collect(),
                });
            }
            // Retained `requireFinanceDocumentHistory` selection for
            // kind=refund: base finance.banking when granted, else the
            // first granted foundation (sales-posting, then
            // inventory-valuation) whose document-history probe matches.
            // Other foundations probe FALSE for refunds and never select.
            let grants = purchase_grants(
                connection,
                current.holding_id(),
                &workspace.company_id,
                &capabilities,
                mode,
                now,
            )
            .await?;
            let granted = |cap: &str| {
                grants
                    .iter()
                    .find(|(name, _)| name == cap)
                    .is_some_and(|(_, allowed)| *allowed)
            };
            let mut paired = Vec::with_capacity(rows.len());
            for row in rows {
                let mut capability = "finance.banking";
                if !granted("finance.banking") {
                    if granted("finance.sales-posting")
                        && document_history_probe(
                            connection,
                            "finance_rd_document_history_refund_sales",
                            &row.id,
                            &actor.company_id,
                        )
                        .await?
                    {
                        capability = "finance.sales-posting";
                    } else if granted("finance.inventory-valuation")
                        && document_history_probe(
                            connection,
                            "finance_rd_document_history_refund_inventory",
                            &row.id,
                            &actor.company_id,
                        )
                        .await?
                    {
                        capability = "finance.inventory-valuation";
                    }
                }
                // Retained `checkPurchasedCapability` on the selected
                // capability: a mode refusal propagates fail-closed.
                if !axis(&axes, capability, CapabilityPurpose::History) {
                    let catalogue = current_package_catalogue()?;
                    let mut reader = PgCompanyPurchaseReader::new(
                        current.holding_id().clone(),
                        workspace.company_id.clone(),
                        connection,
                        &catalogue,
                    );
                    let inspection = reader
                        .inspect(
                            &PurchaseRequest {
                                capabilities: vec![capability.to_owned()],
                                purpose: CapabilityPurpose::History,
                                mode,
                            },
                            now,
                        )
                        .await?;
                    inspection.require_allowed()?;
                }
                let fact = RefundSourcePurchaseFact {
                    capability: capability.to_owned(),
                    settle_existing: axis(&axes, capability, CapabilityPurpose::SettleExisting),
                    history: axis(&axes, capability, CapabilityPurpose::History),
                };
                paired.push((row, Some(fact)));
            }
            Ok(RefundWorkRows {
                rows: paired,
            })
        })
    }

    fn finance_expansion_rows<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        current: &'a AuthorizedWorkContext,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, FinanceExpansionWorkRows, BusinessError> {
        Box::pin(async move {
            let selected = current.selection();
            let workspace = selected.workspace();
            let assignment = selected.assignment();
            let actor = FinanceExpansionWorkActor {
                user_id: current.user_id().as_str().to_owned(),
                company_id: workspace.company_id.as_str().to_owned(),
                scope_kind: scope_kind(assignment.scope_kind).to_owned(),
                person_user_ids: current
                    .command_iam_metadata()
                    .person_user_ids
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect(),
                has_finance_read: current.has_permission("finance.read"),
                has_finance_write: current.has_permission("finance.write"),
                has_finance_approve: current.has_permission("finance.approve"),
            };
            let mode = crate::finance_supplier_batch::supplier_batch_purchase_mode()
                .map_err(PgTransactionError::Business)?;
            let access = match mode {
                PackageEnforcementMode::Disabled => None,
                _ => {
                    let capabilities = [
                        "finance.accounting",
                        "finance.banking",
                        "finance.close",
                        "finance.advanced",
                        "finance.receivables",
                    ];
                    let axes = purchase_axes(
                        connection,
                        current.holding_id(),
                        &workspace.company_id,
                        &capabilities,
                        &[CapabilityPurpose::History, CapabilityPurpose::SettleExisting],
                        mode,
                        now,
                    )
                    .await?;
                    let in_scope = finance_current_scope(connection, current).await?;
                    let capability = |cap: &str| FinanceExpansionPurchaseCapability {
                        history: in_scope && axis(&axes, cap, CapabilityPurpose::History),
                        settle_existing: in_scope
                            && axis(&axes, cap, CapabilityPurpose::SettleExisting),
                    };
                    Some(FinanceExpansionWorkPurchaseAccess {
                        accounting: capability("finance.accounting"),
                        banking: capability("finance.banking"),
                        close: capability("finance.close"),
                        advanced: capability("finance.advanced"),
                        receivables: capability("finance.receivables"),
                        enforced: mode == PackageEnforcementMode::Enforced,
                    })
                }
            };
            let today = bangkok_today(now);
            let bundle =
                read_finance_expansion_work_bundle(connection, &actor, access.as_ref(), &today)
                    .await?;
            Ok(FinanceExpansionWorkRows { bundle, access })
        })
    }

    fn overtime_rows<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        current: &'a AuthorizedWorkContext,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, Vec<OvertimeWorkPresentationRow>, BusinessError> {
        Box::pin(async move {
            let selected = current.selection();
            let workspace = selected.workspace();
            let assignment = selected.assignment();
            let actor = OvertimeWorkActor {
                user_id: current.user_id().as_str().to_owned(),
                company_id: workspace.company_id.as_str().to_owned(),
                assignment_id: assignment.id.as_str().to_owned(),
            };
            let mode = people_package_enforcement_mode().map_err(PgTransactionError::Business)?;
            let purchase = match mode {
                PeopleEnforcementMode::Disabled => None,
                PeopleEnforcementMode::Shadow | PeopleEnforcementMode::Enforced => {
                    let package_mode = match mode {
                        PeopleEnforcementMode::Shadow => PackageEnforcementMode::Shadow,
                        _ => PackageEnforcementMode::Enforced,
                    };
                    let axes = purchase_axes(
                        connection,
                        current.holding_id(),
                        &workspace.company_id,
                        &["people.workforce"],
                        &[
                            CapabilityPurpose::NewWork,
                            CapabilityPurpose::SettleExisting,
                            CapabilityPurpose::History,
                        ],
                        package_mode,
                        now,
                    )
                    .await?;
                    Some(OvertimeWorkPurchase {
                        new_work: axis(&axes, "people.workforce", CapabilityPurpose::NewWork),
                        settle_existing: axis(
                            &axes,
                            "people.workforce",
                            CapabilityPurpose::SettleExisting,
                        ),
                        history: axis(&axes, "people.workforce", CapabilityPurpose::History),
                    })
                }
            };
            let rows = read_overtime_work_rows_pg(connection, &actor, purchase.as_ref()).await?;
            let actor_user_id = actor.user_id.clone();
            Ok(rows
                .iter()
                .map(|row| overtime_work_item(row, &actor_user_id))
                .map(|item| OvertimeWorkPresentationRow {
                    id: item.id,
                    kind: item.kind.to_owned(),
                    title: item.title.to_owned(),
                    detail: item.detail,
                    href: item.href,
                    status: item.status,
                    updated_at: item.updated_at,
                    queue: item.queue.as_str().to_owned(),
                    can_act: item.can_act,
                    next_action: item.next_action.map(str::to_owned),
                    responsible_queue: item.responsible_queue,
                    blocker: item.blocker,
                    relationships: item
                        .relationships
                        .iter()
                        .map(|value| (*value).to_owned())
                        .collect(),
                })
                .collect())
        })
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
