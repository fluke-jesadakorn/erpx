//! Pure parity for the retained Work intake and Work review reads.
//!
//! Mirrors `platform/workplace/.../work/intake/route.ts`,
//! `.../work/review/route.ts` and the owner application composition in
//! `application/work-review.ts`: the intake capability gate and kind
//! branches, the review source validation, per-kind fact/evidence
//! assembly, approval and flow step merging, the version conflict and
//! the reason minimums. The caller supplies already-authorized owner
//! port facts (expense, leave, task, request, flow, people); this
//! module opens no transaction, reads no session and grants nothing.

use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, future::Future, pin::Pin};

pub type WorkReviewFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// `workReviewKinds` in the retained UI contract, in declaration order.
pub const REVIEW_KINDS: [&str; 6] = [
    "purchase_request",
    "service_request",
    "equipment_request",
    "expense",
    "leave",
    "staff_task",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewKind {
    PurchaseRequest,
    ServiceRequest,
    EquipmentRequest,
    Expense,
    Leave,
    StaffTask,
}

impl ReviewKind {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "purchase_request" => Self::PurchaseRequest,
            "service_request" => Self::ServiceRequest,
            "equipment_request" => Self::EquipmentRequest,
            "expense" => Self::Expense,
            "leave" => Self::Leave,
            "staff_task" => Self::StaffTask,
            _ => return None,
        })
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PurchaseRequest => "purchase_request",
            Self::ServiceRequest => "service_request",
            Self::EquipmentRequest => "equipment_request",
            Self::Expense => "expense",
            Self::Leave => "leave",
            Self::StaffTask => "staff_task",
        }
    }

    /// Workspace segment from `getWorkReview`: expense -> `expenses`,
    /// leave -> `tasks/people_payroll`, staff_task -> `staff-tasks`,
    /// every request kind -> `requests`.
    const fn href_segment(self) -> &'static str {
        match self {
            Self::Expense => "expenses",
            Self::Leave => "tasks/people_payroll",
            Self::StaffTask => "staff-tasks",
            Self::PurchaseRequest | Self::ServiceRequest | Self::EquipmentRequest => "requests",
        }
    }

    /// Kind handed to `resolveFlow`: request kinds collapse to
    /// `"request"`, the rest keep their review kind.
    const fn flow_kind(self) -> &'static str {
        match self {
            Self::PurchaseRequest | Self::ServiceRequest | Self::EquipmentRequest => "request",
            Self::Expense => "expense",
            Self::Leave => "leave",
            Self::StaffTask => "staff_task",
        }
    }
}

/// `sourceRecordLabel` for the six review kinds, with the retained
/// fallback (underscores to spaces, first letter upper-cased).
pub fn source_record_label(kind: &str) -> String {
    match kind {
        "staff_task" => "Task".to_owned(),
        "purchase_request" => "Purchase request".to_owned(),
        "service_request" => "Service request".to_owned(),
        "equipment_request" => "Equipment request".to_owned(),
        "expense" => "Expense".to_owned(),
        "leave" => "Leave".to_owned(),
        other => {
            let spaced = other.replace('_', " ");
            let mut chars = spaced.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => spaced,
            }
        }
    }
}

fn review_source_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::InvalidInput,
        "REVIEW_SOURCE_INVALID",
        "Choose a supported source record.",
    )
}

/// Route validation, applied before any actor resolution exactly as in
/// `work/review/route.ts`: a missing/overlong id or an unsupported kind
/// is a 422 `REVIEW_SOURCE_INVALID`. Length is the JS string length
/// (UTF-16 code units).
pub fn validate_review_source(
    kind: Option<&str>,
    id: Option<&str>,
) -> Result<(ReviewKind, String), BusinessError> {
    let (Some(kind), Some(id)) = (kind, id) else {
        return Err(review_source_invalid());
    };
    if id.is_empty() || id.encode_utf16().count() > 180 {
        return Err(review_source_invalid());
    }
    let parsed = ReviewKind::parse(kind).ok_or_else(review_source_invalid)?;
    Ok((parsed, id.to_owned()))
}

/// `minorToDecimal(value)` at the retained scale of 2.
pub fn minor_to_decimal(value: i64) -> String {
    let negative = value < 0;
    let absolute = value.unsigned_abs();
    format!(
        "{}{}.{}",
        if negative { "-" } else { "" },
        absolute / 100,
        format!("{:02}", absolute % 100)
    )
}

/// Percent-encode one path segment like JS `encodeURIComponent`.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let unescaped = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unescaped {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The intake branch selected after the capability gate, with the
/// requested kind echoed into the response payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntakeBranch {
    Expense,
    Leave,
    RequestPage,
}

/// `work/intake/route.ts`: a kind outside `creation` is a 403
/// `INTAKE_FORBIDDEN`; a created kind with no intake branch (for
/// example `equipment_request` or `task`) is a 422 `INTAKE_KIND`.
pub fn intake_branch(
    creation: &[String],
    kind: Option<&str>,
) -> Result<(IntakeBranch, String), BusinessError> {
    let permitted = kind.is_some_and(|value| creation.iter().any(|c| c == value));
    if !permitted {
        return Err(BusinessError::new(
            FailureKind::Forbidden,
            "INTAKE_FORBIDDEN",
            "This action is unavailable in your current role.",
        ));
    }
    let kind = kind.unwrap_or_default();
    let branch = match kind {
        "expense" => IntakeBranch::Expense,
        "leave" => IntakeBranch::Leave,
        "purchase_request" | "service_request" => IntakeBranch::RequestPage,
        _ => {
            return Err(BusinessError::new(
                FailureKind::InvalidInput,
                "INTAKE_KIND",
                "Choose a supported request type.",
            ));
        }
    };
    Ok((branch, kind.to_owned()))
}

pub fn intake_expense_data(kind: &str, options: Value) -> Value {
    json!({"kind": kind, "options": options})
}

pub fn intake_request_data(kind: &str, options: Value) -> Value {
    json!({"kind": kind, "options": options})
}

pub fn intake_leave_data(
    kind: &str,
    summary: Value,
    work_context: String,
    company_id: &str,
    user_id: &str,
    assignment_id: &str,
) -> Value {
    json!({
        "kind": kind,
        "summary": summary,
        "workContext": work_context,
        "companyId": company_id,
        "userId": user_id,
        "assignmentId": assignment_id,
    })
}

/// Actor fields hashed by `workforcePresentationContext` (people-payroll
/// presentation): holding, company, branch, department, user,
/// assignment, role, authority and the three IAM versions.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WorkforcePresentationFacts {
    pub holding_id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub user_id: String,
    pub assignment_id: String,
    pub role: String,
    pub authority: Option<Value>,
    pub identity_version: Option<Value>,
    pub role_revision: Option<Value>,
    pub hr_appointment_version: Option<Value>,
}

fn js_string(value: &str) -> String {
    serde_json::to_string(&Value::String(value.to_owned())).unwrap_or_else(|_| "\"\"".into())
}

fn js_value(value: &Option<Value>) -> String {
    match value {
        None => "null".to_owned(),
        Some(Value::String(text)) => js_string(text),
        Some(other) => other.to_string(),
    }
}

fn js_optional(value: &Option<String>) -> String {
    match value {
        None => "null".to_owned(),
        Some(text) => js_string(text),
    }
}

/// SHA-256 hex of the JS `JSON.stringify([...])` actor tuple, matching
/// `workforcePresentationContext` byte for byte for scalar fields.
pub fn workforce_presentation_context(facts: &WorkforcePresentationFacts) -> String {
    let tuple = [
        js_string(&facts.holding_id),
        js_string(&facts.company_id),
        js_optional(&facts.branch_id),
        js_optional(&facts.department_id),
        js_string(&facts.user_id),
        js_string(&facts.assignment_id),
        js_string(&facts.role),
        js_value(&facts.authority),
        js_value(&facts.identity_version),
        js_value(&facts.role_revision),
        js_value(&facts.hr_appointment_version),
    ]
    .join(",");
    let digest = Sha256::digest(format!("[{tuple}]").as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// One step of the workflow `ApprovalView` projection.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ApprovalStepFact {
    pub stage: Option<String>,
    pub authority: String,
    pub approver_name: Option<String>,
    pub state: String,
    pub ordinal: i64,
}

/// The approval projection carried by expense, leave and task details.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ApprovalViewFact {
    pub steps: Vec<ApprovalStepFact>,
    pub blocked_reason: Option<String>,
    pub current_approver_name: Option<String>,
    pub current_approver_ordinal: Option<i64>,
}

/// One evidence attachment row across the detail ports.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AttachmentFact {
    pub id: String,
    pub original_name: String,
    pub media_type: Option<String>,
    pub bytes: i64,
    pub set_id: Option<String>,
    pub preview_available: bool,
}

/// `expenseDetail` row fields read by the review assembly.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExpenseDetailFact {
    pub merchant: Option<String>,
    pub legal_name: Option<String>,
    pub status: String,
    pub version: i64,
    pub business_purpose: Option<String>,
    pub description: Option<String>,
    pub currency: String,
    pub amount_minor: i64,
    pub tax_minor: i64,
    pub expense_date: Option<String>,
    pub request_kind: String,
    pub workflow_stage: String,
    pub attachments: Vec<AttachmentFact>,
    pub approval: Option<ApprovalViewFact>,
    pub permitted_actions: Vec<String>,
}

/// `getLeave` row fields read by the review assembly. Unit values are
/// pre-rendered with JS `String(...)` semantics by the port.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LeaveDetailFact {
    pub number: String,
    pub created_by: String,
    pub state: String,
    pub version: i64,
    pub handover_note: String,
    pub leave_type_name: Option<String>,
    pub start_date: String,
    pub end_date: Option<String>,
    pub requested_units: String,
    pub cancellation_state: String,
    pub approval: Option<ApprovalViewFact>,
    pub permitted_actions: Vec<String>,
}

/// `taskDetail` fields read by the review assembly.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TaskDetailFact {
    pub title: String,
    pub creator_name: String,
    pub state: String,
    pub version: i64,
    pub description: String,
    pub assignee_name: String,
    pub project_title: Option<String>,
    pub completion_note: Option<String>,
    pub attachments: Vec<AttachmentFact>,
    pub approval: Option<ApprovalViewFact>,
    pub permitted_actions: Vec<String>,
    pub blocked_reason: Option<String>,
}

/// One requested line of the native employee-request detail.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RequestItemFact {
    pub description: String,
    pub quantity: String,
    pub unit: Option<String>,
    pub estimated_cost: Option<String>,
}

/// Native employee-request detail fields read by the review assembly.
/// `approval_json` is the stored route document, parsed here exactly
/// as the TS composition parses it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RequestDetailFact {
    pub kind: String,
    pub title: String,
    pub requester_user_id: String,
    pub state: String,
    pub version: i64,
    pub description: String,
    pub impact: String,
    pub needed_date: Option<String>,
    pub currency: String,
    pub blocked_reason: Option<String>,
    pub responsible_queue: String,
    pub next_action: String,
    pub items: Vec<RequestItemFact>,
    pub attachments: Vec<AttachmentFact>,
    pub actions: Vec<String>,
    pub approval_json: String,
}

/// One `resolveFlow` step; `primary_name` is `primary?.name`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FlowStepFact {
    pub action: String,
    pub primary_name: Option<String>,
    pub team_name: String,
    pub status: String,
}

/// The `resolveFlow` projection read by the review assembly.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FlowFact {
    pub record_version: i64,
    pub steps: Vec<FlowStepFact>,
    pub current_action: Option<String>,
    pub next: Option<FlowStepFact>,
}

/// One `routePeople` result row.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RoutePersonFact {
    pub user_id: String,
    pub legal_name: String,
}

/// Owner detail ports mirroring `WorkReviewUnit` in the TS adapter.
/// The composition supplies the actor, cookie and Holding unit; the
/// retained people reads are implemented over PostgreSQL in
/// `adapters::work_intake_review_postgres`.
pub trait WorkReviewPorts: Send + Sync {
    fn expense<'a>(&'a self, id: &'a str) -> WorkReviewFuture<'a, ExpenseDetailFact>;
    fn leave<'a>(&'a self, id: &'a str) -> WorkReviewFuture<'a, LeaveDetailFact>;
    fn leave_evidence<'a>(&'a self, id: &'a str) -> WorkReviewFuture<'a, Vec<AttachmentFact>>;
    fn task<'a>(&'a self, id: &'a str) -> WorkReviewFuture<'a, TaskDetailFact>;
    fn request<'a>(&'a self, id: &'a str) -> WorkReviewFuture<'a, RequestDetailFact>;
    fn flow<'a>(&'a self, flow_kind: &'a str, id: &'a str) -> WorkReviewFuture<'a, FlowFact>;
    fn route_people<'a>(
        &'a self,
        company_id: &'a str,
        user_ids: &'a [String],
    ) -> WorkReviewFuture<'a, Vec<RoutePersonFact>>;
    fn requester<'a>(
        &'a self,
        company_id: &'a str,
        user_id: &'a str,
    ) -> WorkReviewFuture<'a, Option<String>>;
}

fn fact(label: &str, value: String) -> Value {
    json!({"label": label, "value": value})
}

fn truthy(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|text| !text.is_empty())
}

fn evidence_value(base: &str, href: &str, file: &AttachmentFact, fragment: &str) -> Value {
    json!({
        "name": file.original_name,
        "href": format!("{href}#{fragment}"),
        "contentHref": format!("/api/v1{base}/attachments/{}/content", file.id),
        "previewHref": format!("/api/v1{base}/attachments/{}/content?variant=preview", file.id),
        "mediaType": file.media_type.clone().unwrap_or_default(),
        "bytes": file.bytes,
    })
}

/// `attachmentContentUrl(base, id, variant)` server-side: the Files
/// attachment-links content path under the workspace API base.
fn attachment_content_url(base: &str, id: &str, variant: &str) -> String {
    format!(
        "/api/v1{base}/attachment-links/{}/content?variant={variant}",
        encode_uri_component(id)
    )
}

fn is_protected(error: &BusinessError) -> bool {
    matches!(error.kind, FailureKind::Forbidden | FailureKind::NotFound)
}

/// Saved approval route steps parsed from `approval_json`.
struct SavedRouteStep {
    stage: Option<String>,
    authority: String,
    user_id: String,
}

fn saved_route(approval_json: &str) -> Result<(Vec<SavedRouteStep>, i64), BusinessError> {
    let parsed: Value = serde_json::from_str(approval_json).map_err(|_| {
        BusinessError::new(
            FailureKind::Unavailable,
            "REVIEW_SOURCE_UNAVAILABLE",
            "This record changed while the review was loading. Reload and review its current version.",
        )
    })?;
    let current = parsed
        .get("currentStep")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let steps = parsed
        .get("route")
        .and_then(|route| route.get("steps"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| SavedRouteStep {
                    stage: item.get("stage").and_then(Value::as_str).map(str::to_owned),
                    authority: item
                        .get("authority")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    user_id: item
                        .get("userId")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok((steps, current))
}

/// `createWorkReview(...).getWorkReview` over the owner ports. `base`
/// is `workspaceBase(publicScope(actor))` supplied by the authorized
/// composition context; `company_id` scopes the people ports.
#[allow(unused_assignments)]
pub async fn assemble_work_review(
    ports: &dyn WorkReviewPorts,
    base: &str,
    company_id: &str,
    kind: ReviewKind,
    id: &str,
) -> Result<Value, BusinessError> {
    let href = format!(
        "{base}/{}/{}",
        kind.href_segment(),
        encode_uri_component(id)
    );
    let mut source = Map::from_iter([
        ("kind".to_owned(), json!(kind.as_str())),
        ("id".to_owned(), json!(id)),
        ("href".to_owned(), json!(href)),
        (
            "label".to_owned(),
            json!(source_record_label(kind.as_str())),
        ),
    ]);
    let mut title = String::new();
    let mut requester = String::new();
    let mut status = String::new();
    let mut version: i64 = 0;
    let mut description = String::new();
    let mut facts: Vec<Value> = Vec::new();
    let mut evidence: Vec<Value> = Vec::new();
    let mut evidence_message: Option<String> = None;
    let mut steps: Vec<Value> = Vec::new();
    let mut current_step = String::new();
    let mut next_step = String::new();
    let mut blocker: Option<String> = None;
    let mut full_review_reason: Option<String> = None;
    let mut actions: Vec<String> = Vec::new();
    let mut approval: Option<ApprovalViewFact> = None;
    let mut requester_id = String::new();

    match kind {
        ReviewKind::Expense => {
            let detail = ports.expense(id).await?;
            let row = &detail;
            title = truthy(&row.merchant).unwrap_or("Expense claim").to_owned();
            requester = truthy(&row.legal_name).unwrap_or("Claimant").to_owned();
            status = row.status.clone();
            version = row.version;
            description = row
                .business_purpose
                .clone()
                .or_else(|| row.description.clone())
                .unwrap_or_default();
            facts = vec![
                fact(
                    "Amount",
                    format!(
                        "{} {}",
                        row.currency,
                        minor_to_decimal(row.amount_minor + row.tax_minor)
                    ),
                ),
                fact(
                    "Expense date",
                    row.expense_date.clone().unwrap_or_else(|| "—".into()),
                ),
                fact(
                    "Settlement",
                    if row.request_kind == "payment" {
                        "Company must pay"
                    } else {
                        "Employee reimbursement"
                    }
                    .to_owned(),
                ),
            ];
            evidence = row
                .attachments
                .iter()
                .map(|file| evidence_value(base, &href, file, "attachments"))
                .collect();
            approval = detail.approval.clone();
            actions = detail.permitted_actions.clone();
            if [
                "accounts_review",
                "accounts_approval",
                "gl_posting",
                "payment",
            ]
            .contains(&row.workflow_stage.as_str())
            {
                full_review_reason = Some(
                    "Review accounting details and payment evidence in the full expense workspace."
                        .into(),
                );
                actions = Vec::new();
            }
        }
        ReviewKind::Leave => {
            let row = ports.leave(id).await?;
            title = row.number.clone();
            requester_id = row.created_by.clone();
            status = row.state.clone();
            version = row.version;
            description = row.handover_note.clone();
            facts = vec![
                fact(
                    "Leave type",
                    row.leave_type_name
                        .clone()
                        .unwrap_or_else(|| "Leave".into()),
                ),
                fact(
                    "Dates",
                    format!(
                        "{} → {}",
                        row.start_date,
                        row.end_date
                            .clone()
                            .unwrap_or_else(|| row.start_date.clone())
                    ),
                ),
                fact("Requested units", row.requested_units.clone()),
            ];
            approval = row.approval.clone();
            actions = row.permitted_actions.clone();
            match ports.leave_evidence(id).await {
                Ok(files) => {
                    evidence = files
                        .iter()
                        .map(|file| {
                            let mut item = Map::from_iter([
                                ("name".to_owned(), json!(file.original_name)),
                                ("href".to_owned(), json!(format!("{href}#evidence"))),
                                (
                                    "contentHref".to_owned(),
                                    json!(if file.set_id.is_some() {
                                        attachment_content_url(base, &file.id, "original")
                                    } else {
                                        format!("/api/v1{base}/attachments/{}/content", file.id)
                                    }),
                                ),
                            ]);
                            if file.preview_available {
                                item.insert(
                                    "previewHref".into(),
                                    json!(if file.set_id.is_some() {
                                        attachment_content_url(base, &file.id, "preview")
                                    } else {
                                        format!(
                                            "/api/v1{base}/attachments/{}/content?variant=preview",
                                            file.id
                                        )
                                    }),
                                );
                            }
                            item.insert(
                                "mediaType".into(),
                                json!(file.media_type.clone().unwrap_or_default()),
                            );
                            item.insert("bytes".into(), json!(file.bytes));
                            Value::Object(item)
                        })
                        .collect();
                }
                Err(error) if is_protected(&error) => {
                    evidence_message = Some(
                        "Protected leave evidence is available only to authorized readers.".into(),
                    );
                }
                Err(error) => return Err(error),
            }
            if row.cancellation_state == "pending_review" {
                full_review_reason =
                    Some("Review this leave cancellation in its full workspace.".into());
                actions = Vec::new();
            }
        }
        ReviewKind::StaffTask => {
            let detail = ports.task(id).await?;
            let row = &detail;
            title = row.title.clone();
            requester = row.creator_name.clone();
            status = row.state.clone();
            version = row.version;
            description = row.description.clone();
            facts = vec![
                fact("Assigned to", row.assignee_name.clone()),
                fact(
                    "Project",
                    row.project_title
                        .clone()
                        .unwrap_or_else(|| "Standalone task".into()),
                ),
            ];
            if let Some(note) = truthy(&row.completion_note) {
                facts.push(fact("Completion evidence", note.to_owned()));
            }
            evidence = row
                .attachments
                .iter()
                .map(|file| evidence_value(base, &href, file, "attachments"))
                .collect();
            approval = detail.approval.clone();
            actions = detail.permitted_actions.clone();
            blocker = detail.blocked_reason.clone();
        }
        ReviewKind::PurchaseRequest | ReviewKind::ServiceRequest | ReviewKind::EquipmentRequest => {
            let detail = ports.request(id).await?;
            let row = &detail;
            if format!("{}_request", row.kind) != kind.as_str() {
                return Err(BusinessError::new(
                    FailureKind::NotFound,
                    "NOT_FOUND",
                    "Request not found.",
                ));
            }
            title = row.title.clone();
            requester_id = row.requester_user_id.clone();
            status = row.state.clone();
            version = row.version;
            description = row.description.clone();
            blocker = detail.blocked_reason.clone();
            current_step = detail.responsible_queue.clone();
            next_step = detail.next_action.clone();
            facts = vec![
                fact("Impact", row.impact.clone()),
                fact(
                    "Needed by",
                    row.needed_date.clone().unwrap_or_else(|| "—".into()),
                ),
            ];
            for item in &row.items {
                facts.push(fact(
                    if item.description.is_empty() {
                        "Requested item"
                    } else {
                        &item.description
                    },
                    format!(
                        "{} {} · {} {}",
                        item.quantity,
                        item.unit.clone().unwrap_or_else(|| "each".into()),
                        row.currency,
                        truthy(&item.estimated_cost).unwrap_or("Cost needed")
                    ),
                ));
            }
            evidence = row
                .attachments
                .iter()
                .map(|file| evidence_value(base, &href, file, "attachments"))
                .collect();
            actions = detail.actions.clone();
            let (route_steps, saved_current) = saved_route(&row.approval_json)?;
            let people = if route_steps.is_empty() {
                Vec::new()
            } else {
                let user_ids: Vec<String> = route_steps
                    .iter()
                    .map(|step| step.user_id.clone())
                    .collect();
                ports.route_people(company_id, &user_ids).await?
            };
            let names: BTreeMap<String, String> = people
                .into_iter()
                .map(|person| (person.user_id, person.legal_name))
                .collect();
            steps = route_steps
                .iter()
                .enumerate()
                .map(|(index, step)| {
                    let label = step
                        .stage
                        .clone()
                        .unwrap_or_else(|| step.authority.clone())
                        .replace('_', " ");
                    let state = if (index as i64) < saved_current {
                        "recorded"
                    } else if (index as i64) == saved_current {
                        "current"
                    } else {
                        "upcoming"
                    };
                    json!({
                        "label": label,
                        "person": names.get(&step.user_id).cloned().unwrap_or_else(|| "Named reviewer".into()),
                        "state": state,
                    })
                })
                .collect();
            if detail.responsible_queue == "Accounting preparation" {
                full_review_reason = Some(
                    "Prepare the accounting and spending details in the full request workspace."
                        .into(),
                );
                actions = Vec::new();
            }
        }
    }

    if !requester_id.is_empty() {
        requester = ports
            .requester(company_id, &requester_id)
            .await?
            .unwrap_or_else(|| "Company member".into());
    }
    if let Some(view) = &approval {
        steps = view
            .steps
            .iter()
            .map(|step| {
                json!({
                    "label": step.stage.clone().map(|stage| stage.replace('_', " ")).unwrap_or_else(|| format!("{} review", step.authority)),
                    "person": step.approver_name.clone().unwrap_or_else(|| "Named approver".into()),
                    "state": step.state,
                })
            })
            .collect();
        if view.blocked_reason.is_some() {
            blocker = view.blocked_reason.clone();
        }
        current_step = view
            .current_approver_name
            .clone()
            .unwrap_or_else(|| "No active review".into());
        let current_ordinal = view.current_approver_ordinal.unwrap_or(i64::MAX);
        next_step = view
            .steps
            .iter()
            .find(|step| step.ordinal > current_ordinal)
            .and_then(|step| step.approver_name.clone())
            .unwrap_or_else(|| "Continue the source workflow after this review".into());
    }

    let flow = ports.flow(kind.flow_kind(), id).await?;
    if flow.record_version != version {
        return Err(BusinessError::new(
            FailureKind::Conflict,
            "VERSION_CONFLICT",
            "This record changed while the review was loading. Reload and review its current version.",
        ));
    }
    if steps.is_empty() {
        steps = flow
            .steps
            .iter()
            .map(|step| {
                json!({
                    "label": step.action,
                    "person": step.primary_name.clone().unwrap_or_else(|| step.team_name.clone()),
                    "state": step.status,
                })
            })
            .collect();
    }
    if current_step.is_empty() {
        current_step = flow
            .current_action
            .clone()
            .unwrap_or_else(|| "No active review".into());
    }
    if let Some(next) = &flow.next {
        next_step = format!(
            "{} · {}",
            next.action,
            next.primary_name
                .clone()
                .unwrap_or_else(|| next.team_name.clone())
        );
    } else if next_step.is_empty() {
        next_step = "Continue in the source workspace".into();
    }
    source.insert("version".into(), json!(version));

    let permitted: Vec<Value> = actions
        .iter()
        .filter(|action| ["approve", "reject", "return"].contains(&action.as_str()))
        .map(|action| json!(action))
        .collect();
    let reason_minimum = json!({
        "approve": if kind == ReviewKind::Leave { 0 } else if kind == ReviewKind::Expense { 3 } else { 2 },
        "reject": if kind == ReviewKind::Expense { 3 } else { 2 },
        "return": 2,
    });

    let mut out = Map::from_iter([
        ("source".to_owned(), Value::Object(source)),
        ("title".to_owned(), json!(title)),
        ("requester".to_owned(), json!(requester)),
        ("status".to_owned(), json!(status)),
        ("version".to_owned(), json!(version)),
        ("description".to_owned(), json!(description)),
        ("facts".to_owned(), json!(facts)),
        ("evidence".to_owned(), json!(evidence)),
        ("steps".to_owned(), json!(steps)),
        ("currentStep".to_owned(), json!(current_step)),
        ("nextStep".to_owned(), json!(next_step)),
        ("blocker".to_owned(), json!(blocker)),
        ("permittedActions".to_owned(), json!(permitted.clone())),
        (
            "actionKind".to_owned(),
            json!(if permitted.is_empty() {
                "work"
            } else {
                "approval"
            }),
        ),
        ("reasonMinimum".to_owned(), reason_minimum),
    ]);
    if let Some(reason) = full_review_reason {
        out.insert("fullReviewReason".into(), json!(reason));
    }
    if let Some(message) = evidence_message {
        out.insert("evidenceMessage".into(), json!(message));
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block_on<F: Future>(future: F) -> F::Output {
        // Minimal executor for the in-memory fake ports.
        use std::{
            sync::{Arc, Mutex},
            task::{Context, Poll, Wake, Waker},
        };
        struct Signal(Arc<Mutex<()>>);
        impl Wake for Signal {
            fn wake(self: Arc<Self>) {
                drop(self.0.lock());
            }
        }
        let waker = Waker::from(Arc::new(Signal(Arc::new(Mutex::new(())))));
        let mut cx = Context::from_waker(&waker);
        let mut future = Box::pin(future);
        loop {
            match future.as_mut().poll(&mut cx) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[derive(Default)]
    struct FakePorts {
        expense: Option<ExpenseDetailFact>,
        leave: Option<LeaveDetailFact>,
        leave_evidence_error: Option<BusinessError>,
        task: Option<TaskDetailFact>,
        request: Option<RequestDetailFact>,
        flow: Option<FlowFact>,
        people: Vec<RoutePersonFact>,
        requester_name: Option<String>,
    }

    impl WorkReviewPorts for FakePorts {
        fn expense<'a>(&'a self, _id: &'a str) -> WorkReviewFuture<'a, ExpenseDetailFact> {
            Box::pin(async move { Ok(self.expense.clone().unwrap_or_default()) })
        }
        fn leave<'a>(&'a self, _id: &'a str) -> WorkReviewFuture<'a, LeaveDetailFact> {
            Box::pin(async move { Ok(self.leave.clone().unwrap_or_default()) })
        }
        fn leave_evidence<'a>(&'a self, _id: &'a str) -> WorkReviewFuture<'a, Vec<AttachmentFact>> {
            Box::pin(async move {
                match &self.leave_evidence_error {
                    Some(error) => Err(BusinessError::new(error.kind, error.code, error.message)),
                    None => Ok(vec![AttachmentFact {
                        id: "file-1".into(),
                        original_name: "note.pdf".into(),
                        media_type: Some("application/pdf".into()),
                        bytes: 42,
                        set_id: Some("set-1".into()),
                        preview_available: true,
                    }]),
                }
            })
        }
        fn task<'a>(&'a self, _id: &'a str) -> WorkReviewFuture<'a, TaskDetailFact> {
            Box::pin(async move { Ok(self.task.clone().unwrap_or_default()) })
        }
        fn request<'a>(&'a self, _id: &'a str) -> WorkReviewFuture<'a, RequestDetailFact> {
            Box::pin(async move { Ok(self.request.clone().unwrap_or_default()) })
        }
        fn flow<'a>(&'a self, _kind: &'a str, _id: &'a str) -> WorkReviewFuture<'a, FlowFact> {
            Box::pin(async move { Ok(self.flow.clone().unwrap_or_default()) })
        }
        fn route_people<'a>(
            &'a self,
            _company: &'a str,
            _ids: &'a [String],
        ) -> WorkReviewFuture<'a, Vec<RoutePersonFact>> {
            Box::pin(async move { Ok(self.people.clone()) })
        }
        fn requester<'a>(
            &'a self,
            _company: &'a str,
            _user: &'a str,
        ) -> WorkReviewFuture<'a, Option<String>> {
            Box::pin(async move { Ok(self.requester_name.clone()) })
        }
    }

    fn flow(version: i64) -> FlowFact {
        FlowFact {
            record_version: version,
            steps: vec![FlowStepFact {
                action: "Review".into(),
                primary_name: Some("Pat".into()),
                team_name: "Ops".into(),
                status: "current".into(),
            }],
            current_action: Some("Review".into()),
            next: None,
        }
    }

    #[test]
    fn review_source_validation_matches_the_route() {
        assert!(validate_review_source(Some("expense"), Some("e1")).is_ok());
        for (kind, id) in [
            (None, Some("e1")),
            (Some("expense"), None),
            (Some("expense"), Some("")),
            (Some("expense"), Some(&"x".repeat(181))),
            (Some("task"), Some("e1")),
            (Some("purchase"), Some("e1")),
        ] {
            let error = validate_review_source(kind, id).unwrap_err();
            assert_eq!(error.code, "REVIEW_SOURCE_INVALID");
            assert_eq!(error.kind, FailureKind::InvalidInput);
        }
        assert_eq!(
            validate_review_source(Some("staff_task"), Some("t1"))
                .unwrap()
                .0,
            ReviewKind::StaffTask
        );
    }

    #[test]
    fn intake_gate_and_branches_match_the_route() {
        let creation = vec![
            "expense".to_owned(),
            "leave".to_owned(),
            "equipment_request".to_owned(),
        ];
        assert_eq!(
            intake_branch(&creation, Some("expense")).unwrap().0,
            IntakeBranch::Expense
        );
        assert_eq!(
            intake_branch(&creation, Some("leave")).unwrap().0,
            IntakeBranch::Leave
        );
        let forbidden = intake_branch(&creation, Some("task")).unwrap_err();
        assert_eq!(forbidden.code, "INTAKE_FORBIDDEN");
        assert_eq!(forbidden.kind, FailureKind::Forbidden);
        let missing = intake_branch(&creation, None).unwrap_err();
        assert_eq!(missing.code, "INTAKE_FORBIDDEN");
        let unsupported = intake_branch(&creation, Some("equipment_request")).unwrap_err();
        assert_eq!(unsupported.code, "INTAKE_KIND");
        assert_eq!(unsupported.kind, FailureKind::InvalidInput);
    }

    #[test]
    fn minor_decimal_and_labels_match_ts() {
        assert_eq!(minor_to_decimal(0), "0.00");
        assert_eq!(minor_to_decimal(5), "0.05");
        assert_eq!(minor_to_decimal(123456), "1234.56");
        assert_eq!(minor_to_decimal(-250), "-2.50");
        assert_eq!(source_record_label("purchase_request"), "Purchase request");
        assert_eq!(source_record_label("some_thing"), "Some thing");
        assert_eq!(encode_uri_component("a b/c?d"), "a%20b%2Fc%3Fd");
    }

    #[test]
    fn workforce_context_is_the_actor_tuple_hash() {
        let facts = WorkforcePresentationFacts {
            holding_id: "h1".into(),
            company_id: "c1".into(),
            user_id: "u1".into(),
            assignment_id: "a1".into(),
            role: "staff".into(),
            ..Default::default()
        };
        let expected = {
            let text = "[\"h1\",\"c1\",null,null,\"u1\",\"a1\",\"staff\",null,null,null,null]";
            let digest = Sha256::digest(text.as_bytes());
            digest
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        assert_eq!(workforce_presentation_context(&facts), expected);
    }

    #[test]
    fn expense_review_blocks_actions_at_accounting_stages() {
        let ports = FakePorts {
            expense: Some(ExpenseDetailFact {
                merchant: Some("Cafe".into()),
                legal_name: Some("Ann".into()),
                status: "pending".into(),
                version: 3,
                currency: "THB".into(),
                amount_minor: 10000,
                tax_minor: 700,
                request_kind: "payment".into(),
                workflow_stage: "accounts_review".into(),
                permitted_actions: vec!["approve".into()],
                ..Default::default()
            }),
            flow: Some(flow(3)),
            ..Default::default()
        };
        let value = block_on(assemble_work_review(
            &ports,
            "/holdings/acme",
            "c1",
            ReviewKind::Expense,
            "e1",
        ))
        .unwrap();
        assert_eq!(value["title"], "Cafe");
        assert_eq!(value["facts"][0]["value"], "THB 107.00");
        assert_eq!(value["facts"][2]["value"], "Company must pay");
        assert_eq!(value["permittedActions"], json!([]));
        assert_eq!(value["actionKind"], "work");
        assert_eq!(
            value["reasonMinimum"],
            json!({"approve": 3, "reject": 3, "return": 2})
        );
        assert_eq!(
            value["fullReviewReason"],
            "Review accounting details and payment evidence in the full expense workspace."
        );
        assert_eq!(value["source"]["href"], "/holdings/acme/expenses/e1");
        assert_eq!(value["source"]["version"], 3);
        assert_eq!(value["steps"][0]["person"], "Pat");
    }

    #[test]
    fn leave_review_protects_evidence_and_uses_flow_steps() {
        let ports = FakePorts {
            leave: Some(LeaveDetailFact {
                number: "LV-1".into(),
                created_by: "u9".into(),
                state: "pending".into(),
                version: 1,
                handover_note: "handoff".into(),
                start_date: "2026-01-05".into(),
                requested_units: "2".into(),
                permitted_actions: vec!["approve".into(), "edit".into()],
                ..Default::default()
            }),
            leave_evidence_error: Some(BusinessError::new(
                FailureKind::Forbidden,
                "FORBIDDEN",
                "no",
            )),
            flow: Some(flow(1)),
            requester_name: Some("Lee".into()),
            ..Default::default()
        };
        let value = block_on(assemble_work_review(
            &ports,
            "/holdings/acme",
            "c1",
            ReviewKind::Leave,
            "l1",
        ))
        .unwrap();
        assert_eq!(value["requester"], "Lee");
        assert_eq!(value["facts"][1]["value"], "2026-01-05 → 2026-01-05");
        assert_eq!(
            value["evidenceMessage"],
            "Protected leave evidence is available only to authorized readers."
        );
        assert_eq!(value["permittedActions"], json!(["approve"]));
        assert_eq!(value["reasonMinimum"]["approve"], 0);
        assert_eq!(
            value["source"]["href"],
            "/holdings/acme/tasks/people_payroll/l1"
        );
    }

    #[test]
    fn request_review_checks_kind_and_version() {
        let mut ports = FakePorts {
            request: Some(RequestDetailFact {
                kind: "purchase".into(),
                title: "Laptops".into(),
                requester_user_id: "u2".into(),
                state: "open".into(),
                version: 2,
                impact: "Ops".into(),
                currency: "THB".into(),
                responsible_queue: "Review".into(),
                next_action: "Approve".into(),
                items: vec![RequestItemFact {
                    description: "Mouse".into(),
                    quantity: "4".into(),
                    unit: None,
                    estimated_cost: None,
                }],
                actions: vec!["approve".into(), "return".into()],
                approval_json: "{\"currentStep\":0,\"route\":{\"steps\":[{\"stage\":\"manager_review\",\"authority\":\"manager\",\"userId\":\"u2\"}]}}".into(),
                ..Default::default()
            }),
            flow: Some(flow(2)),
            people: vec![RoutePersonFact {
                user_id: "u2".into(),
                legal_name: "Moss".into(),
            }],
            ..Default::default()
        };
        let value = block_on(assemble_work_review(
            &ports,
            "/holdings/acme",
            "c1",
            ReviewKind::PurchaseRequest,
            "r1",
        ))
        .unwrap();
        assert_eq!(value["steps"][0]["label"], "manager review");
        assert_eq!(value["steps"][0]["person"], "Moss");
        assert_eq!(value["steps"][0]["state"], "current");
        assert_eq!(value["facts"][2]["value"], "4 each · THB Cost needed");
        assert_eq!(value["currentStep"], "Review");

        ports.request.as_mut().unwrap().kind = "service".into();
        let mismatch = block_on(assemble_work_review(
            &ports,
            "/holdings/acme",
            "c1",
            ReviewKind::PurchaseRequest,
            "r1",
        ))
        .unwrap_err();
        assert_eq!(mismatch.code, "NOT_FOUND");

        ports.request.as_mut().unwrap().kind = "purchase".into();
        ports.flow = Some(flow(9));
        let conflict = block_on(assemble_work_review(
            &ports,
            "/holdings/acme",
            "c1",
            ReviewKind::PurchaseRequest,
            "r1",
        ))
        .unwrap_err();
        assert_eq!(conflict.code, "VERSION_CONFLICT");
        assert_eq!(conflict.kind, FailureKind::Conflict);
    }
}
