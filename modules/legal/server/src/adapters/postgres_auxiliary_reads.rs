//! PostgreSQL adapter for the native auxiliary Legal reads.
//!
//! The caller supplies one serializable Holding transaction and the current
//! Account session scope. Every statement re-applies the retained Company,
//! branch, department and confidential-membership visibility; no broad role or
//! package claim substitutes for it. Purchase history admission stays with the
//! composition transport exactly as it does for the native record reads.
use crate::{
    adapters::legal_runtime_gate_sources::{
        legal_runtime_health_sql, render_legal_capability_probe, render_legal_runtime_predicate,
    },
    application::auxiliary::{LegalAuxiliaryError, LegalAuxiliaryFuture, LegalAuxiliaryReadPorts},
    domain::auxiliary::*,
};
use erpx_platform_runtime_server::public::postgres::PersistenceError;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};

/// Feature categories retained by the current reports view. These are
/// compile-owned table names; no request value selects a relation.
const FEATURE_TABLES: [(&str, &str); 10] = [
    ("case_event", "legal_case_events"),
    ("compliance_action", "legal_compliance_actions"),
    ("privacy_case", "legal_privacy_cases"),
    ("corporate_action", "legal_corporate_actions"),
    ("ip_action", "legal_ip_actions"),
    ("counsel_entry", "legal_counsel_entries"),
    ("schedule", "legal_obligation_schedule"),
    ("custody", "legal_custody_events"),
    ("policy_ack", "legal_policy_acknowledgements"),
    ("intake", "legal_intake_questions"),
];

const CLOSED_STATES: &str = "('closed','completed','expired','terminated','archived','cancelled')";

/// Owner SQL for the bounded inspection-source read. This is the byte-identical
/// native replacement for the TypeScript `findInspectionSource` SELECT; the
/// document id and selected Company are the only two binds and both stay here.
const INSPECTION_SOURCE_SQL: &str = "SELECT i.id,i.version::int version FROM legal_items i JOIN legal_documents d \
     ON d.item_id=i.id WHERE d.id=$1 AND i.company_id=$2";

/// Fixed active-unit probe for the people picker; the unit id, Company and
/// kind stay binds and no request value selects a relation.
const PEOPLE_ACTIVE_UNIT_SQL: &str = "SELECT 1 FROM organization_nodes \
     WHERE id=$1 AND company_id=$2 AND kind=$3 AND status='active'";

/// Fixed department-in-branch probe. Like the retained organization read it
/// carries no kind predicate; it only binds the department, Company and
/// branch.
const PEOPLE_DEPARTMENT_IN_BRANCH_SQL: &str = "SELECT 1 FROM organization_nodes \
     WHERE id=$1 AND company_id=$2 AND branch_id=$3 AND status='active'";

/// Current display name for the actor's own picker row, derived in this same
/// transaction. The auxiliary actor carries no session display name, so the
/// owner reads the current HR preferred/legal name instead of trusting any
/// request value.
const PEOPLE_SELF_NAME_SQL: &str = "SELECT coalesce(p.preferred_name,p.legal_name,p.user_id) \
     FROM (SELECT \"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"merged_into_id\" FROM hr_people) p \
     WHERE p.user_id=$1 AND p.company_id=$2 AND p.merged_into_id IS NULL";

/// Owner people-picker replacement for the retired `pc_legal_people_source`
/// statement. Binds stay in picker order: Company, branch, department,
/// permission, role, search, item and purpose. Eligibility, assignment
/// activity, scope-node coverage, the reviewer member gate and the 100-row
/// presentation bound are exactly the retained predicates.
const PEOPLE_SQL: &str = "SELECT DISTINCT a.user_id id,coalesce(p.legal_name,a.user_id) name,a.role \
     FROM assignments a LEFT JOIN (SELECT \"id\", \"user_id\", \"company_id\", \"legal_name\", \"preferred_name\", \"email\", \"phone\", \"country_code\", \"status\", \"version\", \"created_by\", \"created_at\", \"updated_at\", \"merged_into_id\", \"work_email\", \"work_phone\" FROM hr_people) p ON p.user_id=a.user_id AND p.company_id=a.company_id AND p.merged_into_id IS NULL \
     WHERE a.company_id=$1 AND legal_person_eligible(a.company_id,a.user_id,$2,$3,$4) \
     AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
     AND (a.scope_kind='holding' OR a.scope_kind='branch' AND a.scope_node_id=$2 OR a.scope_kind='department' AND a.scope_node_id=$3) \
     AND ($4::text IS NULL OR iam_role_allows(a.role,a.company_id,$4)) \
     AND ($5::text IS NULL OR a.role=$5) \
     AND ($6='' OR strpos(lower(coalesce(p.legal_name,a.user_id)),lower($6))>0) \
     AND ($7::text IS NULL OR $8!='reviewer' OR EXISTS(SELECT 1 FROM (SELECT \"item_id\", \"user_id\", \"access\" FROM legal_members) m WHERE m.item_id=$7 AND m.user_id=a.user_id)) \
     ORDER BY name,id,a.role LIMIT 100";

/// Enforced-mode AI-history purchase admission, derived in the owner's own
/// transaction. Every Legal kind maps to a `legal.*` capability of the base
/// `legal` package v1 (no dependencies), so the history purpose is the
/// started non-inactive grant or a retained history right for that package;
/// the clock is sampled in the statement, never from the request.
const AI_HISTORY_PURCHASE_SQL: &str = "SELECT EXISTS( \
     SELECT 1 FROM company_package_grants g WHERE g.company_id=$1 \
       AND g.package_id='legal' AND g.package_version=1 AND g.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND g.state<>'inactive' \
     UNION ALL \
     SELECT 1 FROM company_package_history_rights h WHERE h.company_id=$1 \
       AND h.package_id='legal' AND h.package_version=1 AND h.retained_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint \
       AND h.retained_at>=0 AND h.retained_at<=9007199254740991 AND h.source_grant_version>0 AND h.source_event_id<>'')";

const CLEAN_DOCUMENT: &str = "(d.object_key IS NULL OR EXISTS(\
 SELECT 1 FROM attachment_links l JOIN attachments f ON f.id=l.attachment_id \
 WHERE l.id=d.attachment_link_id AND l.state='bound' AND f.company_id=i.company_id \
 AND f.source_state='available' AND f.revoked_at IS NULL AND f.checksum_sha256=d.checksum)) \
 AND NOT EXISTS(SELECT 1 FROM legal_disposals disposed WHERE disposed.document_id=d.id) \
 AND NOT EXISTS(SELECT 1 FROM legal_destructions destruction \
 WHERE destruction.item_id=i.id AND destruction.state IN ('executing','completed'))";

const LAW_AVAILABILITY: &str = "r.state='approved' AND r.effective_from<=$7 \
 AND (r.effective_until IS NULL OR r.effective_until>$8) AND s.state='active' \
 AND i.state NOT IN ('archived','cancelled','rejected') \
 AND (d.object_key IS NULL OR EXISTS(SELECT 1 FROM attachment_links l JOIN attachments f ON f.id=l.attachment_id \
  WHERE l.id=d.attachment_link_id AND l.state='bound' \
  AND f.company_id=i.company_id AND f.source_state='available' AND f.revoked_at IS NULL \
  AND f.checksum_sha256=d.checksum)) \
 AND NOT EXISTS(SELECT 1 FROM legal_disposals disposed WHERE disposed.document_id=d.id) \
 AND NOT EXISTS(SELECT 1 FROM legal_destructions destruction \
  WHERE destruction.item_id=i.id AND destruction.state IN ('executing','completed')) \
 AND (SELECT ap.applies FROM legal_law_applicability ap \
  WHERE ap.company_id=i.company_id AND ap.revision_id=r.id AND ap.state='approved' \
  ORDER BY ap.created_at DESC,ap.id DESC LIMIT 1)=true";

const UNAMBIGUOUS_REVISION: &str = "(SELECT count(*) FROM legal_law_revisions conflicting \
 WHERE conflicting.source_id=r.source_id AND conflicting.state='approved' \
 AND conflicting.effective_from<=$9 \
 AND (conflicting.effective_until IS NULL OR conflicting.effective_until>$10))=1";

const LAW_FIELDS: &str = "'id',c.id,'sourceId','law:'||c.id,'kind','law','item_id',i.id,\
 'title',i.title,'document_id',d.id,'version',d.version,'checksum',d.checksum,\
 'text',c.text,'excerpt',c.text,\
 'page',CASE WHEN c.page_mapping THEN c.page ELSE NULL END,\
 'page_mapping',c.page_mapping,'section',c.section,'revision_id',r.id,\
 'revision_label',r.revision_label,'source_url',s.source_url,\
 'published_on',r.published_on,'effective_from',r.effective_from,\
 'effective_until',r.effective_until";

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| i64::try_from(value.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

pub struct PgLegalAuxiliaryReads<'c> {
    connection: &'c mut PgConnection,
    citation_rows: Vec<(String, String)>,
    ai_history_purchase_mode: Option<AiHistoryPurchaseMode>,
    runtime_health_feature_predicate: Option<String>,
}

impl<'c> PgLegalAuxiliaryReads<'c> {
    pub fn new(connection: &'c mut PgConnection) -> Self {
        Self {
            connection,
            citation_rows: Vec::new(),
            ai_history_purchase_mode: None,
            runtime_health_feature_predicate: None,
        }
    }

    /// Composition may pin the code-owned scheduled-feature predicate for
    /// the runtime-health capability probe. Without a pin the probe uses
    /// the development `TRUE` form, exactly as the retained read-plan
    /// statement; a pinned value is re-validated fail-closed at read time.
    pub fn with_runtime_health_feature_predicate(
        mut self,
        predicate: impl Into<String>,
    ) -> Self {
        self.runtime_health_feature_predicate = Some(predicate.into());
        self
    }

    /// Composition (or a test) may pin the AI-history purchase mode instead
    /// of resolving it from the trusted process environment at read time.
    pub fn with_ai_history_purchase_mode(mut self, mode: AiHistoryPurchaseMode) -> Self {
        self.ai_history_purchase_mode = Some(mode);
        self
    }

    /// Composition may use this to keep one read and its access audit in the
    /// caller's fresh unit; it never commits or opens a pool checkout.
    pub fn connection(&mut self) -> &mut PgConnection {
        self.connection
    }

    /// Consume the actual citation INSERT result in the original fenced unit.
    pub async fn take_citation_audit(
        &mut self,
    ) -> Result<crate::adapters::citation_source::RetainedLegalCitationAudit, LegalAuxiliaryError>
    {
        let rows = std::mem::take(&mut self.citation_rows);
        crate::adapters::citation_source::RetainedLegalCitationAudit::capture(self.connection, rows)
            .await
    }

    async fn insert_citation_audit(
        &mut self,
        actor: &LegalAuxiliaryActor,
        item_id: &str,
        document_id: &str,
        action: &str,
        now: i64,
    ) -> Result<(), LegalAuxiliaryError> {
        let mut savepoint = self.connection.begin().await?;
        let result: Result<(String,String), LegalAuxiliaryError> = async {
            let row = sqlx::query("INSERT INTO legal_access_events(id,item_id,document_id,actor_id,action,created_at) VALUES(gen_random_uuid()::text,$1,$2,$3,$4,$5) RETURNING id,item_id,document_id,actor_id,action,created_at,to_jsonb(legal_access_events)::text image")
                .bind(item_id).bind(document_id).bind(actor.user_id.as_str()).bind(action).bind(now).fetch_optional(&mut *savepoint).await?.ok_or_else(|| BusinessError::new(FailureKind::Conflict,"LEGAL_CITATION_AUDIT_CHANGED","The citation audit was not retained."))?;
            if row.try_get::<String,_>("item_id")? != item_id || row.try_get::<String,_>("document_id")? != document_id || row.try_get::<String,_>("actor_id")? != actor.user_id.as_str() || row.try_get::<String,_>("action")? != action || row.try_get::<i64,_>("created_at")? != now { return Err(BusinessError::new(FailureKind::Conflict,"LEGAL_CITATION_AUDIT_CHANGED","The citation audit was not retained.").into()); }
            Ok((row.try_get("id")?,row.try_get("image")?))
        }.await;
        match result {
            Ok(row) => {
                savepoint.commit().await?;
                self.citation_rows.push(row);
                Ok(())
            }
            Err(error) => {
                savepoint.rollback().await?;
                Err(error)
            }
        }
    }

    fn visibility(&self, actor: &LegalAuxiliaryActor) -> String {
        visibility_for(actor, "i")
    }

    async fn ready(&mut self) -> Result<(), LegalAuxiliaryError> {
        require_transaction(self.connection).await
    }

    async fn require_item(
        &mut self,
        actor: &LegalAuxiliaryActor,
        item_id: &str,
    ) -> Result<(), LegalAuxiliaryError> {
        self.require_item_alias(actor, item_id, "i").await
    }

    async fn require_item_alias(
        &mut self,
        actor: &LegalAuxiliaryActor,
        item_id: &str,
        alias: &str,
    ) -> Result<(), LegalAuxiliaryError> {
        let sql = format!(
            "SELECT 1 FROM legal_items {alias} WHERE {alias}.id=$5 AND {}",
            visibility_for(actor, alias)
        );
        let found = sqlx::query_scalar::<_, i32>(AssertSqlSafe(sql))
            .bind(actor.company_id.as_str())
            .bind(actor.branch_id.as_ref().map(|value| value.as_str()))
            .bind(actor.department_id.as_ref().map(|value| value.as_str()))
            .bind(actor.user_id.as_str())
            .bind(item_id)
            .fetch_optional(&mut *self.connection)
            .await?;
        if found.is_none() {
            return Err(not_found());
        }
        Ok(())
    }

    async fn rows(
        &mut self,
        sql: &str,
        company: &str,
        branch: Option<&str>,
        department: Option<&str>,
        user: &str,
    ) -> Result<Vec<Value>, LegalAuxiliaryError> {
        let rows = sqlx::query(AssertSqlSafe(sql))
            .bind(company)
            .bind(branch)
            .bind(department)
            .bind(user)
            .fetch_all(&mut *self.connection)
            .await?;
        rows.into_iter()
            .map(|row| Ok(row.try_get::<Value, _>("x")?))
            .collect()
    }

    /// Every distinct source read receives its own audit identifier.
    async fn record_reads(
        &mut self,
        actor: &LegalAuxiliaryActor,
        sources: &[Value],
        action: &str,
        now: i64,
    ) -> Result<(), LegalAuxiliaryError> {
        let mut seen = std::collections::BTreeSet::new();
        for source in sources {
            let Some(document_id) = source.get("document_id").and_then(Value::as_str) else {
                continue;
            };
            if !seen.insert(document_id.to_owned()) {
                continue;
            }
            let Some(item_id) = source.get("item_id").and_then(Value::as_str) else {
                continue;
            };
            if action == "law.citation.read" {
                self.insert_citation_audit(actor, item_id, document_id, action, now)
                    .await?;
                continue;
            }
            sqlx::query(
                "INSERT INTO legal_access_events(id,item_id,document_id,actor_id,action,created_at) \
                 VALUES(gen_random_uuid()::text,$1,$2,$3,$4,$5)",
            )
            .bind(item_id)
            .bind(document_id)
            .bind(actor.user_id.as_str())
            .bind(action)
            .bind(now)
            .execute(&mut *self.connection)
            .await?;
        }
        Ok(())
    }
}

/// Keep the first row per person in presentation order and present the
/// actor's own row under the current owner-derived display name, mirroring
/// the retained picker short-circuit without trusting a request value.
fn dedupe_people(rows: Vec<Value>, self_id: &str, self_name: Option<&str>) -> Vec<Value> {
    let mut seen = std::collections::BTreeSet::new();
    let mut people = Vec::with_capacity(rows.len());
    for mut row in rows {
        let Some(id) = row
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            continue;
        };
        if !seen.insert(id.clone()) {
            continue;
        }
        if id == self_id {
            if let (Some(name), Some(object)) = (self_name, row.as_object_mut()) {
                object.insert("name".to_owned(), Value::String(name.to_owned()));
            }
        }
        people.push(row);
    }
    people
}

/// Present one runtime-health read exactly as the retained application did:
/// each raw task row verbatim (snake_case) plus its `stale` flag, the
/// Company readiness fact and the constant notice.
fn runtime_health_payload(company_ready: bool, tasks: Vec<Value>, now: i64) -> Value {
    let tasks: Vec<Value> = tasks
        .into_iter()
        .map(|mut task| {
            let stale = task
                .get("heartbeat_at")
                .and_then(Value::as_i64)
                .is_some_and(|heartbeat_at| runtime_task_stale(heartbeat_at, now));
            if let Some(object) = task.as_object_mut() {
                object.insert("stale".to_owned(), Value::Bool(stale));
            }
            task
        })
        .collect();
    json!({
        "companyReady": company_ready,
        "tasks": tasks,
        "notice": RUNTIME_HEALTH_NOTICE,
    })
}

fn not_found() -> LegalAuxiliaryError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.").into()
}

async fn require_transaction(connection: &mut PgConnection) -> Result<(), LegalAuxiliaryError> {
    if !connection.is_in_transaction() {
        return Err(PersistenceError::new("LEGAL_OWNER_TRANSACTION_REQUIRED").into());
    }
    if sqlx::query_scalar::<_, String>("SHOW transaction_isolation")
        .fetch_one(&mut *connection)
        .await?
        != "serializable"
    {
        return Err(PersistenceError::new("LEGAL_SERIALIZABLE_TRANSACTION_REQUIRED").into());
    }
    Ok(())
}

impl LegalAuxiliaryReadPorts for PgLegalAuxiliaryReads<'_> {
    fn inspection_source<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        document_id: &'a str,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let row = sqlx::query(INSPECTION_SOURCE_SQL)
                .bind(document_id)
                .bind(actor.company_id.as_str())
                .fetch_optional(&mut *self.connection)
                .await?;
            let Some(row) = row else {
                return Ok(Value::Null);
            };
            Ok(json!({
                "id": row.try_get::<String, _>("id")?,
                "version": row.try_get::<i32, _>("version")?,
            }))
        })
    }

    fn document_citation<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        source_id: &'a str,
        now: i64,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            self.citation_rows.clear();
            let id = source_id.strip_prefix("document:").unwrap_or(source_id);
            let chunk = sqlx::query("SELECT c.document_id,CASE WHEN c.page_mapping THEN c.page::bigint ELSE NULL END page,c.page_mapping,c.section,c.text,c.document_checksum FROM legal_source_chunks c JOIN legal_text_reviews r ON r.id=c.text_review_id AND r.state='approved' AND r.company_id=c.company_id AND r.item_id=c.item_id AND r.document_id=c.document_id AND r.document_checksum=c.document_checksum WHERE c.id=$1 AND c.company_id=$2")
                .bind(id).bind(actor.company_id.as_str()).fetch_optional(&mut *self.connection).await?;
            let unavailable = |message| {
                BusinessError::new(FailureKind::NotFound, "LEGAL_CITATION_UNAVAILABLE", message)
            };
            if source_id.starts_with("document:") && chunk.is_none() {
                return Err(unavailable("The reviewed passage is unavailable.").into());
            }
            let document_id: String = match &chunk {
                Some(row) => row.try_get("document_id")?,
                None => id.to_owned(),
            };
            let sql = format!(
                "SELECT d.id,d.item_id,d.version::bigint version,d.name,d.media_type,d.checksum,d.body,d.object_key,i.title,i.kind,EXISTS(SELECT 1 FROM legal_disposals x WHERE x.document_id=d.id) disposed,EXISTS(SELECT 1 FROM legal_destructions x WHERE x.item_id=i.id AND x.state='executing') destroying,({CLEAN_DOCUMENT}) available FROM legal_documents d JOIN legal_items i ON i.id=d.item_id WHERE d.id=$5 AND {}",
                self.visibility(actor)
            );
            let document = sqlx::query(AssertSqlSafe(sql))
                .bind(actor.company_id.as_str())
                .bind(actor.branch_id.as_ref().map(|v| v.as_str()))
                .bind(actor.department_id.as_ref().map(|v| v.as_str()))
                .bind(actor.user_id.as_str())
                .bind(&document_id)
                .fetch_optional(&mut *self.connection)
                .await?
                .ok_or_else(|| {
                    BusinessError::new(
                        FailureKind::NotFound,
                        "LEGAL_NOT_FOUND",
                        "Document unavailable.",
                    )
                })?;
            if document.try_get::<bool, _>("disposed")? {
                return Err(BusinessError::new(FailureKind::Conflict,"LEGAL_DOCUMENT_DISPOSED","Document content was destroyed under an approved retention policy. Metadata and destruction evidence remain.").into());
            }
            if document.try_get::<bool, _>("destroying")? {
                return Err(BusinessError::new(FailureKind::Conflict,"LEGAL_RETENTION_FROZEN","Document retention is in progress. Review or resume the preserved manifest before reading content.").into());
            }
            if !document.try_get::<bool, _>("available")? {
                return Err(unavailable(
                    "The cited original is unavailable or awaiting security review.",
                )
                .into());
            }
            let checksum: String = document.try_get("checksum")?;
            if let Some(row) = &chunk {
                if row.try_get::<String, _>("document_checksum")? != checksum {
                    return Err(unavailable("The source version changed.").into());
                }
            } else if document.try_get::<String, _>("media_type")? != "text/plain"
                || document
                    .try_get::<Option<String>, _>("object_key")?
                    .is_some()
                || document.try_get::<String, _>("kind")? == "rule"
            {
                return Err(unavailable("A reviewed source passage is required.").into());
            }
            let item_id: String = document.try_get("item_id")?;
            let (page, mapping, section, text) = match chunk {
                Some(row) => (
                    row.try_get::<Option<i64>, _>("page")?,
                    row.try_get::<bool, _>("page_mapping")?,
                    row.try_get::<String, _>("section")?,
                    row.try_get::<String, _>("text")?,
                ),
                None => (
                    None,
                    false,
                    String::new(),
                    document.try_get::<String, _>("body")?,
                ),
            };
            self.insert_citation_audit(
                actor,
                &item_id,
                &document_id,
                "document.citation.read",
                now,
            )
            .await?;
            Ok(
                json!({"kind":"document","title":document.try_get::<String,_>("title")?,"name":document.try_get::<String,_>("name")?,"item_id":item_id,"document_id":document_id,"version":document.try_get::<i64,_>("version")?,"checksum":checksum,"page":page,"page_mapping":mapping,"section":section,"text":text,"notice":"Read this immutable original and verify that the cited passage supports the conclusion. Legal interpretation requires independent review."}),
            )
        })
    }
    fn workspace<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let visibility = self.visibility(actor);
            let deadlines = format!(
                "SELECT to_jsonb(x) x FROM (SELECT i.id,i.kind,i.title,i.state,i.due_date,i.owner_id,i.version::bigint version \
                 FROM legal_items i WHERE {visibility} AND i.due_date IS NOT NULL \
                 AND i.state NOT IN ('archived','cancelled','closed','completed','terminated') \
                 ORDER BY i.due_date,i.id LIMIT 100) x"
            );
            let assigned = format!(
                "SELECT to_jsonb(x) x FROM (SELECT i.id,i.kind,i.title,i.state,i.due_date,i.owner_id,i.version::bigint version \
                 FROM legal_items i WHERE {visibility} AND i.owner_id=$5 \
                 AND i.state NOT IN ('archived','cancelled','closed','completed','terminated') \
                 ORDER BY i.due_date NULLS LAST,i.updated_at DESC LIMIT 100) x"
            );
            let branch = actor.branch_id.as_ref().map(|value| value.as_str());
            let department = actor.department_id.as_ref().map(|value| value.as_str());
            let deadlines = self
                .rows(
                    &deadlines,
                    actor.company_id.as_str(),
                    branch,
                    department,
                    actor.user_id.as_str(),
                )
                .await?;
            let assigned = self.query_owner(&assigned, actor).await?;
            Ok(json!({"deadlines": deadlines, "assigned": assigned}))
        })
    }

    fn reports<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        now: i64,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let visibility = self.visibility(actor);
            let branch = actor.branch_id.as_ref().map(|value| value.as_str());
            let department = actor.department_id.as_ref().map(|value| value.as_str());
            let company = actor.company_id.as_str().to_owned();
            let user = actor.user_id.as_str().to_owned();
            let registers = format!(
                "SELECT to_jsonb(x) x FROM (SELECT i.kind,i.state,count(*) count,\
                 count(*) FILTER(WHERE i.due_date::date<(clock_timestamp() AT TIME ZONE i.timezone)::date \
                 AND i.state NOT IN ('closed','completed','expired','terminated','archived','cancelled')) overdue,\
                 count(*) FILTER(WHERE i.sla_due_at<$5 AND i.state NOT IN ('closed','completed','archived','cancelled')) sla_breached \
                 FROM legal_items i WHERE {visibility} GROUP BY i.kind,i.state ORDER BY i.kind,i.state) x"
            );
            let registers = sqlx::query(AssertSqlSafe(registers.as_str()))
                .bind(&company)
                .bind(branch)
                .bind(department)
                .bind(&user)
                .bind(now)
                .fetch_all(&mut *self.connection)
                .await?
                .into_iter()
                .map(|row| row.try_get::<Value, _>("x"))
                .collect::<Result<Vec<_>, _>>()?;
            let upcoming = format!(
                "SELECT to_jsonb(x) x FROM (SELECT i.id,i.title,i.kind,i.due_date,i.owner_id,i.state \
                 FROM legal_items i WHERE {visibility} \
                 AND i.due_date::date BETWEEN (clock_timestamp() AT TIME ZONE i.timezone)::date \
                 AND (clock_timestamp() AT TIME ZONE i.timezone)::date+90 \
                 AND i.state NOT IN {CLOSED_STATES} ORDER BY i.due_date,i.id LIMIT 100) x"
            );
            let upcoming = self
                .rows(&upcoming, &company, branch, department, &user)
                .await?;
            let mut workflows = Vec::with_capacity(FEATURE_TABLES.len());
            for (category, table) in FEATURE_TABLES {
                let sql = format!(
                    "SELECT to_jsonb(x) x FROM (SELECT f.state,count(*) count,\
                     count(*) FILTER(WHERE f.due_date::date<(clock_timestamp() AT TIME ZONE i.timezone)::date) overdue \
                     FROM {table} f JOIN legal_items i ON i.id=f.item_id WHERE {visibility} GROUP BY f.state) x"
                );
                let rows = self.rows(&sql, &company, branch, department, &user).await?;
                workflows.push(json!({"category": category, "rows": rows}));
            }
            let costs = format!(
                "SELECT to_jsonb(x) x FROM (SELECT i.currency,\
                 sum(COALESCE(NULLIF(c.data->>'budget',''),'0')::numeric) budget_minor,\
                 sum(COALESCE(NULLIF(c.data->>'fees',''),'0')::numeric) fees_minor \
                 FROM legal_counsel c JOIN legal_items i ON i.id=c.item_id WHERE {visibility} GROUP BY i.currency) x"
            );
            let costs = self
                .rows(&costs, &company, branch, department, &user)
                .await?;
            let access = format!(
                "SELECT to_jsonb(x) x FROM (SELECT i.id,i.title,i.classification,\
                 count(DISTINCT m.user_id) members,\
                 count(DISTINCT s.id) FILTER(WHERE s.revoked_at IS NULL AND s.expires_at>$5) external_shares \
                 FROM legal_items i LEFT JOIN legal_members m ON m.item_id=i.id \
                 LEFT JOIN legal_shares s ON s.item_id=i.id WHERE {visibility} \
                 GROUP BY i.id ORDER BY i.title LIMIT 200) x"
            );
            let access = sqlx::query(AssertSqlSafe(access.as_str()))
                .bind(&company)
                .bind(branch)
                .bind(department)
                .bind(&user)
                .bind(now)
                .fetch_all(&mut *self.connection)
                .await?
                .into_iter()
                .map(|row| row.try_get::<Value, _>("x"))
                .collect::<Result<Vec<_>, _>>()?;
            let jobs = format!(
                "SELECT to_jsonb(x) x FROM (SELECT p.id,p.item_id,p.kind,p.state,p.error,p.attempts,p.created_at \
                 FROM legal_processing_jobs p JOIN legal_items i ON i.id=p.item_id WHERE {visibility} \
                 ORDER BY p.created_at DESC LIMIT 100) x"
            );
            let jobs = self
                .rows(&jobs, &company, branch, department, &user)
                .await?;
            let invitations = format!(
                "SELECT to_jsonb(x) x FROM (SELECT j.id,s.item_id,j.state,j.error,j.attempts,j.created_at \
                 FROM legal_invitation_jobs j JOIN legal_shares s ON s.id=j.share_id \
                 JOIN legal_items i ON i.id=s.item_id WHERE {visibility} \
                 ORDER BY j.created_at DESC LIMIT 100) x"
            );
            let invitations = self
                .rows(&invitations, &company, branch, department, &user)
                .await?;
            Ok(json!({
                "asOf": now,
                "registers": registers,
                "upcoming": upcoming,
                "workflows": workflows,
                "costs": costs,
                "access": access,
                "jobs": jobs,
                "invitations": invitations,
            }))
        })
    }

    fn retention<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        id: Option<&'a str>,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let policies = sqlx::query(
                "SELECT to_jsonb(p) x FROM legal_retention_policies p \
                 WHERE p.company_id=$1 ORDER BY p.created_at DESC,p.id",
            )
            .bind(actor.company_id.as_str())
            .fetch_all(&mut *self.connection)
            .await?
            .into_iter()
            .map(|row| row.try_get::<Value, _>("x"))
            .collect::<Result<Vec<_>, _>>()?;
            let (assignment, requests) = if let Some(id) = id {
                self.require_item(actor, id).await?;
                let assignment = sqlx::query(
                    "SELECT to_jsonb(a) x FROM legal_retention_assignments a WHERE a.item_id=$1",
                )
                .bind(id)
                .fetch_optional(&mut *self.connection)
                .await?
                .map(|row| row.try_get::<Value, _>("x"))
                .transpose()?;
                let requests = sqlx::query(
                    "SELECT to_jsonb(d) x FROM legal_destructions d \
                     WHERE d.item_id=$1 ORDER BY d.created_at DESC,d.id",
                )
                .bind(id)
                .fetch_all(&mut *self.connection)
                .await?
                .into_iter()
                .map(|row| row.try_get::<Value, _>("x"))
                .collect::<Result<Vec<_>, _>>()?;
                (assignment, requests)
            } else {
                (None, Vec::new())
            };
            Ok(json!({"policies": policies, "assignment": assignment, "requests": requests}))
        })
    }

    fn governance<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        id: Option<&'a str>,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let forms = sqlx::query(
                "SELECT to_jsonb(f) x FROM legal_intake_forms f \
                 WHERE f.company_id=$1 ORDER BY f.id",
            )
            .bind(actor.company_id.as_str())
            .fetch_all(&mut *self.connection)
            .await?
            .into_iter()
            .map(|row| row.try_get::<Value, _>("x"))
            .collect::<Result<Vec<_>, _>>()?;
            let authorities = if let Some(id) = id {
                self.require_item(actor, id).await?;
                sqlx::query("SELECT to_jsonb(a) x FROM legal_authorities a WHERE a.item_id=$1 ORDER BY a.id")
                    .bind(id)
                    .fetch_all(&mut *self.connection)
                    .await?
                    .into_iter()
                    .map(|row| row.try_get::<Value, _>("x"))
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                Vec::new()
            };
            let settings =
                sqlx::query("SELECT to_jsonb(s) x FROM legal_settings s WHERE s.company_id=$1")
                    .bind(actor.company_id.as_str())
                    .fetch_optional(&mut *self.connection)
                    .await?
                    .map(|row| row.try_get::<Value, _>("x"))
                    .transpose()?;
            Ok(json!({"forms": forms, "authorities": authorities, "settings": settings}))
        })
    }

    fn law_corpus<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        rule_id: Option<&'a str>,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            if let Some(rule_id) = rule_id {
                self.require_item(actor, rule_id).await?;
            }
            let visibility = self.visibility(actor);
            let rule_visibility = visibility_for(actor, "rule");
            let branch = actor.branch_id.as_ref().map(|value| value.as_str());
            let department = actor.department_id.as_ref().map(|value| value.as_str());
            let company = actor.company_id.as_str().to_owned();
            let user = actor.user_id.as_str().to_owned();
            let mut collected: Vec<(&'static str, Vec<Value>)> = Vec::new();
            for (key, table, column, fields) in [
                ("sources", "legal_law_sources", "rule_id", "c.*"),
                ("revisions", "legal_law_revisions", "rule_id", "c.*"),
                ("applicability", "legal_law_applicability", "rule_id", "c.*"),
                ("textReviews", "legal_text_reviews", "item_id", "c.*"),
            ] {
                let sql = format!(
                    "SELECT to_jsonb(x) x FROM (SELECT {fields},i.title record_title FROM {table} c \
                     JOIN legal_items i ON i.id=c.{column} WHERE {visibility} \
                     {filter} ORDER BY c.created_at DESC,c.id DESC LIMIT {AUXILIARY_ROW_LIMIT}) x",
                    filter = if rule_id.is_some() { "AND i.id=$5" } else { "" }
                );
                let rows = self
                    .rows_with_rule(&sql, &company, branch, department, &user, rule_id)
                    .await?;
                collected.push((key, rows));
            }
            let checks = format!(
                "SELECT to_jsonb(x) x FROM (SELECT c.id,c.source_id,c.company_id,c.rule_id,c.check_date,\
                 c.state,c.attempts,c.checked_at,c.checksum,c.error,c.candidate_revision_id,c.created_at,\
                 i.title record_title FROM legal_law_source_checks c JOIN legal_items i ON i.id=c.rule_id \
                 WHERE {visibility} {filter} ORDER BY c.created_at DESC,c.id DESC LIMIT {AUXILIARY_ROW_LIMIT}) x",
                filter = if rule_id.is_some() { "AND i.id=$5" } else { "" }
            );
            let checks = self
                .rows_with_rule(&checks, &company, branch, department, &user, rule_id)
                .await?;
            let impacts = format!(
                "SELECT to_jsonb(x) x FROM (SELECT c.id check_id,i.id item_id,i.title,i.state,i.due_date,\
                 i.version::bigint version FROM legal_law_source_checks c \
                 JOIN legal_items rule ON rule.id=c.rule_id \
                 JOIN legal_links l ON l.source_id=rule.id \
                 JOIN legal_items i ON i.id=l.target_id \
                 WHERE c.state='pending_review' AND {rule_visibility} AND {visibility} \
                 {filter} ORDER BY c.created_at DESC,i.id LIMIT {AUXILIARY_ROW_LIMIT}) x",
                filter = if rule_id.is_some() {
                    "AND rule.id=$5"
                } else {
                    ""
                }
            );
            let mut impacts_query = sqlx::query(AssertSqlSafe(impacts.as_str()))
                .bind(&company)
                .bind(branch)
                .bind(department)
                .bind(&user);
            if let Some(rule_id) = rule_id {
                impacts_query = impacts_query.bind(rule_id);
            }
            let impacts = impacts_query
                .fetch_all(&mut *self.connection)
                .await?
                .into_iter()
                .map(|row| row.try_get::<Value, _>("x"))
                .collect::<Result<Vec<_>, _>>()?;
            let chunks = format!(
                "SELECT to_jsonb(x) x FROM (SELECT c.*,i.title record_title FROM legal_source_chunks c \
                 JOIN legal_documents d ON d.id=c.document_id JOIN legal_items i ON i.id=c.item_id \
                 WHERE {visibility} {filter} AND NOT EXISTS(SELECT 1 FROM legal_disposals x WHERE x.document_id=c.document_id) \
                 AND NOT EXISTS(SELECT 1 FROM legal_destructions x WHERE x.item_id=i.id AND x.state IN ('executing','completed')) \
                 AND (d.object_key IS NULL OR EXISTS(SELECT 1 FROM attachment_links l JOIN attachments f ON f.id=l.attachment_id \
                 WHERE l.id=d.attachment_link_id AND l.state='bound' AND f.company_id=i.company_id \
                 AND f.source_state='available' AND f.revoked_at IS NULL AND f.checksum_sha256=d.checksum)) \
                 ORDER BY c.document_id,c.page,c.id LIMIT {AUXILIARY_CHUNK_LIMIT}) x",
                filter = if rule_id.is_some() { "AND i.id=$5" } else { "" }
            );
            let chunks = self
                .rows_with_rule(&chunks, &company, branch, department, &user, rule_id)
                .await?;
            let mut sources = Vec::new();
            let mut revisions = Vec::new();
            let mut applicability = Vec::new();
            let mut text_reviews = Vec::new();
            for (key, rows) in collected {
                match key {
                    "sources" => sources = rows,
                    "revisions" => revisions = rows,
                    "applicability" => applicability = rows,
                    "textReviews" => text_reviews = rows,
                    _ => {}
                }
            }
            Ok(json!({
                "sources": sources,
                "revisions": revisions,
                "applicability": applicability,
                "textReviews": text_reviews,
                "checks": checks,
                "chunks": chunks,
                "impacts": impacts,
                "notice": "Official-source changes and extracted text remain pending until independently reviewed. Existing deadlines require an explicit owner decision.",
            }))
        })
    }

    fn knowledge<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        query: &'a str,
        as_of: &'a str,
        item_id: Option<&'a str>,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let visibility = self.visibility(actor);
            let branch = actor.branch_id.as_ref().map(|value| value.as_str());
            let department = actor.department_id.as_ref().map(|value| value.as_str());
            let company = actor.company_id.as_str().to_owned();
            let user = actor.user_id.as_str().to_owned();
            // Binds 1-4 are the exact retained visibility; the search term
            // follows at 5-6 and the Gregorian date at 7-10 so the same
            // statements also serve the citation read.
            let law_sql = format!(
                "SELECT to_jsonb(x) x FROM (SELECT jsonb_build_object({LAW_FIELDS}) || \
                 jsonb_build_object('rank',ts_rank_cd(c.search,websearch_to_tsquery('simple',$5))+word_similarity($6,c.text)) x \
                 FROM legal_source_chunks c JOIN legal_law_revisions r ON r.id=c.revision_id \
                 JOIN legal_law_sources s ON s.id=r.source_id JOIN legal_documents d ON d.id=c.document_id \
                 JOIN legal_items i ON i.id=c.item_id WHERE {visibility} AND {LAW_AVAILABILITY} AND {UNAMBIGUOUS_REVISION} \
                 AND (c.search@@websearch_to_tsquery('simple',$11) OR c.text %> $12 OR strpos(lower(c.text),lower($13))>0) \
                 ORDER BY ts_rank_cd(c.search,websearch_to_tsquery('simple',$5))+word_similarity($6,c.text) DESC,\
                 r.effective_from DESC,c.id LIMIT 30) s"
            );
            let law_sources = sqlx::query(AssertSqlSafe(law_sql.as_str()))
                .bind(&company)
                .bind(branch)
                .bind(department)
                .bind(&user)
                .bind(query)
                .bind(query)
                .bind(as_of)
                .bind(as_of)
                .bind(as_of)
                .bind(as_of)
                .bind(query)
                .bind(query)
                .bind(query)
                .fetch_all(&mut *self.connection)
                .await?
                .into_iter()
                .map(|row| row.try_get::<Value, _>("x"))
                .collect::<Result<Vec<_>, _>>()?;
            let conflicts_sql = format!(
                "SELECT count(DISTINCT r.source_id)::bigint FROM legal_law_revisions r \
                 JOIN legal_law_sources s ON s.id=r.source_id JOIN legal_documents d ON d.id=r.document_id \
                 JOIN legal_items i ON i.id=r.rule_id WHERE {visibility} AND {LAW_AVAILABILITY} \
                 AND NOT {UNAMBIGUOUS_REVISION}"
            );
            let conflicts = sqlx::query_scalar::<_, i64>(AssertSqlSafe(conflicts_sql.as_str()))
                .bind(&company)
                .bind(branch)
                .bind(department)
                .bind(&user)
                .bind("")
                .bind("")
                .bind(as_of)
                .bind(as_of)
                .bind(as_of)
                .bind(as_of)
                .fetch_one(&mut *self.connection)
                .await?;
            let reviewed_sql = format!(
                "SELECT to_jsonb(x) x FROM (SELECT c.id,'document:'||c.id \"sourceId\",'document' kind,\
                 i.id item_id,i.title,d.id document_id,d.name,d.version::bigint version,d.checksum,\
                 c.text,c.text excerpt,CASE WHEN c.page_mapping THEN c.page ELSE NULL END page,\
                 c.page_mapping,c.section,t.id text_review_id,\
                 ts_rank_cd(c.search,websearch_to_tsquery('simple',$5))+word_similarity($6,c.text) rank \
                 FROM legal_source_chunks c JOIN legal_text_reviews t ON t.id=c.text_review_id AND t.state='approved' \
                 JOIN legal_documents d ON d.id=c.document_id AND d.checksum=c.document_checksum \
                 JOIN legal_items i ON i.id=c.item_id WHERE {visibility} AND i.kind<>'rule' AND {CLEAN_DOCUMENT} \
                 AND (c.search@@websearch_to_tsquery('simple',$5) OR c.text %> $6 OR strpos(lower(c.text),lower($7))>0) \
                 ORDER BY ts_rank_cd(c.search,websearch_to_tsquery('simple',$5))+word_similarity($6,c.text) DESC,\
                 d.created_at DESC,c.id LIMIT 30) x"
            );
            let reviewed = sqlx::query(AssertSqlSafe(reviewed_sql.as_str()))
                .bind(&company)
                .bind(branch)
                .bind(department)
                .bind(&user)
                .bind(query)
                .bind(query)
                .bind(query)
                .fetch_all(&mut *self.connection)
                .await?
                .into_iter()
                .map(|row| row.try_get::<Value, _>("x"))
                .collect::<Result<Vec<_>, _>>()?;
            let authored_sql = format!(
                "SELECT to_jsonb(x) x FROM (SELECT d.id,d.id \"sourceId\",'document' kind,i.id item_id,i.title,\
                 d.id document_id,d.name,d.version::bigint version,d.checksum,d.body text,\
                 substring(d.body from greatest(1,strpos(lower(d.body),lower($5))-120) for 500) excerpt,\
                 NULL::int page,'' section FROM legal_documents d JOIN legal_items i ON i.id=d.item_id \
                 WHERE {visibility} AND i.kind<>'rule' AND d.object_key IS NULL AND d.media_type='text/plain' \
                 AND {CLEAN_DOCUMENT} AND strpos(lower(d.body),lower($5))>0 \
                 ORDER BY i.updated_at DESC,d.version DESC LIMIT 20) x"
            );
            let authored = sqlx::query(AssertSqlSafe(authored_sql.as_str()))
                .bind(&company)
                .bind(branch)
                .bind(department)
                .bind(&user)
                .bind(query)
                .fetch_all(&mut *self.connection)
                .await?
                .into_iter()
                .map(|row| row.try_get::<Value, _>("x"))
                .collect::<Result<Vec<_>, _>>()?;
            // Bounded authored-text presenter read. The same visibility and
            // clean-source predicate as the former TS `authoredItem` projection;
            // only an owner-issued, parsed item id can select rows.
            let authored_items = match item_id {
                None => Vec::new(),
                Some(item) => {
                    let authored_item_sql = format!(
                        "SELECT to_jsonb(x) x FROM (SELECT d.id,d.id \"sourceId\",'document' kind,\
                         i.id item_id,i.title,d.id document_id,d.name,d.version::bigint version,\
                         d.checksum,d.body text,d.body excerpt,NULL::int page,'' section \
                         FROM legal_documents d JOIN legal_items i ON i.id=d.item_id \
                         WHERE i.id=$5 AND {visibility} AND i.kind<>'rule' AND d.object_key IS NULL \
                         AND d.media_type='text/plain' AND length(d.body)>0 AND {CLEAN_DOCUMENT} \
                         ORDER BY d.version DESC LIMIT 5) x"
                    );
                    sqlx::query(AssertSqlSafe(authored_item_sql.as_str()))
                        .bind(&company)
                        .bind(branch)
                        .bind(department)
                        .bind(&user)
                        .bind(item)
                        .fetch_all(&mut *self.connection)
                        .await?
                        .into_iter()
                        .map(|row| row.try_get::<Value, _>("x"))
                        .collect::<Result<Vec<_>, _>>()?
                }
            };
            let mut documents = reviewed;
            documents.extend(authored);
            let mut sources = documents.clone();
            sources.extend(law_sources.clone());
            let now = now_millis();
            self.record_reads(actor, &law_sources, "law.knowledge.read", now)
                .await?;
            self.record_reads(actor, &documents, "knowledge.read", now)
                .await?;
            let notice = if conflicts > 0 {
                "Overlapping approved law revisions need independent review. Conflicting sources are excluded; no legal conclusion can be inferred for them."
            } else if !sources.is_empty() {
                "Review each cited immutable version and exact page or section before relying on its text. Extracted file text and official laws require independent review."
            } else {
                "No accessible reviewed source matched. Evidence is insufficient; request the missing documents or independently approved official law revision."
            };
            Ok(json!({
                "query": query,
                "asOf": as_of,
                "sources": sources,
                "conflicts": conflicts,
                "notice": notice,
                "authoredItems": authored_items,
            }))
        })
    }

    fn law_citation<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        chunk_id: &'a str,
        as_of: &'a str,
        now: i64,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            self.citation_rows.clear();
            let visibility = self.visibility(actor);
            let sql = format!(
                "SELECT to_jsonb(x) x FROM (SELECT jsonb_build_object({LAW_FIELDS}) x \
                 FROM legal_source_chunks c JOIN legal_law_revisions r ON r.id=c.revision_id \
                 JOIN legal_law_sources s ON s.id=r.source_id JOIN legal_documents d ON d.id=c.document_id \
                 JOIN legal_items i ON i.id=c.item_id WHERE c.id=$11 AND {visibility} \
                 AND {LAW_AVAILABILITY} AND {UNAMBIGUOUS_REVISION} LIMIT 1) s"
            );
            let source = sqlx::query(AssertSqlSafe(sql.as_str()))
                .bind(actor.company_id.as_str())
                .bind(actor.branch_id.as_ref().map(|value| value.as_str()))
                .bind(actor.department_id.as_ref().map(|value| value.as_str()))
                .bind(actor.user_id.as_str())
                .bind("")
                .bind("")
                .bind(as_of)
                .bind(as_of)
                .bind(as_of)
                .bind(as_of)
                .bind(chunk_id)
                .fetch_optional(&mut *self.connection)
                .await?
                .map(|row| row.try_get::<Value, _>("x"))
                .transpose()?;
            let Some(source) = source else {
                return Err(BusinessError::new(
                    FailureKind::NotFound,
                    "LEGAL_CITATION_UNAVAILABLE",
                    "The cited law source is unavailable, unapproved, conflicting or not applicable on this date.",
                )
                .into());
            };
            self.record_reads(
                actor,
                std::slice::from_ref(&source),
                "law.citation.read",
                now,
            )
            .await?;
            let item_id = source
                .get("item_id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let source_url = source
                .get("source_url")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let page = source.get("page").and_then(Value::as_i64);
            let href = item_id
                .bytes()
                .map(|b| {
                    if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                        (b as char).to_string()
                    } else {
                        format!("%{b:02X}")
                    }
                })
                .collect::<String>();
            let original = if let Some(page) = page.filter(|_| source_url.ends_with(".pdf")) {
                format!("{source_url}#page={page}")
            } else {
                source_url.to_owned()
            };
            let mut reply = source;
            if let Some(object) = reply.as_object_mut() {
                object.insert("asOf".into(), json!(as_of));
                object.insert("href".into(), json!(format!("/legal?record={href}")));
                object.insert("originalUrl".into(), json!(original));
                object.insert(
                    "notice".into(),
                    json!("The quotation and original version are retained for review. Legal interpretation still requires an independent legal reviewer."),
                );
            }
            Ok(reply)
        })
    }

    fn references<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        item_id: &'a str,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            self.require_item(actor, item_id).await?;
            let rows = sqlx::query(
                "SELECT to_jsonb(x) x FROM (SELECT target_module,target_id FROM legal_native_references \
                 WHERE item_id=$1 ORDER BY ordinal LIMIT 50) x",
            )
            .bind(item_id)
            .fetch_all(&mut *self.connection)
            .await?
            .into_iter()
            .map(|row| row.try_get::<Value, _>("x"))
            .collect::<Result<Vec<_>, _>>()?;
            Ok(Value::Array(rows))
        })
    }

    fn trust<'a>(&'a mut self, actor: &'a LegalAuxiliaryActor) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let rows = sqlx::query(
                "SELECT to_jsonb(x) x FROM (SELECT id,kind,name,source,checksum,state,created_by,\
                 approved_by,version FROM legal_trust_material WHERE company_id=$1 \
                 ORDER BY created_at DESC,id) x",
            )
            .bind(actor.company_id.as_str())
            .fetch_all(&mut *self.connection)
            .await?
            .into_iter()
            .map(|row| row.try_get::<Value, _>("x"))
            .collect::<Result<Vec<_>, _>>()?;
            Ok(Value::Array(rows))
        })
    }

    fn runtime_health<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        now: i64,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            // The retained order is preserved: permission (already enforced
            // in dispatch), then the fixed task table, then the Company
            // capability probe bound only to the selected Company.
            let predicate = self
                .runtime_health_feature_predicate
                .as_deref()
                .unwrap_or("TRUE");
            if !valid_runtime_health_feature_predicate(predicate) {
                return Err(BusinessError::new(
                    FailureKind::Unavailable,
                    "LEGAL_RUNTIME_HEALTH_CONFIGURATION_INVALID",
                    "Use one code-owned runtime-health feature predicate.",
                )
                .into());
            }
            let rows = sqlx::query(legal_runtime_health_sql())
                .fetch_all(&mut *self.connection)
                .await?;
            let mut tasks = Vec::with_capacity(rows.len());
            for row in rows {
                tasks.push(json!({
                    "task": row.try_get::<String, _>("task")?,
                    "heartbeat_at": row.try_get::<i64, _>("heartbeat_at")?,
                    "last_success_at": row.try_get::<Option<i64>, _>("last_success_at")?,
                    "failure_count": i64::from(row.try_get::<i32, _>("failure_count")?),
                    "last_error": row.try_get::<Option<String>, _>("last_error")?,
                }));
            }
            let settings = render_legal_runtime_predicate("$1", false, predicate);
            let probe = render_legal_capability_probe(&settings);
            // Audited: the only dynamic part is the code-owned predicate
            // validated above; the single bind is the selected Company.
            let ready = sqlx::query(AssertSqlSafe(probe.as_str()))
                .bind(actor.company_id.as_str())
                .fetch_optional(&mut *self.connection)
                .await?
                .is_some();
            Ok(runtime_health_payload(ready, tasks, now))
        })
    }

    fn people<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        query: &'a LegalPeopleQuery,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            // The item lookup re-applies the retained visibility predicate
            // and supplies both scope dimensions. Purchase admission stays
            // with composition, as for every auxiliary read.
            let item = match &query.item_id {
                Some(id) => {
                    let sql = format!(
                        "SELECT i.branch_id,i.department_id FROM legal_items i \
                         WHERE i.id=$5 AND {}",
                        self.visibility(actor)
                    );
                    let row = sqlx::query(AssertSqlSafe(sql.as_str()))
                        .bind(actor.company_id.as_str())
                        .bind(actor.branch_id.as_ref().map(|value| value.as_str()))
                        .bind(actor.department_id.as_ref().map(|value| value.as_str()))
                        .bind(actor.user_id.as_str())
                        .bind(id.as_str())
                        .fetch_optional(&mut *self.connection)
                        .await?
                        .ok_or_else(|| {
                            BusinessError::new(
                                FailureKind::NotFound,
                                "LEGAL_NOT_FOUND",
                                "Legal record is unavailable in your current scope.",
                            )
                        })?;
                    Some((
                        row.try_get::<Option<String>, _>("branch_id")?,
                        row.try_get::<Option<String>, _>("department_id")?,
                    ))
                }
                None => None,
            };
            let (branch, department) = people_scope(actor, query, item)?;
            for (unit, kind) in [
                (query.branch_id.as_deref(), "branch"),
                (query.department_id.as_deref(), "department"),
            ] {
                if let Some(unit) = unit {
                    let found = sqlx::query_scalar::<_, i32>(PEOPLE_ACTIVE_UNIT_SQL)
                        .bind(unit)
                        .bind(actor.company_id.as_str())
                        .bind(kind)
                        .fetch_optional(&mut *self.connection)
                        .await?;
                    if found.is_none() {
                        return Err(BusinessError::new(
                            FailureKind::Forbidden,
                            "LEGAL_SCOPE",
                            "Choose an active unit in this Company.",
                        )
                        .into());
                    }
                }
            }
            if let (Some(branch), Some(department)) = (&branch, &department) {
                let found = sqlx::query_scalar::<_, i32>(PEOPLE_DEPARTMENT_IN_BRANCH_SQL)
                    .bind(department.as_str())
                    .bind(actor.company_id.as_str())
                    .bind(branch.as_str())
                    .fetch_optional(&mut *self.connection)
                    .await?;
                if found.is_none() {
                    return Err(BusinessError::new(
                        FailureKind::Forbidden,
                        "LEGAL_SCOPE",
                        "Choose a Department in this Branch.",
                    )
                    .into());
                }
            }
            let rows = sqlx::query(PEOPLE_SQL)
                .bind(actor.company_id.as_str())
                .bind(branch.as_deref())
                .bind(department.as_deref())
                .bind(query.purpose.permission())
                .bind(query.role.as_deref())
                .bind(query.search.as_str())
                .bind(query.item_id.as_deref())
                .bind(query.purpose.as_str())
                .fetch_all(&mut *self.connection)
                .await?;
            let mut people = Vec::with_capacity(rows.len());
            for row in rows {
                people.push(json!({
                    "id": row.try_get::<String, _>("id")?,
                    "name": row.try_get::<String, _>("name")?,
                    "role": row.try_get::<String, _>("role")?,
                }));
            }
            let self_name = sqlx::query_scalar::<_, String>(PEOPLE_SELF_NAME_SQL)
                .bind(actor.user_id.as_str())
                .bind(actor.company_id.as_str())
                .fetch_optional(&mut *self.connection)
                .await?;
            Ok(Value::Array(dedupe_people(
                people,
                actor.user_id.as_str(),
                self_name.as_deref(),
            )))
        })
    }

    fn saved_views<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            let rows = sqlx::query(
                "SELECT to_jsonb(x) x FROM (SELECT name,query FROM legal_saved_views \
                 WHERE company_id=$1 AND user_id=$2 ORDER BY name LIMIT 100) x",
            )
            .bind(actor.company_id.as_str())
            .bind(actor.user_id.as_str())
            .fetch_all(&mut *self.connection)
            .await?
            .into_iter()
            .map(|row| row.try_get::<Value, _>("x"))
            .collect::<Result<Vec<_>, _>>()?;
            Ok(Value::Array(rows))
        })
    }

    fn ai_history<'a>(
        &'a mut self,
        actor: &'a LegalAuxiliaryActor,
        item_id: &'a str,
        authority: Option<&'a AiHistoryAuthority>,
    ) -> LegalAuxiliaryFuture<'a, Value> {
        Box::pin(async move {
            self.ready().await?;
            // A composition witness is re-checked against the owner's own
            // settings in this same Holding unit; with no witness the owner
            // derives both facts here. Neither grants anything by itself.
            let company_enabled = sqlx::query_scalar::<_, bool>(
                "SELECT enabled FROM legal_settings WHERE company_id=$1",
            )
            .bind(actor.company_id.as_str())
            .fetch_optional(&mut *self.connection)
            .await?
            .unwrap_or(false);
            let witness_enabled = authority.is_none_or(|authority| authority.company_enabled);
            if !company_enabled || !witness_enabled {
                return Err(BusinessError::new(
                    FailureKind::Forbidden,
                    "LEGAL_DISABLED",
                    "Legal is not enabled for this Company.",
                )
                .into());
            }
            let purchased = match authority {
                Some(authority) => authority.item_purchased_history,
                None => {
                    // Owner-derived admission mirrors the TypeScript access
                    // gate: only enforced mode denies on the history
                    // purpose; disabled/shadow never deny here (the TS
                    // caller already enforced or observed in its own unit).
                    let mode = match self.ai_history_purchase_mode {
                        Some(mode) => Ok(mode),
                        None => resolve_ai_history_purchase_mode(
                            std::env::var("ERPX_LEGAL_PACKAGE_ENFORCEMENT")
                                .ok()
                                .as_deref(),
                            std::env::var("ERPX_ENVIRONMENT").ok().as_deref(),
                        ),
                    };
                    match mode.map_err(LegalAuxiliaryError::from)? {
                        AiHistoryPurchaseMode::Enforced => {
                            sqlx::query_scalar::<_, bool>(AI_HISTORY_PURCHASE_SQL)
                                .bind(actor.company_id.as_str())
                                .fetch_one(&mut *self.connection)
                                .await?
                        }
                        AiHistoryPurchaseMode::Disabled | AiHistoryPurchaseMode::Shadow => true,
                    }
                }
            };
            if !purchased {
                return Err(BusinessError::new(
                    FailureKind::Forbidden,
                    "PACKAGE_REQUIRED",
                    "This Legal source requires its purchased capability or retained history.",
                )
                .into());
            }
            self.require_item(actor, item_id).await?;
            let rows = sqlx::query(
                "SELECT to_jsonb(x) x FROM (SELECT id,source_version,question,proposal,state,error,created_at \
                 FROM legal_ai_proposals WHERE item_id=$1 AND created_by=$2 \
                 ORDER BY created_at DESC,id LIMIT 30) x",
            )
            .bind(item_id)
            .bind(actor.user_id.as_str())
            .fetch_all(&mut *self.connection)
            .await?
            .into_iter()
            .map(|row| row.try_get::<Value, _>("x"))
            .collect::<Result<Vec<_>, _>>()?;
            Ok(Value::Array(rows))
        })
    }
}

impl PgLegalAuxiliaryReads<'_> {
    // Kept as a separate name so the owner-bound `assigned` query is explicit
    // about its fifth bind parameter.
    async fn query_owner(
        &mut self,
        sql: &str,
        actor: &LegalAuxiliaryActor,
    ) -> Result<Vec<Value>, LegalAuxiliaryError> {
        let rows = sqlx::query(AssertSqlSafe(sql))
            .bind(actor.company_id.as_str())
            .bind(actor.branch_id.as_ref().map(|value| value.as_str()))
            .bind(actor.department_id.as_ref().map(|value| value.as_str()))
            .bind(actor.user_id.as_str())
            .bind(actor.user_id.as_str())
            .fetch_all(&mut *self.connection)
            .await?;
        rows.into_iter()
            .map(|row| Ok(row.try_get::<Value, _>("x")?))
            .collect()
    }

    async fn rows_with_rule(
        &mut self,
        sql: &str,
        company: &str,
        branch: Option<&str>,
        department: Option<&str>,
        user: &str,
        rule_id: Option<&str>,
    ) -> Result<Vec<Value>, LegalAuxiliaryError> {
        let mut query = sqlx::query(AssertSqlSafe(sql))
            .bind(company)
            .bind(branch)
            .bind(department)
            .bind(user);
        if let Some(rule_id) = rule_id {
            query = query.bind(rule_id);
        }
        let rows = query.fetch_all(&mut *self.connection).await?;
        rows.into_iter()
            .map(|row| Ok(row.try_get::<Value, _>("x")?))
            .collect()
    }
}

/// Shared unavailable mapper for the owner HTTP adapter.
pub fn legal_auxiliary_business_error(error: LegalAuxiliaryError) -> BusinessError {
    match error {
        erpx_platform_runtime_server::public::postgres::PgTransactionError::Business(error) => {
            error
        }
        erpx_platform_runtime_server::public::postgres::PgTransactionError::Persistence(_) => {
            BusinessError::new(
                FailureKind::Unavailable,
                "LEGAL_UNAVAILABLE",
                "The Legal service is unavailable.",
            )
        }
    }
}

/// Guard kept next to the adapter so an unmounted caller cannot silently use a
/// non-serializable connection.
pub async fn require_auxiliary_transaction(
    connection: &mut PgConnection,
) -> Result<(), LegalAuxiliaryError> {
    require_transaction(connection).await
}

#[cfg(test)]
mod inspection_source_tests {
    use super::{
        AI_HISTORY_PURCHASE_SQL, INSPECTION_SOURCE_SQL, PEOPLE_ACTIVE_UNIT_SQL,
        PEOPLE_DEPARTMENT_IN_BRANCH_SQL, PEOPLE_SQL, RUNTIME_HEALTH_NOTICE, dedupe_people,
    };
    use serde_json::json;

    /// The native SQL is the exact parameterized replacement of the removed
    /// TypeScript read: same projection, same join, same two binds (as $1/$2).
    #[test]
    fn inspection_source_sql_is_the_native_replacement() {
        assert_eq!(
            INSPECTION_SOURCE_SQL,
            "SELECT i.id,i.version::int version FROM legal_items i JOIN legal_documents d \
             ON d.item_id=i.id WHERE d.id=$1 AND i.company_id=$2"
        );
        assert_eq!(INSPECTION_SOURCE_SQL.matches('$').count(), 2);
        assert!(INSPECTION_SOURCE_SQL.contains("i.company_id=$2"));
        assert!(!INSPECTION_SOURCE_SQL.contains('?'));
        assert!(!INSPECTION_SOURCE_SQL.to_uppercase().contains("UPDATE"));
        assert!(!INSPECTION_SOURCE_SQL.to_uppercase().contains("DELETE"));
        assert!(!INSPECTION_SOURCE_SQL.to_uppercase().contains("FOR UPDATE"));
    }

    /// The enforced AI-history purchase predicate binds only the Company and
    /// admits solely the started non-inactive `legal` v1 grant or a valid
    /// retained history right for it.
    #[test]
    fn ai_history_purchase_sql_is_the_legal_history_predicate() {
        assert_eq!(AI_HISTORY_PURCHASE_SQL.matches('$').count(), 2);
        assert!(AI_HISTORY_PURCHASE_SQL.contains("company_package_grants g WHERE g.company_id=$1"));
        assert!(AI_HISTORY_PURCHASE_SQL.contains("g.package_id='legal' AND g.package_version=1"));
        assert!(AI_HISTORY_PURCHASE_SQL.contains("g.state<>'inactive'"));
        assert!(
            AI_HISTORY_PURCHASE_SQL
                .contains("company_package_history_rights h WHERE h.company_id=$1")
        );
        assert!(
            AI_HISTORY_PURCHASE_SQL.contains("h.source_grant_version>0 AND h.source_event_id<>''")
        );
        assert!(!AI_HISTORY_PURCHASE_SQL.contains('?'));
        assert!(!AI_HISTORY_PURCHASE_SQL.to_uppercase().contains("UPDATE"));
        assert!(!AI_HISTORY_PURCHASE_SQL.to_uppercase().contains("DELETE"));
    }

    /// The people picker keeps every retained predicate with eight numbered
    /// binds and stays read-only; the unit probes bind id, Company and kind.
    #[test]
    fn people_sql_is_the_retained_picker_predicate() {
        for numbered in ["$1", "$2", "$3", "$4", "$5", "$6", "$7", "$8"] {
            assert!(PEOPLE_SQL.contains(numbered), "{numbered}");
        }
        assert!(!PEOPLE_SQL.contains('?'));
        assert!(PEOPLE_SQL.contains("legal_person_eligible(a.company_id,a.user_id,$2,$3,$4)"));
        assert!(PEOPLE_SQL.contains("iam_assignment_active(a.id,"));
        assert!(PEOPLE_SQL.contains("a.scope_node_id=$2"));
        assert!(PEOPLE_SQL.contains("a.scope_node_id=$3"));
        assert!(PEOPLE_SQL.contains("iam_role_allows(a.role,a.company_id,$4)"));
        assert!(PEOPLE_SQL.contains("a.role=$5"));
        assert!(PEOPLE_SQL.contains("$8!='reviewer'"));
        assert!(PEOPLE_SQL.contains("legal_members"));
        assert!(PEOPLE_SQL.contains("ORDER BY name,id,a.role LIMIT 100"));
        for write in ["INSERT INTO", "DELETE ", "FOR UPDATE", "FOR SHARE"] {
            assert!(!PEOPLE_SQL.to_uppercase().contains(write), "{write}");
        }
        assert_eq!(
            PEOPLE_ACTIVE_UNIT_SQL,
            "SELECT 1 FROM organization_nodes WHERE id=$1 AND company_id=$2 AND kind=$3 AND status='active'"
        );
        assert_eq!(
            PEOPLE_DEPARTMENT_IN_BRANCH_SQL,
            "SELECT 1 FROM organization_nodes WHERE id=$1 AND company_id=$2 AND branch_id=$3 AND status='active'"
        );
    }

    #[test]
    fn people_rows_dedupe_by_person_and_rename_only_self() {
        let rows = vec![
            json!({"id":"user-two","name":"Beta","role":"legal_manager"}),
            json!({"id":"user-one","name":"Legal Name","role":"legal_manager"}),
            json!({"id":"user-one","name":"Legal Name","role":"legal_requester"}),
            json!({"name":"No identity","role":"legal_manager"}),
        ];
        assert_eq!(
            dedupe_people(rows.clone(), "user-one", Some("Display Name")),
            vec![
                json!({"id":"user-two","name":"Beta","role":"legal_manager"}),
                json!({"id":"user-one","name":"Display Name","role":"legal_manager"}),
            ]
        );
        assert_eq!(
            dedupe_people(rows, "user-one", None)[1]["name"],
            json!("Legal Name")
        );
    }

    /// The retained task statement is fixed and read-only, and the Company
    /// probe binds only the Company through the code-owned predicate.
    #[test]
    fn runtime_health_sql_is_the_retained_pair() {
        use crate::adapters::legal_runtime_gate_sources::{
            legal_runtime_health_sql, render_legal_capability_probe,
            render_legal_runtime_predicate,
        };
        assert_eq!(
            legal_runtime_health_sql(),
            "SELECT task,heartbeat_at,last_success_at,failure_count,last_error FROM legal_runtime_health ORDER BY task"
        );
        let dev =
            render_legal_capability_probe(&render_legal_runtime_predicate("$1", false, "TRUE"));
        assert_eq!(
            dev,
            "SELECT 1 WHERE EXISTS(SELECT 1 FROM legal_settings runtime_legal_settings WHERE runtime_legal_settings.company_id=$1 AND runtime_legal_settings.enabled AND TRUE)"
        );
        assert_eq!(dev.matches('$').count(), 1);
        assert!(!dev.contains('?'));
        for write in ["INSERT INTO", "DELETE ", "FOR UPDATE", "FOR SHARE"] {
            assert!(!legal_runtime_health_sql().to_uppercase().contains(write), "{write}");
            assert!(!dev.to_uppercase().contains(write), "{write}");
        }
    }

    #[test]
    fn runtime_health_payload_adds_only_the_stale_flag() {
        use super::runtime_health_payload;
        let now = 1_000_000;
        let payload = runtime_health_payload(
            true,
            vec![
                json!({"task":"fresh","heartbeat_at":now,"last_success_at":null,"failure_count":0,"last_error":null}),
                json!({"task":"old","heartbeat_at":0,"last_success_at":90,"failure_count":2,"last_error":"boom"}),
            ],
            now,
        );
        assert_eq!(payload["companyReady"], json!(true));
        assert_eq!(payload["notice"], json!(RUNTIME_HEALTH_NOTICE));
        assert_eq!(payload["tasks"][0]["stale"], json!(false));
        assert_eq!(payload["tasks"][1]["stale"], json!(true));
        assert_eq!(payload["tasks"][1]["failure_count"], json!(2));
        assert_eq!(payload["tasks"][1]["last_error"], json!("boom"));
        assert_eq!(payload["tasks"][0].as_object().unwrap().len(), 6);
    }
}
