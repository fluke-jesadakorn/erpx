//! Postgres owner reads for the beta `home`/`task`/`task-source` routes.
//!
//! SQL text comes from the retired owner registry
//! ([`crate::adapters::notification_statement::plan_values_statement`]):
//! the same `social_home_*` and `social_source_*` kinds the TS
//! `nativeOwnerReadAll` calls rendered, executed here with the open
//! purchase scope (`ctePrefix=""`, `runtimePredicate="TRUE"`). Bind order
//! is the TS caller order in `social-home.ts`/`social-source.ts`.
//! Cross-owner facts stay exact to what this crate can prove from owner
//! tables: linked staff tasks/projects resolve id/title/version/state in
//! the actor Company, PMS sources by record existence, and task creation
//! delegates to a composition-supplied [`BetaTaskCreator`] (operations
//! owns `saveTask`). Without a creator, a non-existing task fails
//! `503 BETA_TASK_CREATOR_UNAVAILABLE` instead of inventing a task.
//! Gaps kept explicit: purchase presentation and handover receipts are
//! composition ports and are omitted (UI treats absent purchase as
//! allowed), post files and tracking state are not read here, and the AI
//! name falls back to `AI` when no company setting is read. `ai-drafts`
//! stays in TypeScript (provider-adjacent).
use crate::adapters::beta_http::{
    BetaActor, BetaBackend, BetaFuture, BetaHomeRequest, BetaTaskRequest, BetaTaskSourceRequest,
};
use crate::adapters::http_ingress::{request_invalid, unique_header};
use crate::adapters::notification_statement::{
    NotificationStatementInput, plan_values_statement,
};
use crate::domain::beta_reads::{
    BetaHomeQuery, assemble_post_view, assemble_snapshot, existing_task_response,
    normalize_comment_ids, serialize_sources,
};
use crate::domain::social::post_not_found;
use erpx_platform_runtime_server::public::http_support::{HeaderMap, HeaderName};
use erpx_platform_runtime_server::public::postgres::DatabasePool;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::{Value, json};
use sqlx::Column as _;
use sqlx::Row as _;
use std::sync::Arc;

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");
const CONTEXT_ASSIGNMENT: HeaderName = HeaderName::from_static("x-erpx-context-assignment");
const CONTEXT_BRANCH: HeaderName = HeaderName::from_static("x-erpx-workspace-branch");
const CONTEXT_DEPARTMENT: HeaderName = HeaderName::from_static("x-erpx-workspace-department");

const SHA256_SQL: &str = "SELECT encode(sha256(convert_to($1,'UTF8')),'hex')";

fn unavailable(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::new(FailureKind::Unavailable, code, message)
}

fn reads_unavailable() -> BusinessError {
    unavailable(
        "BETA_READS_UNAVAILABLE",
        "The native beta read is unavailable.",
    )
}

pub type BetaTaskCreatorFuture<'a, T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Operations-owned staff-task creation (`saveTaskNative` in TS). The
/// composition supplies it; this crate never writes staff tasks.
pub trait BetaTaskCreator: Send + Sync {
    fn create_task<'a>(
        &'a self,
        actor: &'a BetaActor,
        post_id: &'a str,
        key: &'a str,
        input: Value,
        now: i64,
    ) -> BetaTaskCreatorFuture<'a, Value>;
}

/// Resolve the gateway-injected actor. Company and user are required and
/// single-valued; assignment/branch/department stay optional exactly as
/// the native command Postgres backend treats them.
pub fn beta_actor(headers: &HeaderMap) -> Result<BetaActor, BusinessError> {
    let company_id = unique_header(headers, CONTEXT_COMPANY)?
        .filter(|value| !value.is_empty())
        .ok_or_else(request_invalid)?
        .to_owned();
    let user_id = unique_header(headers, CONTEXT_USER)?
        .filter(|value| !value.is_empty())
        .ok_or_else(request_invalid)?
        .to_owned();
    Ok(BetaActor {
        company_id,
        user_id,
        assignment_id: unique_header(headers, CONTEXT_ASSIGNMENT)?.map(str::to_owned),
        branch_id: unique_header(headers, CONTEXT_BRANCH)?.map(str::to_owned),
        department_id: unique_header(headers, CONTEXT_DEPARTMENT)?.map(str::to_owned),
    })
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default()
}

/// Translate registry `?` placeholders to sqlx `$n` (operations precedent).
pub fn renumber(literal: &str) -> String {
    let mut next = 0usize;
    literal
        .chars()
        .map(|c| {
            if c == '?' {
                next += 1;
                format!("${next}")
            } else {
                c.to_string()
            }
        })
        .collect()
}

fn planned(kind: &str, values: Vec<Value>) -> Result<(String, Vec<Value>), BusinessError> {
    let input = NotificationStatementInput {
        company_id: String::new(),
        user_id: "beta-read".into(),
        record_type: "beta-read".into(),
        record_id: kind.into(),
        record_version: 1,
        message: "beta-read".into(),
        now: 1,
        idempotency_key: "beta-read".into(),
        cte_prefix: Some(String::new()),
        runtime_predicate: Some("TRUE".into()),
        values_json: Some(serde_json::to_string(&values).map_err(|_| reads_unavailable())?),
        ..Default::default()
    };
    match plan_values_statement(kind, &input) {
        Some(Ok(statement)) => Ok((renumber(&statement.sql), statement.values)),
        _ => Err(reads_unavailable()),
    }
}



fn row_value(row: &sqlx::postgres::PgRow) -> Value {
    let mut map = serde_json::Map::new();
    for column in row.columns() {
        let name = column.name();
        // sqlx decodes the owner row types (text, bigint, bool, jsonb)
        // straight into serde_json values; fall back through the scalar
        // tries so an unexpected column type degrades to null, not a panic.
        let value: Value = row
            .try_get::<Value, _>(name)
            .or_else(|_| row.try_get::<String, _>(name).map(Value::String))
            .or_else(|_| row.try_get::<i64, _>(name).map(|n| json!(n)))
            .or_else(|_| row.try_get::<bool, _>(name).map(Value::Bool))
            .unwrap_or(Value::Null);
        map.insert(name.to_owned(), value);
    }
    Value::Object(map)
}

#[derive(Clone)]
pub struct PgBetaBackend {
    pool: DatabasePool,
    task_creator: Option<Arc<dyn BetaTaskCreator>>,
}

impl PgBetaBackend {
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            pool,
            task_creator: None,
        }
    }

    pub fn with_task_creator(pool: DatabasePool, creator: Arc<dyn BetaTaskCreator>) -> Self {
        Self {
            pool,
            task_creator: Some(creator),
        }
    }

    async fn planned_rows(&self, kind: &str, values: Vec<Value>) -> Result<Vec<Value>, BusinessError> {
        let (sql, values) = planned(kind, values)?;
        let mut query = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()));
        for value in &values {
            query = match value {
                Value::String(text) => query.bind(text.as_str()),
                Value::Number(number) => match number.as_i64() {
                    Some(int) => query.bind(int),
                    None => query.bind(number.as_f64().unwrap_or_default()),
                },
                Value::Bool(flag) => query.bind(*flag),
                _ => query.bind(Option::<String>::None),
            };
        }
        let rows = query
            .fetch_all(self.pool.raw())
            .await
            .map_err(|_| reads_unavailable())?;
        Ok(rows.iter().map(row_value).collect())
    }

    async fn planned_first(
        &self,
        kind: &str,
        values: Vec<Value>,
    ) -> Result<Option<Value>, BusinessError> {
        Ok(self.planned_rows(kind, values).await?.into_iter().next())
    }

    /// TS `readablePost`: published-post read, assignment variant when the
    /// actor carries an assignment (bind order preserved either way).
    async fn readable_post(&self, actor: &BetaActor, post_id: &str) -> Result<Value, BusinessError> {
        let now = now_ms();
        let (kind, values) = match &actor.assignment_id {
            Some(assignment) => (
                "social_source_published_post_with_assignment",
                vec![
                    json!(post_id),
                    json!(actor.company_id),
                    json!(actor.user_id),
                    json!(now),
                    json!(now),
                    json!(assignment),
                ],
            ),
            None => (
                "social_source_published_post",
                vec![
                    json!(post_id),
                    json!(actor.company_id),
                    json!(actor.user_id),
                    json!(now),
                    json!(now),
                ],
            ),
        };
        self.planned_first(kind, values)
            .await?
            .ok_or_else(post_not_found)
    }

    async fn task_origin(&self, post_id: &str) -> Result<Option<String>, BusinessError> {
        let ids = serde_json::to_string(&[post_id]).map_err(|_| reads_unavailable())?;
        let rows = self
            .planned_rows("social_home_task_origins_by_posts", vec![json!(ids)])
            .await?;
        Ok(rows
            .into_iter()
            .find(|row| row.get("post_id").and_then(Value::as_str) == Some(post_id))
            .and_then(|row| row.get("task_id").and_then(Value::as_str).map(str::to_owned)))
    }

    async fn task_facts(&self, actor: &BetaActor, task_id: &str) -> Result<Option<Value>, BusinessError> {
        let row = sqlx::query(
            "SELECT id,state FROM staff_tasks WHERE id=$1 AND company_id=$2",
        )
        .bind(task_id)
        .bind(actor.company_id.as_str())
        .fetch_optional(self.pool.raw())
        .await
        .map_err(|_| reads_unavailable())?;
        Ok(row.as_ref().map(row_value))
    }

    async fn post_views(
        &self,
        actor: &BetaActor,
        ids: &[String],
        comment_limit: i64,
    ) -> Result<Vec<Value>, BusinessError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let now = now_ms();
        let assignment = actor.assignment_id.clone().unwrap_or_default();
        let mut post_values: Vec<Value> = ids.iter().map(|id| json!(id)).collect();
        post_values.extend([
            json!(actor.company_id),
            json!(actor.user_id),
            json!(now),
            json!(now),
            json!(assignment),
        ]);
        let posts = self
            .planned_rows("social_home_posts_by_ids", post_values)
            .await?;
        if posts.is_empty() {
            return Ok(Vec::new());
        }
        let allowed: Vec<String> = posts
            .iter()
            .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
            .collect();
        let allowed_json =
            serde_json::to_string(&allowed).map_err(|_| reads_unavailable())?;
        let comments = self
            .planned_rows(
                "social_home_comments_by_posts",
                vec![json!(allowed_json), json!(comment_limit)],
            )
            .await?;
        let counts = self
            .planned_rows(
                "social_home_post_counts_by_posts",
                vec![
                    json!(actor.user_id),
                    json!(actor.user_id),
                    json!(allowed_json),
                ],
            )
            .await?;
        let origins = self
            .planned_rows(
                "social_home_task_origins_by_posts",
                vec![json!(allowed_json)],
            )
            .await?;
        let replies = self
            .planned_rows("social_home_replies_by_posts", vec![json!(allowed_json)])
            .await?;
        let sources = self
            .planned_rows("social_home_sources_by_posts", vec![json!(allowed_json)])
            .await?;
        let mut views = Vec::new();
        for id in ids {
            let Some(post) = posts
                .iter()
                .find(|row| row.get("id").and_then(Value::as_str) == Some(id.as_str()))
            else {
                continue;
            };
            let origin = origins
                .iter()
                .find(|row| row.get("post_id").and_then(Value::as_str) == Some(id.as_str()))
                .and_then(|row| row.get("task_id").and_then(Value::as_str).map(str::to_owned));
            let task = match &origin {
                Some(task_id) => self.task_facts(actor, task_id).await?,
                None => None,
            };
            let mut linked = Vec::new();
            for source in sources
                .iter()
                .filter(|row| row.get("post_id").and_then(Value::as_str) == Some(id.as_str()))
            {
                linked.push(self.linked_source(actor, source).await);
            }
            let post_comments: Vec<Value> = comments
                .iter()
                .filter(|row| row.get("post_id").and_then(Value::as_str) == Some(id.as_str()))
                .cloned()
                .collect();
            let post_replies: Vec<Value> = replies
                .iter()
                .filter(|row| row.get("post_id").and_then(Value::as_str) == Some(id.as_str()))
                .cloned()
                .collect();
            views.push(assemble_post_view(
                post.clone(),
                post_comments,
                counts
                    .iter()
                    .find(|row| row.get("id").and_then(Value::as_str) == Some(id.as_str())),
                task,
                None,
                post_replies,
                linked,
                Vec::new(),
                "AI",
            ));
        }
        Ok(views)
    }

    async fn linked_source(&self, actor: &BetaActor, source: &Value) -> Value {
        let kind = source
            .get("source_kind")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let id = source
            .get("source_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let unavailable = json!({"kind": kind, "available": false});
        match kind.as_str() {
            "staff_task" => {
                let row = sqlx::query("SELECT id,title,version FROM staff_tasks WHERE id=$1 AND company_id=$2")
                    .bind(id.as_str())
                    .bind(actor.company_id.as_str())
                    .fetch_optional(self.pool.raw())
                    .await
                    .ok()
                    .flatten();
                match row.as_ref().map(row_value) {
                    Some(found) => json!({
                        "kind": kind,
                        "available": true,
                        "id": found["id"],
                        "title": found["title"],
                        "sourceKind": "staff_task",
                        "version": found["version"],
                        "label": "Task",
                        "href": format!("/staff-tasks/{}", encode_component(&id)),
                    }),
                    None => unavailable,
                }
            }
            "staff_project" => {
                let row = sqlx::query("SELECT id,title,version FROM staff_projects WHERE id=$1 AND company_id=$2")
                    .bind(id.as_str())
                    .bind(actor.company_id.as_str())
                    .fetch_optional(self.pool.raw())
                    .await
                    .ok()
                    .flatten();
                match row.as_ref().map(row_value) {
                    Some(found) => json!({
                        "kind": kind,
                        "available": true,
                        "id": found["id"],
                        "title": found["title"],
                        "sourceKind": "staff_project",
                        "version": found["version"],
                        "label": "Project",
                        "href": format!("/projects/{}", encode_component(&id)),
                    }),
                    None => unavailable,
                }
            }
            "pms_record" => {
                // Existence-only approximation of the PMS owner read; the
                // PMS link fields stay a composition concern (see header).
                let found = sqlx::query_scalar::<_, String>(
                    "SELECT id FROM pms_records WHERE id=$1 AND company_id=$2",
                )
                .bind(id.as_str())
                .bind(actor.company_id.as_str())
                .fetch_optional(self.pool.raw())
                .await
                .map(|row| row.is_some())
                .unwrap_or(false);
                if found {
                    json!({"kind": kind, "available": true, "id": id})
                } else {
                    unavailable
                }
            }
            _ => unavailable,
        }
    }
}

/// `encodeURIComponent` equivalent for the identifier alphabet (unreserved
/// bytes pass through, everything else is percent-encoded UTF-8).
pub fn encode_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// TS `sourceSnapshot` head order (`social-source.ts`): the
/// linked-module check precedes dedup/sort/limit, so a linked post
/// answers `SOURCE_UNSUPPORTED` even when more than twenty comment ids
/// were selected. Delegating to [`assemble_snapshot`] keeps the exact
/// code/message; its linked check runs before the count and cap checks.
fn linked_snapshot_error(post: &Value) -> Option<BusinessError> {
    if post.get("linked_module").is_some_and(|value| !value.is_null()) {
        match assemble_snapshot(post.clone(), Vec::new(), &[], String::new()) {
            Err(error) => Some(error),
            Ok(_) => None,
        }
    } else {
        None
    }
}

impl BetaBackend for PgBetaBackend {
    fn home<'a>(&'a self, request: BetaHomeRequest<'a>) -> BetaFuture<'a, Value> {
        Box::pin(async move {
            let actor = beta_actor(request.headers)?;
            let now = now_ms();
            match request.query {
                BetaHomeQuery::PostView(id) => {
                    let views = self.post_views(&actor, std::slice::from_ref(&id), 20).await?;
                    let first = views.into_iter().next().ok_or_else(post_not_found)?;
                    Ok(json!([first]))
                }
                BetaHomeQuery::Feed(filter) => {
                    let limit = filter.limit.unwrap_or(20).clamp(1, 20);
                    let before = filter.before.unwrap_or(now + 1);
                    let assignment = actor.assignment_id.clone().unwrap_or_default();
                    let following: i64 = if filter.following { 1 } else { 0 };
                    let null = Value::Null;
                    let tag = filter.tag.clone().map_or(null.clone(), Value::String);
                    let team = filter.team_id.clone().map_or(null.clone(), Value::String);
                    let stream = filter.stream.clone().map_or(null.clone(), Value::String);
                    let values = vec![
                        json!(actor.company_id),
                        json!(actor.user_id),
                        json!(now),
                        json!(now),
                        json!(assignment),
                        json!(actor.branch_id),
                        json!(actor.branch_id),
                        json!(filter.branch_id),
                        json!(filter.branch_id),
                        json!(before),
                        json!(before),
                        json!(filter.before_id.unwrap_or_default()),
                        json!(following),
                        json!(actor.user_id),
                        tag.clone(),
                        tag.clone(),
                        tag,
                        team.clone(),
                        team,
                        null.clone(),
                        null.clone(),
                        null.clone(),
                        null.clone(),
                        stream.clone(),
                        stream.clone(),
                        stream,
                        json!(limit),
                    ];
                    let rows = self.planned_rows("social_home_feed_ids", values).await?;
                    let ids: Vec<String> = rows
                        .iter()
                        .filter_map(|row| {
                            row.get("id").and_then(Value::as_str).map(str::to_owned)
                        })
                        .collect();
                    Ok(Value::Array(self.post_views(&actor, &ids, 2).await?))
                }
            }
        })
    }

    fn task_source<'a>(
        &'a self,
        request: BetaTaskSourceRequest<'a>,
    ) -> BetaFuture<'a, Value> {
        Box::pin(async move {
            let actor = beta_actor(request.headers)?;
            let post = self.readable_post(&actor, request.post_id).await?;
            // TS order: linked check, then dedup/sort/limit, comments,
            // count check, serialized cap, hash (domain assembly).
            if let Some(error) = linked_snapshot_error(&post) {
                return Err(error);
            }
            let ids = normalize_comment_ids(&request.comment_ids)?;
            let comments = if ids.is_empty() {
                Vec::new()
            } else {
                let ids_json =
                    serde_json::to_string(&ids).map_err(|_| reads_unavailable())?;
                self.planned_rows(
                    "social_source_selected_comments",
                    vec![json!(request.post_id), json!(ids_json)],
                )
                .await?
            };
            if comments.len() != ids.len() {
                return assemble_snapshot(post, comments, &ids, String::new());
            }
            let serialized = serialize_sources(&post, &comments);
            if serialized.len() > 18_000 {
                return assemble_snapshot(post, comments, &ids, String::new());
            }
            let hash: String = sqlx::query_scalar(sqlx::AssertSqlSafe(SHA256_SQL))
                .bind(serialized.as_str())
                .fetch_one(self.pool.raw())
                .await
                .map_err(|_| reads_unavailable())?;
            assemble_snapshot(post, comments, &ids, hash)
        })
    }

    fn task<'a>(&'a self, request: BetaTaskRequest<'a>) -> BetaFuture<'a, Value> {
        Box::pin(async move {
            let actor = beta_actor(request.headers)?;
            // TS branch: readablePost, then the existing-origin shortcut.
            let _post = self.readable_post(&actor, request.post_id).await?;
            if let Some(task_id) = self.task_origin(request.post_id).await? {
                let task = self
                    .task_facts(&actor, &task_id)
                    .await?
                    .ok_or_else(|| {
                        BusinessError::new(
                            FailureKind::NotFound,
                            "TASK_NOT_FOUND",
                            "This task is unavailable.",
                        )
                    })?;
                return Ok(existing_task_response(
                    task.get("id").and_then(Value::as_str).unwrap_or_default(),
                    task.get("state").and_then(Value::as_str).unwrap_or_default(),
                ));
            }
            let Some(creator) = &self.task_creator else {
                return Err(unavailable(
                    "BETA_TASK_CREATOR_UNAVAILABLE",
                    "The native beta task creator is unavailable.",
                ));
            };
            match creator
                .create_task(
                    &actor,
                    request.post_id,
                    request.key,
                    request.input.clone(),
                    now_ms(),
                )
                .await
            {
                Ok(created) => Ok(created),
                Err(error) => {
                    // TS recoverPostTask: a racing create may already exist.
                    if let Some(task_id) = self.task_origin(request.post_id).await? {
                        if let Some(task) = self.task_facts(&actor, &task_id).await? {
                            return Ok(existing_task_response(
                                task.get("id").and_then(Value::as_str).unwrap_or_default(),
                                task.get("state")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default(),
                            ));
                        }
                    }
                    Err(error)
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::{HeaderMap, HeaderValue};

    fn headers(pairs: &'static [(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(
                HeaderName::from_static(name),
                HeaderValue::from_static(value),
            );
        }
        map
    }

    #[test]
    fn actor_resolution_requires_company_and_user() {
        let actor = beta_actor(&headers(&[
            ("x-erpx-context-company", "c1"),
            ("x-erpx-context-user", "u1"),
            ("x-erpx-context-assignment", "a1"),
        ]))
        .unwrap();
        assert_eq!(actor.company_id, "c1");
        assert_eq!(actor.assignment_id.as_deref(), Some("a1"));
        assert_eq!(actor.branch_id, None);
        let missing = beta_actor(&headers(&[("x-erpx-context-user", "u1")])).unwrap_err();
        assert_eq!(missing.code, "COLLABORATION_REQUEST_INVALID");
        let mut dup = headers(&[
            ("x-erpx-context-company", "c1"),
            ("x-erpx-context-user", "u1"),
        ]);
        dup.append(
            HeaderName::from_static("x-erpx-context-user"),
            HeaderValue::from_static("u2"),
        );
        assert_eq!(
            beta_actor(&dup).unwrap_err().code,
            "COLLABORATION_REQUEST_INVALID"
        );
    }

    #[test]
    fn planned_rejects_unregistered_kind_and_renumbers() {
        assert!(planned("nope", vec![]).is_err());
        assert_eq!(renumber("SELECT ? AND ?"), "SELECT $1 AND $2");
        let (sql, values) = planned(
            "social_home_task_origins_by_posts",
            vec![json!("[\"p1\"]")],
        )
        .unwrap();
        assert!(sql.contains("jsonb_array_elements_text($1::jsonb)"));
        assert_eq!(values, vec![json!("[\"p1\"]")]);
    }

    #[test]
    fn linked_post_yields_source_unsupported_before_comment_limit() {
        // TS `sourceSnapshot`: linked check first, then the 20-id limit.
        // Both errors apply here; the linked gate must win.
        let post = json!({"id": "p1", "linked_module": "workflow"});
        let error = linked_snapshot_error(&post).unwrap();
        assert_eq!(error.code, "SOURCE_UNSUPPORTED");
        assert_eq!(
            error.message,
            "Create a standalone team post for this workflow. Linked business records keep their existing permissions."
        );
        let ids: Vec<String> = (0..21).map(|index| format!("c{index}")).collect();
        assert_eq!(
            normalize_comment_ids(&ids).unwrap_err().code,
            "SOURCE_LIMIT"
        );
    }

    #[test]
    fn unlinked_post_passes_linked_gate() {
        assert!(linked_snapshot_error(&json!({"id": "p1"})).is_none());
        assert!(linked_snapshot_error(&json!({"id": "p1", "linked_module": null})).is_none());
    }

    #[test]
    fn encode_component_matches_encode_uri_component_for_ids() {
        assert_eq!(encode_component("post-1_2.3~x"), "post-1_2.3~x");
        assert_eq!(encode_component("a/b?c"), "a%2Fb%3Fc");
    }
}
