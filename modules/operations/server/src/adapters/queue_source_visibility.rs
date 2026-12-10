//! PostgreSQL [`OperationsSourceVisibility`] port: the faithful owner-side
//! successor of composition's former trivial `OperationsSources`, which
//! returned `Some` for every exception row without checking the linked
//! source. Mirrors the retained TypeScript `visibleSourceRecord`
//! (`modules/records/server/src/application/source-record-policy.ts`):
//! per-kind permission/module gates collapse to hidden (`Ok(None)`, the
//! 403/404 contract), a missing or out-of-scope source row is hidden, and
//! only a proven source resolves to a [`SourceView`].
//!
//! No new SQL is introduced: the one kind this crate owns, `staff_task`,
//! is proven through the existing owner reads
//! [`crate::adapters::staff_tasks::read_staff_task`] (company plus
//! selected branch/department scope) and
//! [`crate::adapters::record_source::read_social_task_source`]
//! (creator/assignee/delegate/project/approver participant predicate).
//!
//! Per-kind coverage and exact blockers (this crate's dependency set is
//! only the platform crates and `erpx-agent-server`; adding owner crates
//! is outside this adapter's reach, so unprovable kinds fail closed —
//! never shown — exactly like the collaboration inbox delegate's
//! unbound-policy branch):
//!
//! | kind | actor gates (403/404 → hidden) | owner read |
//! |---|---|---|
//! | `staff_task` | `records.read` | **implemented** (owner-local reads above) |
//! | `commerce_order` | `commerce.read` | blocked: `erpx-commerce-server` is not a dependency (`record_source::read_record_source` exists there) → hidden |
//! | `support_ticket` | none at the application layer (the support owner predicate decides) | blocked: `erpx-support-server` is not a dependency → hidden |
//! | `field_service_order` | `records.read` + `field_service` module | blocked: `erpx-field-service-server` is not a dependency → hidden (also excluded from queue candidates upstream) |
//! | `pos_sale` | `pos.read`; department-selected actor → hidden | blocked: `erpx-pos-server` is not a dependency → hidden |
//! | `pms_record` | `pms.read`; department-selected actor → hidden | blocked: `erpx-pms-server` is not a dependency → hidden |
//! | `asset` | `records.read` + `assets` module | blocked: `erpx-assets-server` is not a dependency → hidden |
//! | `maintenance_plan` / `maintenance_work` | `records.read` + `maintenance` module | blocked: `erpx-maintenance-server` is not a dependency → hidden (also not an operations-supported policy kind) |
//! | unknown kind | — | hidden |
//!
//! Documented `staff_task` gaps versus the TypeScript oracle: the
//! assignment-grant re-proof (registered plan
//! `records_rd_source_policy_assignment_grant` in `erpx-records-server`,
//! not a dependency) is not re-run — composition's authorizer already
//! proves the selected assignment current at both call sites; the
//! project/work purchase gates (`projectTaskPurchaseAccess`,
//! `workTaskPurchaseAccess`) are not run (projects/commercial crates are
//! not dependencies); a linked social post's own readability
//! (`readablePost`, collaboration crate) is not re-proven; and the
//! project/work scope fragments are approximated by the owner read's
//! branch/department scope. Each gap is listed here rather than silently
//! widening visibility beyond the two owner reads actually executed.
use crate::application::queue_read::{OperationsReadFuture, OperationsSourceVisibility};
use crate::domain::queue_read::{OperationsReadActor, QueueException, SourceView};
use crate::domain::staff_tasks::{StaffTaskActor, TaskRow};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind};
use sqlx::PgConnection;

type Error = PgTransactionError<BusinessError>;

/// Actor-local `visibleSourceRecord` gates (403/404 collapse to hidden).
/// `support_ticket` intentionally has no application-layer permission
/// gate, matching the TypeScript application; its owner predicate is the
/// blocked support read.
fn gate(actor: &OperationsReadActor, kind: &str) -> bool {
    match kind {
        "staff_task" => actor.has("records.read"),
        "commerce_order" => actor.has("commerce.read"),
        "support_ticket" => true,
        "field_service_order" => {
            actor.has("records.read") && actor.modules.iter().any(|m| m == "field_service")
        }
        "pos_sale" => actor.has("pos.read") && actor.department_id.is_none(),
        "pms_record" => actor.has("pms.read") && actor.department_id.is_none(),
        "asset" => actor.has("records.read") && actor.modules.iter().any(|m| m == "assets"),
        "maintenance_plan" | "maintenance_work" => {
            actor.has("records.read") && actor.modules.iter().any(|m| m == "maintenance")
        }
        _ => false,
    }
}

/// `encodeURIComponent` equivalent for source hrefs.
fn encode_component(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for byte in id.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!'
            | b'~' | b'*' | b'\'' | b'(' | b')' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn staff_task_view(task: &TaskRow) -> SourceView {
    SourceView {
        kind: "staff_task".into(),
        id: task.id.clone(),
        version: task.version,
        title: task.title.clone(),
        href: format!("/staff-tasks/{}", encode_component(&task.id)),
        // TS: `${sourceRecordLabel('staff_task')} · ${title}`, label map: "Task".
        label: format!("Task · {}", task.title),
        company_id: task.company_id.clone(),
        branch_id: task.branch_id.clone(),
        department_id: task.department_id.clone(),
        status: task.state.clone(),
    }
}

/// SQL-backed visibility port. Constructed from the already-authorized
/// read actor (composition's `OperationsReadActor`), the selected
/// assignment id (needed to rebuild the owner-local `StaffTaskActor`)
/// and the snapshot instant; the connection itself is lent per call by
/// the repository, mirroring `PgStaffTaskSources`.
pub struct PgOperationsSourceVisibility {
    actor: OperationsReadActor,
    assignment_id: String,
    now: i64,
}

impl PgOperationsSourceVisibility {
    pub fn new(actor: &OperationsReadActor, assignment_id: impl Into<String>, now: i64) -> Self {
        Self {
            actor: actor.clone(),
            assignment_id: assignment_id.into(),
            now,
        }
    }

    fn staff_actor(&self) -> StaffTaskActor {
        StaffTaskActor {
            user_id: self.actor.user_id.clone(),
            assignment_id: self.assignment_id.clone(),
            company_id: self.actor.company_id.clone(),
            branch_id: self.actor.branch_id.clone(),
            department_id: self.actor.department_id.clone(),
            permissions: self.actor.permissions.clone(),
            modules: self.actor.modules.clone(),
            expires_at: self.actor.expires_at,
        }
    }
}

impl OperationsSourceVisibility for PgOperationsSourceVisibility {
    type Error = Error;

    fn visible<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        row: &'a QueueException,
    ) -> OperationsReadFuture<'a, Option<SourceView>, Self::Error> {
        Box::pin(async move {
            if !gate(&self.actor, &row.source_kind) {
                return Ok(None);
            }
            // Only the owner-local kind can be proven in this crate; every
            // other kind fails closed (hidden) per the module table above.
            if row.source_kind != "staff_task" {
                return Ok(None);
            }
            if row.company_id != self.actor.company_id {
                return Ok(None);
            }
            let Some(connection) = unit else {
                return Err(BusinessError::new(
                    FailureKind::Unavailable,
                    "OPERATIONS_SOURCE_UNAVAILABLE",
                    "The Operations source visibility port requires the caller unit.",
                )
                .into());
            };
            let actor = self.staff_actor();
            let Some(task) = crate::adapters::staff_tasks::read_staff_task(
                &mut *connection,
                &actor,
                &row.source_id,
                self.now,
            )
            .await?
            else {
                return Ok(None);
            };
            let company =
                CompanyId::new(self.actor.company_id.clone()).map_err(PgTransactionError::Business)?;
            let participant = crate::adapters::record_source::read_social_task_source(
                &mut *connection,
                &company,
                &row.source_id,
                &self.actor.user_id,
                self.now,
            )
            .await?;
            match participant {
                Some(source) if source.preview_participant => Ok(Some(staff_task_view(&task))),
                _ => Ok(None),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{PgOperationsSourceVisibility, encode_component, gate, staff_task_view};
    use crate::domain::queue_read::OperationsReadActor;
    use crate::domain::staff_tasks::TaskRow;

    fn actor(permissions: &[&str], modules: &[&str], department: Option<&str>) -> OperationsReadActor {
        OperationsReadActor {
            user_id: "user".into(),
            company_id: "company".into(),
            branch_id: Some("branch".into()),
            department_id: department.map(str::to_owned),
            permissions: permissions.iter().map(|v| (*v).to_owned()).collect(),
            modules: modules.iter().map(|v| (*v).to_owned()).collect(),
            expires_at: 10_000,
        }
    }

    #[test]
    fn gates_match_visible_source_record_permissions_modules_and_department_rules() {
        let full = actor(
            &["records.read", "commerce.read", "pos.read", "pms.read"],
            &["operations", "assets", "field_service", "maintenance"],
            None,
        );
        for kind in [
            "staff_task",
            "commerce_order",
            "support_ticket",
            "field_service_order",
            "pos_sale",
            "pms_record",
            "asset",
            "maintenance_plan",
            "maintenance_work",
        ] {
            assert!(gate(&full, kind), "{kind} must pass with full grants");
        }
        assert!(!gate(&full, "unknown_kind"));

        // Missing the per-kind permission hides regardless of modules.
        let no_records = actor(&["commerce.read"], &["assets"], None);
        assert!(!gate(&no_records, "staff_task"));
        assert!(!gate(&no_records, "asset"));
        assert!(!gate(&no_records, "field_service_order"));
        assert!(!gate(&no_records, "maintenance_work"));
        // support_ticket has no application-layer permission gate.
        assert!(gate(&no_records, "support_ticket"));

        // Missing the owning module hides module-gated kinds.
        let no_module = actor(&["records.read"], &["operations"], None);
        assert!(!gate(&no_module, "asset"));
        assert!(!gate(&no_module, "field_service_order"));
        assert!(!gate(&no_module, "maintenance_plan"));
        assert!(gate(&no_module, "staff_task"));

        // Department-selected actors never resolve pos_sale / pms_record.
        let department = actor(
            &["pos.read", "pms.read", "records.read"],
            &["operations"],
            Some("department"),
        );
        assert!(!gate(&department, "pos_sale"));
        assert!(!gate(&department, "pms_record"));
        assert!(gate(&department, "staff_task"));
    }

    #[test]
    fn staff_task_href_is_uri_encoded_and_label_matches_source_record_policy() {
        assert_eq!(encode_component("task-1"), "task-1");
        assert_eq!(encode_component("a/b c?d"), "a%2Fb%20c%3Fd");
        assert_eq!(encode_component("é"), "%C3%A9");
        let task = TaskRow {
            id: "task 1".into(),
            company_id: "company".into(),
            branch_id: Some("branch".into()),
            department_id: None,
            title: "Visible task".into(),
            description: String::new(),
            creator_user_id: "maker".into(),
            assignee_user_id: "user".into(),
            due_at: None,
            project_id: None,
            source_post_id: None,
            start_approvers_json: "[]".into(),
            completion_approvers_json: "[]".into(),
            state: "ready".into(),
            blocked_reason: None,
            revision: 1,
            version: 3,
            template_id: None,
            template_version: None,
            schedule_id: None,
            occurrence_at: None,
            completion_note: String::new(),
            active_delegation_id: None,
            active_delegate_user_id: None,
            active_delegate_name: None,
            active_delegate_expires_at: None,
            active_delegate_reason: None,
            active_delegate_version: None,
            created_at: 0,
            updated_at: 0,
        };
        let view = staff_task_view(&task);
        assert_eq!(view.kind, "staff_task");
        assert_eq!(view.href, "/staff-tasks/task%201");
        assert_eq!(view.label, "Task · Visible task");
        assert_eq!(view.version, 3);
        assert_eq!(view.status, "ready");
        // Constructor keeps the actor/assignment/now snapshot for lending.
        let port = PgOperationsSourceVisibility::new(
            &actor(&["records.read"], &["operations"], None),
            "assignment-1",
            42,
        );
        assert_eq!(port.assignment_id, "assignment-1");
        assert_eq!(port.now, 42);
    }
}
