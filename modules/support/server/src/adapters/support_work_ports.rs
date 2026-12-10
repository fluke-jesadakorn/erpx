//! PostgreSQL ticket/incident/session ports for the Work
//! Projection work queues (and the command-path reads they share).
//!
//! Binds `TicketPorts` / `IncidentPorts` / `SessionPorts` on the
//! caller's Holding connection, executing the registered owner
//! plans verbatim (`support_rd_ticket_work`,
//! `support_rd_ticket_by_id`, `support_rd_incident_work`,
//! `support_rd_incident_by_id` in `native_support_read_sql`, with
//! their documented bind orders) — no plan SQL is retyped here.
//! Reads reuse the existing owner adapters where they already
//! return the needed shape (`read_incident_links`,
//! `read_session_capabilities`); the single-session read has no
//! registered plan yet and uses one explicit column select scoped
//! exactly like the workspace reads (documented at the fn).
//!
//! Per-method status:
//! - `authorize`: decided from the actor's already-projected
//!   permission booleans (composition resolves them from the
//!   authorized context; the PG impl re-derives nothing from the
//!   database — the retained `requirePermission` equivalent).
//! - `replay`: faithful through `support_command_receipt`
//!   (`replay_support_receipt` + `support_request_hash`); the
//!   assignment/role hash inputs are carried at construction
//!   because the trait actors do not.
//! - reads (`ticket`, `incident`, `session`, `workspace_rows`,
//!   `link_count`, `target_eligible`, `capability_active`):
//!   implemented on the caller connection as documented per fn.
//! - `commit_*`: **fail loud** `Unavailable`. Ticket/incident/
//!   session command execution remains with the existing native
//!   command bindings (pool/unit-of-work command paths); these
//!   read ports never fake a commit, and the Work Projection
//!   `work()` paths never call them.
use crate::adapters::native_support_read_sql::{
    RD_INCIDENT_BY_ID, RD_INCIDENT_WORK, RD_TICKET_BY_ID, RD_TICKET_WORK, read_statement,
};
use crate::adapters::support_command_receipt::{replay_support_receipt, support_request_hash};
use crate::adapters::support_ticket_read::{read_incident_links, read_session_capabilities};
use crate::application::incident::{IncidentPorts, IncidentTicketSnapshot};
use crate::application::session::{SessionPorts, SessionTicketSnapshot};
use crate::application::ticket::TicketPorts;
use crate::domain::incident::{IncidentActor, IncidentSeverity, IncidentSnapshot, IncidentStatus};
use crate::domain::session::{SessionActor, SessionSnapshot, SessionStatus};
use crate::domain::ticket::{SourceKind, TicketActor, TicketSnapshot, TicketStatus};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use sqlx::{PgConnection, Row};

type Error = PgTransactionError<BusinessError>;

fn unavailable(code: &'static str, message: &'static str) -> Error {
    BusinessError::new(FailureKind::Unavailable, code, message).into()
}

fn forbidden(code: &'static str, message: &'static str) -> Error {
    BusinessError::new(FailureKind::Forbidden, code, message).into()
}

/// Renumber a registered plan's `?` placeholders to `$n` in bind order.
fn numbered(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 8);
    let mut index = 0_usize;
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

fn plan_sql(kind: &str, bind_count: usize) -> String {
    let statement = read_statement(kind).expect("support work read statement must be registered");
    assert_eq!(
        statement.sql.matches('?').count(),
        statement.bind_count,
        "{kind} plan bind count drift"
    );
    assert_eq!(statement.bind_count, bind_count, "{kind} expected binds");
    numbered(statement.sql)
}

fn ticket_not_found() -> Error {
    BusinessError::new(
        FailureKind::NotFound,
        "SUPPORT_TICKET_NOT_FOUND",
        "Ticket not found in this scope.",
    )
    .into()
}

fn incident_not_found() -> Error {
    BusinessError::new(
        FailureKind::NotFound,
        "SUPPORT_INCIDENT_NOT_FOUND",
        "Incident not found in this scope.",
    )
    .into()
}

fn session_not_found() -> Error {
    BusinessError::new(
        FailureKind::NotFound,
        "SUPPORT_SESSION_NOT_FOUND",
        "Support session not found in this scope.",
    )
    .into()
}

fn source_invalid(code: &'static str) -> Error {
    unavailable(code, "The Support work source row is malformed.")
}

fn parse_source_kind(value: &str) -> Result<SourceKind, Error> {
    Ok(match value {
        "general" => SourceKind::General,
        "sales_order" => SourceKind::SalesOrder,
        "pos_sale" => SourceKind::PosSale,
        "pms_record" => SourceKind::PmsRecord,
        "asset" => SourceKind::Asset,
        "field_service" => SourceKind::FieldService,
        _ => return Err(source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID")),
    })
}

fn parse_ticket_status(value: &str) -> Result<TicketStatus, Error> {
    Ok(match value {
        "triage" => TicketStatus::Triage,
        "open" => TicketStatus::Open,
        "in_progress" => TicketStatus::InProgress,
        "waiting_customer" => TicketStatus::WaitingCustomer,
        "resolved" => TicketStatus::Resolved,
        "closed" => TicketStatus::Closed,
        "cancelled" => TicketStatus::Cancelled,
        _ => return Err(source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID")),
    })
}

fn ticket_snapshot(row: &sqlx::postgres::PgRow) -> Result<TicketSnapshot, Error> {
    Ok(TicketSnapshot {
        id: row.try_get("id").map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        company_id: row
            .try_get("company_id")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        branch_id: row
            .try_get("branch_id")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        department_id: row
            .try_get("department_id")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        source_kind: parse_source_kind(
            &row.try_get::<String, _>("source_kind")
                .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        )?,
        status: parse_ticket_status(
            &row.try_get::<String, _>("status")
                .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        )?,
        owner_id: row
            .try_get("owner_id")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        due_date: row
            .try_get("due_date")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        resolved_by: row
            .try_get("resolved_by")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        created_by: row
            .try_get("created_by")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        confirmation_note_id: row
            .try_get("confirmation_note_id")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
        version: row
            .try_get("version")
            .map_err(|_| source_invalid("SUPPORT_TICKET_WORK_SOURCE_INVALID"))?,
    })
}

async fn read_ticket_by_id(
    connection: &mut PgConnection,
    assignment_id: &str,
    role: &str,
    actor: &TicketActor,
    id: &str,
) -> Result<TicketSnapshot, Error> {
    let sql = plan_sql(RD_TICKET_BY_ID, 9);
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&actor.company_id)
        .bind(actor.branch_id.as_deref())
        .bind(actor.branch_id.as_deref())
        .bind(actor.department_id.as_deref())
        .bind(actor.department_id.as_deref())
        .bind(assignment_id)
        .bind(&actor.user_id)
        .bind(role)
        .fetch_optional(&mut *connection)
        .await?;
    match row {
        Some(row) => ticket_snapshot(&row),
        None => Err(ticket_not_found()),
    }
}

// ---------------------------------------------------------------------------
// Ticket ports
// ---------------------------------------------------------------------------

/// PostgreSQL ticket ports bound to one caller connection, the
/// current assignment/role (predicate binds + receipt hash inputs)
/// and the snapshot clock.
pub struct PgTicketPorts<'c> {
    connection: &'c mut PgConnection,
    assignment_id: String,
    role: String,
    now: i64,
}

impl<'c> PgTicketPorts<'c> {
    pub fn new(
        connection: &'c mut PgConnection,
        assignment_id: impl Into<String>,
        role: impl Into<String>,
        now: i64,
    ) -> Self {
        Self {
            connection,
            assignment_id: assignment_id.into(),
            role: role.into(),
            now,
        }
    }
}

impl TicketPorts for PgTicketPorts<'_> {
    fn now(&self) -> i64 {
        self.now
    }

    async fn authorize(&mut self, actor: &TicketActor, write: bool) -> Result<(), BusinessError> {
        let allowed = if write {
            actor.permissions.can_write || actor.permissions.can_create
        } else {
            actor.permissions.can_read || actor.permissions.can_work
        };
        if allowed {
            Ok(())
        } else {
            Err(BusinessError::new(
                FailureKind::Forbidden,
                "SUPPORT_AUTHORITY_REQUIRED",
                "Current Support authority is required.",
            ))
        }
    }

    async fn replay(
        &mut self,
        actor: &TicketActor,
        key: &str,
        operation: &str,
        record_id: &str,
        input: &Value,
    ) -> Result<Option<Value>, BusinessError> {
        let hash = support_request_hash(
            &actor.user_id,
            &self.assignment_id,
            &self.role,
            &actor.company_id,
            actor.branch_id.as_deref(),
            actor.department_id.as_deref(),
            operation,
            record_id,
            input,
        );
        replay_support_receipt(
            self.connection,
            key,
            operation,
            &actor.user_id,
            record_id,
            &hash,
        )
        .await
        .map_err(|error| match error {
            PgTransactionError::Business(error) => error,
            PgTransactionError::Persistence(_) => BusinessError::new(
                FailureKind::Unavailable,
                "SUPPORT_TICKET_REPLAY_UNAVAILABLE",
                "The ticket command replay is unavailable.",
            ),
        })
    }

    async fn ticket(&mut self, actor: &TicketActor, id: &str) -> Result<TicketSnapshot, BusinessError> {
        read_ticket_by_id(self.connection, &self.assignment_id, &self.role, actor, id)
            .await
            .map_err(|error| match error {
                PgTransactionError::Business(error) => error,
                PgTransactionError::Persistence(_) => BusinessError::new(
                    FailureKind::Unavailable,
                    "SUPPORT_TICKET_WORK_SOURCE_INVALID",
                    "The Support work source row is malformed.",
                ),
            })
    }

    async fn commit_create(
        &mut self,
        _actor: &TicketActor,
        _key: &str,
        _plan: &crate::domain::ticket::TicketCreatePlan,
        _input: &Value,
    ) -> Result<Value, BusinessError> {
        Err(BusinessError::new(
            FailureKind::Unavailable,
            "SUPPORT_TICKET_COMMIT_PORT_UNAVAILABLE",
            "Ticket command commits are bound by the native command path, not this read port.",
        ))
    }

    async fn commit_change(
        &mut self,
        _actor: &TicketActor,
        _key: &str,
        _plan: &crate::domain::ticket::TicketChangePlan,
        _input: &Value,
    ) -> Result<Value, BusinessError> {
        Err(BusinessError::new(
            FailureKind::Unavailable,
            "SUPPORT_TICKET_COMMIT_PORT_UNAVAILABLE",
            "Ticket command commits are bound by the native command path, not this read port.",
        ))
    }

    async fn workspace_rows(
        &mut self,
        actor: &TicketActor,
    ) -> Result<Vec<(TicketSnapshot, String)>, BusinessError> {
        let sql = plan_sql(RD_TICKET_WORK, 8);
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(&actor.company_id)
            .bind(actor.branch_id.as_deref())
            .bind(actor.branch_id.as_deref())
            .bind(actor.department_id.as_deref())
            .bind(actor.department_id.as_deref())
            .bind(&self.assignment_id)
            .bind(&actor.user_id)
            .bind(&self.role)
            .fetch_all(&mut *self.connection)
            .await
            .map_err(|_| {
                BusinessError::new(
                    FailureKind::Unavailable,
                    "SUPPORT_TICKET_WORK_SOURCE_INVALID",
                    "The Support work source row is malformed.",
                )
            })?;
        let mut out = Vec::with_capacity(rows.len());
        for row in &rows {
            let title: String = row
                .try_get("title")
                .map_err(|_| BusinessError::new(
                    FailureKind::Unavailable,
                    "SUPPORT_TICKET_WORK_SOURCE_INVALID",
                    "The Support work source row is malformed.",
                ))?;
            let snapshot = ticket_snapshot(row).map_err(|error| match error {
                PgTransactionError::Business(error) => error,
                PgTransactionError::Persistence(_) => BusinessError::new(
                    FailureKind::Unavailable,
                    "SUPPORT_TICKET_WORK_SOURCE_INVALID",
                    "The Support work source row is malformed.",
                ),
            })?;
            out.push((snapshot, title));
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// Incident ports
// ---------------------------------------------------------------------------

fn parse_incident_status(value: &str) -> Result<IncidentStatus, Error> {
    Ok(match value {
        "open" => IncidentStatus::Open,
        "investigating" => IncidentStatus::Investigating,
        "mitigated" => IncidentStatus::Mitigated,
        "closed" => IncidentStatus::Closed,
        "cancelled" => IncidentStatus::Cancelled,
        _ => return Err(source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID")),
    })
}

fn parse_incident_severity(value: &str) -> Result<IncidentSeverity, Error> {
    Ok(match value {
        "critical" => IncidentSeverity::Critical,
        "high" => IncidentSeverity::High,
        "normal" => IncidentSeverity::Normal,
        _ => return Err(source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID")),
    })
}

fn incident_snapshot(row: &sqlx::postgres::PgRow) -> Result<IncidentSnapshot, Error> {
    Ok(IncidentSnapshot {
        id: row.try_get("id").map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        company_id: row
            .try_get("company_id")
            .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        branch_id: row
            .try_get("branch_id")
            .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        department_id: row
            .try_get("department_id")
            .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        status: parse_incident_status(
            &row.try_get::<String, _>("status")
                .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        )?,
        severity: parse_incident_severity(
            &row.try_get::<String, _>("severity")
                .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        )?,
        owner_id: row
            .try_get("owner_id")
            .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        mitigated_by: row
            .try_get("mitigated_by")
            .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        created_by: row
            .try_get("created_by")
            .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
        version: row
            .try_get("version")
            .map_err(|_| source_invalid("SUPPORT_INCIDENT_WORK_SOURCE_INVALID"))?,
    })
}

/// PostgreSQL incident ports; see [`PgTicketPorts`] for the
/// construction contract.
pub struct PgIncidentPorts<'c> {
    connection: &'c mut PgConnection,
    assignment_id: String,
    role: String,
    now: i64,
}

impl<'c> PgIncidentPorts<'c> {
    pub fn new(
        connection: &'c mut PgConnection,
        assignment_id: impl Into<String>,
        role: impl Into<String>,
        now: i64,
    ) -> Self {
        Self {
            connection,
            assignment_id: assignment_id.into(),
            role: role.into(),
            now,
        }
    }
}

fn business(error: Error, code: &'static str, message: &'static str) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => {
            BusinessError::new(FailureKind::Unavailable, code, message)
        }
    }
}

impl IncidentPorts for PgIncidentPorts<'_> {
    fn now(&self) -> i64 {
        self.now
    }

    async fn authorize(
        &mut self,
        actor: &IncidentActor,
        manage: bool,
    ) -> Result<(), BusinessError> {
        let allowed = if manage {
            actor.permissions.can_manage
        } else {
            actor.permissions.can_read || actor.permissions.can_work
        };
        if allowed {
            Ok(())
        } else {
            Err(BusinessError::new(
                FailureKind::Forbidden,
                "SUPPORT_INCIDENT_AUTHORITY_REQUIRED",
                "Current Support incident authority is required.",
            ))
        }
    }

    async fn replay(
        &mut self,
        actor: &IncidentActor,
        key: &str,
        operation: &str,
        record_id: &str,
        input: &Value,
    ) -> Result<Option<Value>, BusinessError> {
        let hash = support_request_hash(
            &actor.user_id,
            &self.assignment_id,
            &self.role,
            &actor.company_id,
            actor.branch_id.as_deref(),
            actor.department_id.as_deref(),
            operation,
            record_id,
            input,
        );
        replay_support_receipt(
            self.connection,
            key,
            operation,
            &actor.user_id,
            record_id,
            &hash,
        )
        .await
        .map_err(|error| business(error, "SUPPORT_INCIDENT_REPLAY_UNAVAILABLE", "The incident command replay is unavailable."))
    }

    async fn incident(
        &mut self,
        actor: &IncidentActor,
        id: &str,
    ) -> Result<IncidentSnapshot, BusinessError> {
        let sql = plan_sql(RD_INCIDENT_BY_ID, 10);
        let row = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(&actor.user_id)
            .bind(id)
            .bind(&actor.company_id)
            .bind(actor.branch_id.as_deref())
            .bind(actor.branch_id.as_deref())
            .bind(actor.department_id.as_deref())
            .bind(actor.department_id.as_deref())
            .bind(&self.assignment_id)
            .bind(&actor.user_id)
            .bind(&self.role)
            .fetch_optional(&mut *self.connection)
            .await
            .map_err(|error| business(error.into(), "SUPPORT_INCIDENT_WORK_SOURCE_INVALID", "The Support work source row is malformed."))?;
        match row {
            Some(row) => incident_snapshot(&row).map_err(|error| {
                business(error, "SUPPORT_INCIDENT_WORK_SOURCE_INVALID", "The Support work source row is malformed.")
            }),
            None => Err(match incident_not_found() {
                PgTransactionError::Business(error) => error,
                PgTransactionError::Persistence(_) => BusinessError::new(
                    FailureKind::NotFound,
                    "SUPPORT_INCIDENT_NOT_FOUND",
                    "Incident not found in this scope.",
                ),
            }),
        }
    }

    async fn ticket(
        &mut self,
        actor: &IncidentActor,
        id: &str,
    ) -> Result<IncidentTicketSnapshot, BusinessError> {
        let ticket_actor = TicketActor {
            user_id: actor.user_id.clone(),
            company_id: actor.company_id.clone(),
            branch_id: actor.branch_id.clone(),
            department_id: actor.department_id.clone(),
            permissions: crate::domain::ticket::TicketPermissions {
                can_read: true,
                can_create: false,
                can_write: false,
                can_manage: false,
                can_work: false,
            },
            same_person_ids: Vec::new(),
        };
        let snapshot = read_ticket_by_id(
            self.connection,
            &self.assignment_id,
            &self.role,
            &ticket_actor,
            id,
        )
        .await
        .map_err(|error| business(error, "SUPPORT_TICKET_WORK_SOURCE_INVALID", "The Support work source row is malformed."))?;
        Ok(IncidentTicketSnapshot {
            id: snapshot.id,
            company_id: snapshot.company_id,
            source_kind: snapshot.source_kind.as_str().to_owned(),
            version: snapshot.version,
        })
    }

    async fn link_count(&mut self, _actor: &IncidentActor, id: &str) -> Result<i64, BusinessError> {
        let links = read_incident_links(&mut *self.connection, id)
            .await
            .map_err(|error| business(error, "SUPPORT_INCIDENT_WORK_SOURCE_INVALID", "The Support work source row is malformed."))?;
        Ok(links.len() as i64)
    }

    async fn commit_create(
        &mut self,
        _actor: &IncidentActor,
        _key: &str,
        _plan: &crate::domain::incident::IncidentCreatePlan,
        _input: &Value,
    ) -> Result<Value, BusinessError> {
        Err(BusinessError::new(
            FailureKind::Unavailable,
            "SUPPORT_INCIDENT_COMMIT_PORT_UNAVAILABLE",
            "Incident command commits are bound by the native command path, not this read port.",
        ))
    }

    async fn commit_change(
        &mut self,
        _actor: &IncidentActor,
        _key: &str,
        _plan: &crate::domain::incident::IncidentChangePlan,
        _input: &Value,
    ) -> Result<Value, BusinessError> {
        Err(BusinessError::new(
            FailureKind::Unavailable,
            "SUPPORT_INCIDENT_COMMIT_PORT_UNAVAILABLE",
            "Incident command commits are bound by the native command path, not this read port.",
        ))
    }

    async fn workspace_rows(
        &mut self,
        actor: &IncidentActor,
    ) -> Result<Vec<(IncidentSnapshot, String)>, BusinessError> {
        let sql = plan_sql(RD_INCIDENT_WORK, 9);
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(&actor.user_id)
            .bind(&actor.company_id)
            .bind(actor.branch_id.as_deref())
            .bind(actor.branch_id.as_deref())
            .bind(actor.department_id.as_deref())
            .bind(actor.department_id.as_deref())
            .bind(&self.assignment_id)
            .bind(&actor.user_id)
            .bind(&self.role)
            .fetch_all(&mut *self.connection)
            .await
            .map_err(|_| {
                BusinessError::new(
                    FailureKind::Unavailable,
                    "SUPPORT_INCIDENT_WORK_SOURCE_INVALID",
                    "The Support work source row is malformed.",
                )
            })?;
        let mut out = Vec::with_capacity(rows.len());
        for row in &rows {
            let title: String = row.try_get("title").map_err(|_| {
                BusinessError::new(
                    FailureKind::Unavailable,
                    "SUPPORT_INCIDENT_WORK_SOURCE_INVALID",
                    "The Support work source row is malformed.",
                )
            })?;
            let snapshot = incident_snapshot(row).map_err(|error| {
                business(error, "SUPPORT_INCIDENT_WORK_SOURCE_INVALID", "The Support work source row is malformed.")
            })?;
            out.push((snapshot, title));
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// Session ports
// ---------------------------------------------------------------------------

fn parse_session_status(value: &str) -> Result<SessionStatus, Error> {
    Ok(match value {
        "pending" => SessionStatus::Pending,
        "approved" => SessionStatus::Approved,
        "rejected" => SessionStatus::Rejected,
        "revoked" => SessionStatus::Revoked,
        _ => return Err(source_invalid("SUPPORT_SESSION_WORK_SOURCE_INVALID")),
    })
}

/// PostgreSQL session ports; see [`PgTicketPorts`] for the
/// construction contract.
pub struct PgSessionPorts<'c> {
    connection: &'c mut PgConnection,
    assignment_id: String,
    role: String,
    now: i64,
}

impl<'c> PgSessionPorts<'c> {
    pub fn new(
        connection: &'c mut PgConnection,
        assignment_id: impl Into<String>,
        role: impl Into<String>,
        now: i64,
    ) -> Self {
        Self {
            connection,
            assignment_id: assignment_id.into(),
            role: role.into(),
            now,
        }
    }
}

impl SessionPorts for PgSessionPorts<'_> {
    fn now(&self) -> i64 {
        self.now
    }

    async fn authorize(
        &mut self,
        actor: &SessionActor,
        manage: bool,
    ) -> Result<(), BusinessError> {
        let allowed = if manage {
            actor.permissions.can_manage
        } else {
            actor.permissions.can_read || actor.permissions.can_work
        };
        if allowed {
            Ok(())
        } else {
            Err(BusinessError::new(
                FailureKind::Forbidden,
                "SUPPORT_SESSION_AUTHORITY_REQUIRED",
                "Current Support session authority is required.",
            ))
        }
    }

    async fn replay(
        &mut self,
        actor: &SessionActor,
        key: &str,
        operation: &str,
        record_id: &str,
        input: &Value,
    ) -> Result<Option<Value>, BusinessError> {
        let hash = support_request_hash(
            &actor.user_id,
            &self.assignment_id,
            &self.role,
            &actor.company_id,
            actor.branch_id.as_deref(),
            actor.department_id.as_deref(),
            operation,
            record_id,
            input,
        );
        replay_support_receipt(
            self.connection,
            key,
            operation,
            &actor.user_id,
            record_id,
            &hash,
        )
        .await
        .map_err(|error| business(error, "SUPPORT_SESSION_REPLAY_UNAVAILABLE", "The session command replay is unavailable."))
    }

    async fn ticket(
        &mut self,
        actor: &SessionActor,
        id: &str,
    ) -> Result<SessionTicketSnapshot, BusinessError> {
        let ticket_actor = TicketActor {
            user_id: actor.user_id.clone(),
            company_id: actor.company_id.clone(),
            branch_id: actor.branch_id.clone(),
            department_id: actor.department_id.clone(),
            permissions: crate::domain::ticket::TicketPermissions {
                can_read: true,
                can_create: false,
                can_write: false,
                can_manage: false,
                can_work: false,
            },
            same_person_ids: Vec::new(),
        };
        let snapshot = read_ticket_by_id(
            self.connection,
            &self.assignment_id,
            &self.role,
            &ticket_actor,
            id,
        )
        .await
        .map_err(|error| business(error, "SUPPORT_TICKET_WORK_SOURCE_INVALID", "The Support work source row is malformed."))?;
        Ok(SessionTicketSnapshot {
            id: snapshot.id,
            company_id: snapshot.company_id,
            branch_id: snapshot.branch_id,
            department_id: snapshot.department_id,
            source_kind: snapshot.source_kind.as_str().to_owned(),
            owner_id: snapshot.owner_id.unwrap_or_default(),
            status: snapshot.status.as_str().to_owned(),
            version: snapshot.version,
        })
    }

    async fn session(
        &mut self,
        actor: &SessionActor,
        id: &str,
    ) -> Result<SessionSnapshot, BusinessError> {
        // No registered by-id session plan exists yet; this explicit
        // column select mirrors the workspace read's scope predicate
        // (company + null-or-equal branch/department) on the caller
        // connection.
        let row = sqlx::query(
            "SELECT id,company_id,branch_id,department_id,ticket_id,ticket_version,requested_for,status,created_by,reviewed_by,expires_at,version \
             FROM support_sessions \
             WHERE id=$1 AND company_id=$2 AND ($3::text IS NULL OR branch_id=$3) AND ($4::text IS NULL OR department_id=$4)",
        )
        .bind(id)
        .bind(&actor.company_id)
        .bind(actor.branch_id.as_deref())
        .bind(actor.department_id.as_deref())
        .fetch_optional(&mut *self.connection)
        .await
        .map_err(|_| {
            BusinessError::new(
                FailureKind::Unavailable,
                "SUPPORT_SESSION_WORK_SOURCE_INVALID",
                "The Support work source row is malformed.",
            )
        })?;
        let Some(row) = row else {
            return Err(match session_not_found() {
                PgTransactionError::Business(error) => error,
                PgTransactionError::Persistence(_) => BusinessError::new(
                    FailureKind::NotFound,
                    "SUPPORT_SESSION_NOT_FOUND",
                    "Support session not found in this scope.",
                ),
            });
        };
        let invalid = || {
            BusinessError::new(
                FailureKind::Unavailable,
                "SUPPORT_SESSION_WORK_SOURCE_INVALID",
                "The Support work source row is malformed.",
            )
        };
        Ok(SessionSnapshot {
            id: row.try_get("id").map_err(|_| invalid())?,
            company_id: row.try_get("company_id").map_err(|_| invalid())?,
            branch_id: row.try_get("branch_id").map_err(|_| invalid())?,
            department_id: row.try_get("department_id").map_err(|_| invalid())?,
            ticket_id: row.try_get("ticket_id").map_err(|_| invalid())?,
            ticket_version: row.try_get("ticket_version").map_err(|_| invalid())?,
            requested_for: row.try_get("requested_for").map_err(|_| invalid())?,
            status: parse_session_status(
                &row.try_get::<String, _>("status").map_err(|_| invalid())?,
            )
            .map_err(|error| business(error, "SUPPORT_SESSION_WORK_SOURCE_INVALID", "The Support work source row is malformed."))?,
            created_by: row.try_get("created_by").map_err(|_| invalid())?,
            reviewed_by: row.try_get("reviewed_by").map_err(|_| invalid())?,
            expires_at: row.try_get("expires_at").map_err(|_| invalid())?,
            version: row.try_get("version").map_err(|_| invalid())?,
        })
    }

    async fn target_eligible(
        &mut self,
        _actor: &SessionActor,
        requested_for: &str,
        ticket: &SessionTicketSnapshot,
    ) -> Result<bool, BusinessError> {
        // Standalone form of support_ticket_read's
        // `session_target_eligible()` fragment (recipient eligibility
        // with owner=requested_for): an active assignment + active
        // people/engagement for the requested colleague holding both
        // support.work and support.read in the ticket's scope.
        let eligible: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM assignments a \
             JOIN hr_people p ON p.user_id=a.user_id AND p.company_id=a.company_id \
             JOIN hr_engagements e ON e.person_id=p.id AND e.company_id=p.company_id \
             WHERE a.company_id=$1 AND a.user_id=$2 \
             AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
             AND iam_principal_active(a.user_id,a.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
             AND iam_role_allows(a.role,a.company_id,'support.work') \
             AND iam_role_allows(a.role,a.company_id,'support.read') \
             AND (a.scope_kind='holding' OR (a.scope_kind='branch' AND a.scope_node_id=$3) OR (a.scope_kind='department' AND a.scope_node_id=$4)) \
             AND p.status='active' AND p.merged_into_id IS NULL AND e.status='active' \
             AND e.start_date<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') \
             AND (e.end_date IS NULL OR e.end_date>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')))",
        )
        .bind(&ticket.company_id)
        .bind(requested_for)
        .bind(ticket.branch_id.as_deref())
        .bind(ticket.department_id.as_deref())
        .fetch_one(&mut *self.connection)
        .await
        .map_err(|_| {
            BusinessError::new(
                FailureKind::Unavailable,
                "SUPPORT_SESSION_WORK_SOURCE_INVALID",
                "The Support work source row is malformed.",
            )
        })?;
        Ok(eligible)
    }

    async fn capability_active(
        &mut self,
        _actor: &SessionActor,
        session_id: &str,
        capability_id: &str,
        version: i64,
    ) -> Result<bool, BusinessError> {
        let rows = read_session_capabilities(&mut *self.connection, session_id)
            .await
            .map_err(|error| business(error, "SUPPORT_SESSION_WORK_SOURCE_INVALID", "The Support work source row is malformed."))?;
        Ok(rows.iter().any(|row| {
            row.get("id").and_then(Value::as_str) == Some(capability_id)
                && row.get("version").and_then(Value::as_i64) == Some(version)
                && row.get("status").and_then(Value::as_str) == Some("active")
        }))
    }

    async fn commit_request(
        &mut self,
        _actor: &SessionActor,
        _key: &str,
        _plan: &crate::domain::session::SessionRequestPlan,
        _input: &Value,
    ) -> Result<Value, BusinessError> {
        Err(BusinessError::new(
            FailureKind::Unavailable,
            "SUPPORT_SESSION_COMMIT_PORT_UNAVAILABLE",
            "Session command commits are bound by the native command path, not this read port.",
        ))
    }

    async fn commit_change(
        &mut self,
        _actor: &SessionActor,
        _key: &str,
        _plan: &crate::domain::session::SessionChangePlan,
        _input: &Value,
    ) -> Result<Value, BusinessError> {
        Err(BusinessError::new(
            FailureKind::Unavailable,
            "SUPPORT_SESSION_COMMIT_PORT_UNAVAILABLE",
            "Session command commits are bound by the native command path, not this read port.",
        ))
    }
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture;
    use super::*;
    use crate::application::ticket::work as ticket_work;
    use crate::domain::incident::IncidentPermissions;
    use crate::domain::session::SessionPermissions;
    use crate::domain::ticket::TicketPermissions;
    use erpx_platform_runtime_server::public::postgres::{
        DatabasePool, MigrationTrack, load_migrations, migrate_database,
    };
    use sqlx::Connection;

    const NOW: i64 = 1_700_000_000_000;

    fn ticket_actor() -> TicketActor {
        TicketActor {
            user_id: "agent-user".into(),
            company_id: "company".into(),
            branch_id: Some("branch-1".into()),
            department_id: Some("dept-1".into()),
            permissions: TicketPermissions {
                can_read: true,
                can_create: true,
                can_write: true,
                can_manage: true,
                can_work: true,
            },
            same_person_ids: Vec::new(),
        }
    }

    async fn setup(pool: &DatabasePool) {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
        let files = load_migrations(root, MigrationTrack::HoldingWrite)
            .await
            .unwrap();
        migrate_database(pool, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES \
             ('*','support-role','Support',true,1,'active');\
             INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES \
             ('*','support-role',1,'[\"support.read\",\"support.work\",\"support.manage\",\"support.create\",\"records.read\"]','[]','[\"holding\",\"branch\",\"department\"]','fixture',0);\
             INSERT INTO organization_nodes(id,kind,slug,display_name,company_id,branch_id) VALUES \
             ('company','company','main-company','Company','company',NULL),\
             ('branch-1','branch','main','Main branch','company','branch-1'),\
             ('dept-1','department','dept-one','Dept One','company','branch-1');\
             INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,status,version,created_by,created_at,updated_at) VALUES \
             ('p-agent','agent-user','company','Agent','TH','active',1,'fixture',0,0),\
             ('p-owner','owner-user','company','Owner','TH','active',1,'fixture',0,0),\
             ('p-req','requester-user','company','Requester','TH','active',1,'fixture',0,0);\
             INSERT INTO hr_engagements(id,person_id,company_id,branch_id,department_id,worker_type,employment_type,status,start_date,end_date,job_title,currency,version,created_by,created_at,updated_at) VALUES \
             ('e-agent','p-agent','company','branch-1','dept-1','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'fixture',0,0),\
             ('e-owner','p-owner','company','branch-1','dept-1','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'fixture',0,0),\
             ('e-req','p-req','company','branch-1','dept-1','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'fixture',0,0);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-agent','agent-user','support-role','[]','company','branch-1',0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-owner','owner-user','support-role','[]','company','branch-1',0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL);\
             INSERT INTO support_tickets(id,company_id,branch_id,department_id,title,issue,status,source_kind,owner_id,due_date,created_by,version,created_at,updated_at) VALUES \
             ('ticket-1','company','branch-1','dept-1','Printer broken','Paper jam','open','general','agent-user','2027-01-01','agent-user',1,10,100),\
             ('ticket-2','company','branch-1','dept-1','Other ticket','Details','open','general','owner-user','2027-01-01','owner-user',1,10,90);\
             INSERT INTO support_incidents(id,company_id,branch_id,department_id,title,impact,status,severity,owner_id,due_date,created_by,version,created_at,updated_at) VALUES \
             ('incident-1','company','branch-1','dept-1','Outage','Many users','open','high','agent-user','2027-01-01','agent-user',1,10,100);\
             INSERT INTO support_incident_tickets(incident_id,ticket_id,active,linked_by,linked_at,linked_version) VALUES \
             ('incident-1','ticket-1',true,'agent-user',50,1);\
             INSERT INTO support_sessions(id,company_id,branch_id,department_id,ticket_id,ticket_version,requested_for,reason,status,created_by,expires_at,version,created_at,updated_at) VALUES \
             ('session-1','company','branch-1','dept-1','ticket-1',1,'owner-user','Help','pending','agent-user',9999999999999,1,10,100);\
             INSERT INTO support_capabilities(id,session_id,code,status,reason,issued_by,version,created_at,updated_at) VALUES \
             ('cap-1','session-1','customer_order_context','active','ctx','agent-user',1,10,100)",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn ticket_work_visible_queue_and_authorize_over_postgres() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut tx = connection
                .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
                .await
                .unwrap();
            let actor = ticket_actor();
            let mut ports = PgTicketPorts::new(&mut tx, "a-agent", "support-role", NOW);
            // authorize: write/read gates from projected permissions.
            ports.authorize(&actor, true).await.unwrap();
            ports.authorize(&actor, false).await.unwrap();
            let mut denied = actor.clone();
            denied.permissions.can_write = false;
            denied.permissions.can_create = false;
            denied.permissions.can_read = false;
            denied.permissions.can_work = false;
            assert!(ports.authorize(&denied, true).await.is_err());
            assert!(ports.authorize(&denied, false).await.is_err());

            let items = ticket_work(&mut ports, &actor).await.unwrap();
            let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
            assert_eq!(ids, ["ticket-1", "ticket-2"]);
            assert_eq!(items[0].queue, "todo");
            assert!(items[0].can_act);
            assert_eq!(items[1].queue, "waiting");
            assert!(!items[1].can_act);

            // Single-ticket read + replay miss.
            let snapshot = ports.ticket(&actor, "ticket-1").await.unwrap();
            assert_eq!(snapshot.version, 1);
            assert!(ports.ticket(&actor, "ticket-missing").await.is_err());
            let replay = ports
                .replay(
                    &actor,
                    "key-1",
                    "support.create",
                    "ticket-key-1",
                    &serde_json::json!({"title": "x"}),
                )
                .await
                .unwrap();
            assert!(replay.is_none());
            // Commits fail loud, never fake success.
            let commit = ports
                .commit_create(
                    &actor,
                    "key-1",
                    &crate::domain::ticket::TicketCreatePlan {
                        id: "ticket-key-1".into(),
                        company_id: "company".into(),
                        branch_id: Some("branch-1".into()),
                        department_id: Some("dept-1".into()),
                        source_kind: crate::domain::ticket::SourceKind::General,
                        source_record_json: None,
                        order_id: None,
                        customer_id: None,
                        title: "Title".into(),
                        issue: "Issue".into(),
                        owner_id: None,
                        due_date: None,
                        status: crate::domain::ticket::TicketStatus::Open,
                        created_by: "agent-user".into(),
                        created_at: NOW,
                        updated_at: NOW,
                        event_action: "support.create",
                    },
                    &serde_json::json!({}),
                )
                .await;
            assert!(matches!(
                commit,
                Err(BusinessError {
                    kind: FailureKind::Unavailable,
                    code: "SUPPORT_TICKET_COMMIT_PORT_UNAVAILABLE",
                    ..
                })
            ));
            tx.rollback().await.unwrap();
        })
        .await;
    }

    #[tokio::test]
    async fn incident_and_session_ports_over_postgres() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut tx = connection
                .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
                .await
                .unwrap();

            let incident_actor = IncidentActor {
                user_id: "agent-user".into(),
                company_id: "company".into(),
                branch_id: Some("branch-1".into()),
                department_id: Some("dept-1".into()),
                permissions: IncidentPermissions {
                    can_read: true,
                    can_work: true,
                    can_manage: true,
                },
                same_person_ids: Vec::new(),
            };
            let mut incidents = PgIncidentPorts::new(&mut tx, "a-agent", "support-role", NOW);
            let snapshot = incidents.incident(&incident_actor, "incident-1").await.unwrap();
            assert_eq!(snapshot.owner_id, "agent-user");
            assert_eq!(incidents.link_count(&incident_actor, "incident-1").await.unwrap(), 1);
            let linked = incidents.ticket(&incident_actor, "ticket-1").await.unwrap();
            assert_eq!(linked.id, "ticket-1");

            let session_actor = SessionActor {
                user_id: "agent-user".into(),
                company_id: "company".into(),
                branch_id: Some("branch-1".into()),
                department_id: Some("dept-1".into()),
                permissions: SessionPermissions {
                    can_read: true,
                    can_work: true,
                    can_manage: true,
                },
                same_person_ids: Vec::new(),
            };
            let mut sessions = PgSessionPorts::new(&mut tx, "a-agent", "support-role", NOW);
            let session = sessions.session(&session_actor, "session-1").await.unwrap();
            assert_eq!(session.requested_for, "owner-user");
            let ticket = sessions.ticket(&session_actor, "ticket-1").await.unwrap();
            assert!(
                sessions
                    .target_eligible(&session_actor, "owner-user", &ticket)
                    .await
                    .unwrap()
            );
            assert!(
                !sessions
                    .target_eligible(&session_actor, "ghost-user", &ticket)
                    .await
                    .unwrap()
            );
            assert!(
                sessions
                    .capability_active(&session_actor, "session-1", "cap-1", 1)
                    .await
                    .unwrap()
            );
            assert!(
                !sessions
                    .capability_active(&session_actor, "session-1", "cap-1", 2)
                    .await
                    .unwrap()
            );
            tx.rollback().await.unwrap();
        })
        .await;
    }
}
