//! PMS owns the union and full source/property snapshots; IAM and active
//! Organization branch proofs are retained by the outer selected transaction.
use erpx_platform_runtime_server::public::postgres::{PersistenceError, PgTransactionError};
use erpx_platform_shared_server::public::record_source_contract::SourceRecord;
use erpx_platform_shared_server::public::{
    AssignmentId, BusinessError, CompanyId, FailureKind, RecordId, UserId,
};
use sqlx::{Connection, PgConnection, Row};
type Error = PgTransactionError<BusinessError>;
type Unit = (String, i32, String, String);
fn missing() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "PMS_SOURCE_NOT_FOUND",
        "This hotel work is unavailable.",
    )
}
fn changed() -> Error {
    BusinessError::new(
        FailureKind::Conflict,
        "SOURCE_RECORD_CHANGED",
        "The PMS source changed.",
    )
    .into()
}
async fn unit(c: &mut PgConnection) -> Result<Unit, Error> {
    if !c.is_in_transaction()
        || sqlx::query_scalar::<_, String>("SHOW transaction_isolation")
            .fetch_one(&mut *c)
            .await?
            != "serializable"
    {
        return Err(PersistenceError::new("PMS_SOURCE_SERIALIZABLE_REQUIRED").into());
    }
    Ok(sqlx::query_as("SELECT current_database(),pg_backend_pid(),pg_current_xact_id()::text,pg_postmaster_start_time()::text").fetch_one(c).await?)
}
#[derive(Clone, PartialEq, Eq, serde::Deserialize)]
struct Facts {
    kind: String,
    property_name: String,
    number: Option<String>,
    requested_by: Option<String>,
    recorded_by: Option<String>,
    user_id: Option<String>,
}
async fn capture(
    c: &mut PgConnection,
    company: &CompanyId,
    id: &str,
) -> Result<Option<(SourceRecord, String, Facts)>, Error> {
    let rows = sqlx::query(SQL)
        .bind(id)
        .bind(company.as_str())
        .fetch_all(c)
        .await?;
    if rows.len() > 1 {
        return Err(BusinessError::new(
            FailureKind::Unavailable,
            "PMS_SOURCE_AMBIGUOUS",
            "The PMS source identity is ambiguous.",
        )
        .into());
    }
    let Some(row) = rows.first() else {
        return Ok(None);
    };
    let raw: Option<String> = row.try_get("payload")?;
    let mut source: SourceRecord = serde_json::from_str(&raw.ok_or_else(|| {
        BusinessError::new(
            FailureKind::Unavailable,
            "PMS_SOURCE_LIMIT",
            "The PMS source exceeds its bounded read.",
        )
    })?)
    .map_err(|_| changed())?;
    let facts: Facts =
        serde_json::from_str(&row.try_get::<String, _>("facts")?).map_err(|_| changed())?;
    source.title = crate::domain::record_source::source_title(
        &facts.property_name,
        &facts.kind,
        facts.number.as_deref(),
    )
    .ok_or_else(missing)?;
    Ok(Some((source, row.try_get("digest")?, facts)))
}
pub struct CurrentRecordSource {
    company: CompanyId,
    id: String,
    unit: Unit,
    image: (SourceRecord, String, Facts),
}
impl CurrentRecordSource {
    pub fn data(&self) -> &SourceRecord {
        &self.image.0
    }
    pub fn require_reader(
        &self,
        user: &str,
        can: impl Fn(&str) -> bool,
    ) -> Result<(), BusinessError> {
        let f = &self.image.2;
        if !crate::domain::record_source::source_allowed(
            &f.kind,
            user,
            f.requested_by.as_deref(),
            f.recorded_by.as_deref(),
            f.user_id.as_deref(),
            can,
        ) {
            return Err(missing());
        }
        Ok(())
    }
    pub async fn require_current(&self, c: &mut PgConnection) -> Result<(), Error> {
        if unit(c).await? != self.unit
            || capture(c, &self.company, &self.id).await?.as_ref() != Some(&self.image)
        {
            return Err(changed());
        }
        Ok(())
    }
}
pub async fn read_record_source(
    c: &mut PgConnection,
    company: &CompanyId,
    id: &str,
) -> Result<Option<CurrentRecordSource>, Error> {
    let unit = unit(c).await?;
    Ok(capture(c, company, id)
        .await?
        .map(|image| CurrentRecordSource {
            company: company.clone(),
            id: id.into(),
            unit,
            image,
        }))
}

/// Checks the selected work scope for a typed PMS origin without loading a display record.
/// The caller applies the PMS purchase history and supplies selected context permissions.
pub async fn pms_record_source_visible(
    c: &mut PgConnection,
    company: &CompanyId,
    id: &RecordId,
    branch: Option<&str>,
    department: Option<&str>,
    user: &UserId,
    assignment: Option<&AssignmentId>,
    can: impl Fn(&str) -> bool,
) -> Result<bool, Error> {
    if !c.is_in_transaction() {
        return Err(PersistenceError::new("PMS_SOURCE_TRANSACTION_REQUIRED").into());
    }
    let row: Option<(String, Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as(PMS_SOURCE_VISIBLE_SQL)
            .bind(id.as_str())
            .bind(company.as_str())
            .bind(branch)
            .bind(department)
            .bind(user.as_str())
            .bind(assignment.map(AssignmentId::as_str))
            .fetch_optional(c)
            .await?;
    Ok(
        row.is_some_and(|(kind, requested_by, recorded_by, user_id)| {
            can("pms.read")
                && crate::domain::record_source::source_allowed(
                    &kind,
                    user.as_str(),
                    requested_by.as_deref(),
                    recorded_by.as_deref(),
                    user_id.as_deref(),
                    can,
                )
        }),
    )
}

macro_rules! pms_point_sources {
    () => {
        r#"
        SELECT p.company_id, p.branch_id, r.kind, r.data_json::jsonb AS data, 1 AS precedence
        FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
        WHERE r.id=$1 AND p.company_id=$2
        UNION ALL
        SELECT p.company_id, p.branch_id, 'transfer',
            jsonb_build_object('recordedBy',t.recorded_by), 2
        FROM pms_transfer_requests t
        JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
        WHERE t.id=$1 AND p.company_id=$2
        UNION ALL
        SELECT p.company_id, p.branch_id, 'correction',
            jsonb_build_object('requestedBy',c.requested_by), 3
        FROM pms_charge_corrections c
        JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id
        WHERE c.id=$1 AND p.company_id=$2
"#
    };
}

macro_rules! pms_point_source_readable {
    ($user:literal, $assignment:literal) => {
        concat!(r#"
      EXISTS (
        SELECT 1
        FROM assignments pa
        WHERE pa.user_id="#, $user, r#" AND pa.company_id=source.company_id
          "#, $assignment, r#"
          AND pa.revoked_at IS NULL
          AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
          AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
          AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
          AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
          AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=source.branch_id))
          AND EXISTS (
            SELECT 1 FROM organization_nodes node
            WHERE node.id=source.branch_id AND node.company_id=source.company_id AND node.status='active'
          )
          AND (
            iam_role_allows(pa.role,pa.company_id,'pms.read')
            OR (source.kind IN ('guest_account','transfer') AND iam_role_allows(pa.role,pa.company_id,'finance.read'))
          )
          AND CASE
            WHEN source.kind IN ('room','task','block') THEN
              iam_role_allows(pa.role,pa.company_id,'pms.housekeeping')
              OR iam_role_allows(pa.role,pa.company_id,'pms.inspect')
              OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')
            WHEN source.kind IN ('stay','reservation') THEN
              iam_role_allows(pa.role,pa.company_id,'pms.frontdesk')
              OR iam_role_allows(pa.role,pa.company_id,'pms.reservations')
              OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')
            WHEN source.kind='guest_account' THEN
              iam_role_allows(pa.role,pa.company_id,'pms.cashier')
              OR iam_role_allows(pa.role,pa.company_id,'pms.reports')
            WHEN source.kind IN ('refund','correction') THEN
              iam_role_allows(pa.role,pa.company_id,'pms.approve')
              OR (source.data->>'requestedBy'=pa.user_id AND iam_role_allows(pa.role,pa.company_id,'pms.cashier'))
            WHEN source.kind='transfer' THEN
              iam_role_allows(pa.role,pa.company_id,'finance.approve')
              OR (source.data->>'recordedBy'=pa.user_id AND iam_role_allows(pa.role,pa.company_id,'pms.cashier'))
            WHEN source.kind='shift' THEN
              iam_role_allows(pa.role,pa.company_id,'pms.approve')
              OR iam_role_allows(pa.role,pa.company_id,'pms.audit')
              OR (source.data->>'userId'=pa.user_id AND iam_role_allows(pa.role,pa.company_id,'pms.cashier'))
            WHEN source.kind='night' THEN
              iam_role_allows(pa.role,pa.company_id,'pms.audit')
              OR iam_role_allows(pa.role,pa.company_id,'pms.reports')
            ELSE FALSE
          END
      )
"#)
    };
}

const PMS_SOURCE_VISIBLE_SQL: &str = concat!(
    r#"
    SELECT source.kind,
        CASE WHEN jsonb_typeof(source.data->'requestedBy')='string' THEN source.data->>'requestedBy' END,
        CASE WHEN jsonb_typeof(source.data->'recordedBy')='string' THEN source.data->>'recordedBy' END,
        CASE WHEN jsonb_typeof(source.data->'userId')='string' THEN source.data->>'userId' END
    FROM ("#,
    pms_point_sources!(),
    r#") source
    WHERE ($3::text IS NULL OR source.branch_id=$3) AND $4::text IS NULL
      AND "#,
    pms_point_source_readable!("$5", "AND ($6::text IS NULL OR pa.id=$6)"),
    r#"
    ORDER BY source.precedence
    LIMIT 1
"#
);

/// One actual same-Company PMS-link candidate. Link audience checks use
/// `readable`, while package checks use `kind` independently.
#[derive(Debug, Eq, PartialEq)]
pub struct PmsSocialLinkedSource {
    pub kind: String,
    pub readable: bool,
}

/// Read all candidates for one PMS link using exactly the supplied audience
/// assignment. The Social policy owns post audience and purchased history.
pub async fn read_pms_social_linked_sources(
    connection: &mut PgConnection,
    company: &CompanyId,
    id: &RecordId,
    user: &UserId,
    assignment: &AssignmentId,
) -> Result<Vec<PmsSocialLinkedSource>, Error> {
    if !connection.is_in_transaction() {
        return Err(PersistenceError::new("PMS_SOURCE_TRANSACTION_REQUIRED").into());
    }
    let rows: Vec<(String, bool)> = sqlx::query_as(PMS_SOCIAL_LINKED_SOURCES_SQL)
        .bind(id.as_str())
        .bind(company.as_str())
        .bind(user.as_str())
        .bind(assignment.as_str())
        .fetch_all(connection)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(kind, readable)| PmsSocialLinkedSource { kind, readable })
        .collect())
}

const PMS_SOCIAL_LINKED_SOURCES_SQL: &str = concat!(
    "SELECT source.kind, ",
    pms_point_source_readable!("$3", "AND pa.id=$4"),
    " AS readable FROM (",
    pms_point_sources!(),
    ") source ORDER BY source.precedence",
);

pub async fn lock_record_sources(c: &mut PgConnection) -> Result<(), Error> {
    if !c.is_in_transaction() {
        return Err(PersistenceError::new("PMS_SOURCE_TRANSACTION_REQUIRED").into());
    }
    sqlx::query("LOCK TABLE pms_records,pms_properties,pms_transfer_requests,pms_charge_corrections IN SHARE MODE").execute(c).await?;
    Ok(())
}
const SQL: &str = "WITH source AS MATERIALIZED(SELECT r.id,r.version,p.company_id,p.branch_id,p.name property_name,r.kind,r.data_json::jsonb data,jsonb_build_object('record',to_jsonb(r),'property',to_jsonb(p)) image FROM pms_records r JOIN pms_properties p ON p.id=r.property_id WHERE r.id=$1 AND p.company_id=$2\nUNION ALL SELECT t.id,t.version,p.company_id,p.branch_id,p.name,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,'guestAccountId',t.guest_account_id),jsonb_build_object('record',to_jsonb(t),'property',to_jsonb(p)) FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id WHERE t.id=$1 AND p.company_id=$2\nUNION ALL SELECT r.id,r.version,p.company_id,p.branch_id,p.name,'correction',jsonb_build_object('state',r.status,'requestedBy',r.requested_by,'guestAccountId',r.guest_account_id),jsonb_build_object('record',to_jsonb(r),'property',to_jsonb(p)) FROM pms_charge_corrections r JOIN pms_properties p ON p.id=r.property_id AND p.company_id=r.company_id WHERE r.id=$1 AND p.company_id=$2), payload AS(SELECT jsonb_build_object('kind','pms_record','id',id,'company_id',company_id,'branch_id',branch_id,'department_id',NULL,'version',version,'title',property_name,'status',coalesce(nullif(data->'state','null'::jsonb),'\"open\"'::jsonb))::text value,jsonb_build_object('kind',kind,'property_name',property_name,'number',data->'number','requested_by',data->'requestedBy','recorded_by',data->'recordedBy','user_id',data->'userId')::text facts,image::text image FROM source) SELECT CASE WHEN octet_length(value)+octet_length(facts)<=2097152 AND octet_length(image)<=2097152 THEN value END payload,facts,encode(sha256(convert_to(image,'UTF8')),'hex') digest FROM payload";
