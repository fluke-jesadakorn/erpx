//! Records-owned source image for a caller-owned PostgreSQL unit.
//!
//! The legacy `records/command-plan` route still returns this statement for
//! retained TypeScript callers. Native consumers call the connection-bound
//! port directly. Neither path owns the File or Legal read authorization.

use erpx_platform_runtime_server::public::postgres::{PersistenceError, PgTransactionError};
use erpx_platform_shared_server::public::{BusinessError, CompanyId, RecordId};
use sqlx::{Connection, PgConnection};

type Error = PgTransactionError<BusinessError>;

/// A planned owner read. `values` are the caller's exact positional payload;
/// `bind_count` is validated by the transport before the statement is returned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
    pub scope: &'static str,
}

/// Native successor of the TypeScript `legalRequestAttachmentSourceImage`
/// literal. Files and Legal execute this statement on their already-open unit
/// with the unchanged `[id, company_id]` bind, so the request, its children,
/// events, approvals, steps and decisions come from one snapshot.
pub const RD_LEGAL_REQUEST_SOURCE_IMAGE: &str = "records_rd_legal_request_source_image";
/// One statement in two bind dialects: the retained `records/command-plan`
/// route answers the `?` dialect for the remaining TypeScript callers, and
/// native consumers execute the `$` dialect on their own connection.
/// `both_bind_dialects_stay_one_statement` pins them together, and the
/// TypeScript SHA-256 oracle reads the `?` literal byte-for-byte.
const SQL_LEGAL_REQUEST_SOURCE_IMAGE: &str = r#"SELECT jsonb_build_object('request',to_jsonb(r),'events',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.created_at,e.id) FROM employee_request_events e WHERE e.request_id=r.id AND e.company_id=r.company_id),'children',(SELECT jsonb_agg(to_jsonb(child) ORDER BY child.id) FROM employee_requests child WHERE child.parent_request_id=r.id AND child.company_id=r.company_id),'approvals',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(i),'steps',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM approval_steps s WHERE s.instance_id=i.id),'decisions',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM approval_decisions d WHERE d.instance_id=i.id)) ORDER BY i.id) FROM approval_instances i WHERE i.record_id=r.id AND i.company_id=r.company_id))::text image FROM employee_requests r WHERE r.id=? AND r.company_id=?"#;
const PG_LEGAL_REQUEST_SOURCE_IMAGE: &str = r#"SELECT jsonb_build_object('request',to_jsonb(r),'events',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.created_at,e.id) FROM employee_request_events e WHERE e.request_id=r.id AND e.company_id=r.company_id),'children',(SELECT jsonb_agg(to_jsonb(child) ORDER BY child.id) FROM employee_requests child WHERE child.parent_request_id=r.id AND child.company_id=r.company_id),'approvals',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(i),'steps',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM approval_steps s WHERE s.instance_id=i.id),'decisions',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM approval_decisions d WHERE d.instance_id=i.id)) ORDER BY i.id) FROM approval_instances i WHERE i.record_id=r.id AND i.company_id=r.company_id))::text image FROM employee_requests r WHERE r.id=$1 AND r.company_id=$2"#;
const READ_LEGAL_REQUEST_SOURCE_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_LEGAL_REQUEST_SOURCE_IMAGE,
    sql: SQL_LEGAL_REQUEST_SOURCE_IMAGE,
    bind_count: 2,
    scope: "holding",
};

const READS: &[NativeReadStatement] = &[READ_LEGAL_REQUEST_SOURCE_IMAGE];

/// Resolve an allow-listed owner read kind to its planned statement.
pub fn read_statement(kind: &str) -> Option<&'static NativeReadStatement> {
    READS.iter().find(|statement| statement.kind == kind)
}

/// Take the source leases on the caller's connection, in the established order,
/// before it observes any protected source. Use the canonical Holding search
/// path and the enclosing owner's transaction and lock order.
pub async fn lock_legal_request_attachment_sources(
    connection: &mut PgConnection,
) -> Result<(), Error> {
    if !connection.is_in_transaction() {
        return Err(PersistenceError::new("RECORDS_LEGAL_REQUEST_TRANSACTION_REQUIRED").into());
    }
    sqlx::query("LOCK TABLE employee_requests,employee_request_events IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *connection)
        .await?;
    sqlx::query("LOCK TABLE approval_instances,approval_steps,approval_decisions IN SHARE ROW EXCLUSIVE MODE")
        .execute(connection)
        .await?;
    Ok(())
}

/// Observe the exact unredacted owner image on the consumer's already-open,
/// source-leased serializable transaction. The image is a change witness for
/// the authorized evidence read and must never be returned to an HTTP caller.
pub async fn legal_request_attachment_source_image(
    connection: &mut PgConnection,
    company: &CompanyId,
    request: &RecordId,
) -> Result<Option<String>, Error> {
    if !connection.is_in_transaction()
        || sqlx::query_scalar::<_, String>("SHOW transaction_isolation")
            .fetch_one(&mut *connection)
            .await?
            != "serializable"
    {
        return Err(PersistenceError::new("RECORDS_LEGAL_REQUEST_SERIALIZABLE_REQUIRED").into());
    }
    Ok(sqlx::query_scalar(PG_LEGAL_REQUEST_SOURCE_IMAGE)
        .bind(request.as_str())
        .bind(company.as_str())
        .fetch_optional(connection)
        .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legal_request_source_image_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_LEGAL_REQUEST_SOURCE_IMAGE).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert!(!upper.contains("LOCK TABLE"));
        assert!(!upper.contains(";"));
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(read_statement("records_rd_unknown").is_none());
    }

    #[test]
    fn legal_request_source_image_keeps_the_retired_projection_and_scope() {
        let read = read_statement(RD_LEGAL_REQUEST_SOURCE_IMAGE).expect("read kind");
        assert!(
            read.sql
                .contains("jsonb_build_object('request',to_jsonb(r)")
        );
        assert!(read.sql.contains("ORDER BY e.created_at,e.id"));
        assert!(read.sql.contains("child.parent_request_id=r.id"));
        assert!(
            read.sql
                .contains("FROM approval_instances i WHERE i.record_id=r.id")
        );
        assert!(read.sql.contains("ORDER BY s.id"));
        assert!(read.sql.contains("ORDER BY d.id"));
        assert!(read.sql.contains("WHERE r.id=? AND r.company_id=?"));
    }

    #[test]
    fn both_bind_dialects_stay_one_statement() {
        let legacy = read_statement(RD_LEGAL_REQUEST_SOURCE_IMAGE).expect("read kind");
        let mut positional = String::with_capacity(legacy.sql.len());
        let mut binds = 0usize;
        for segment in legacy.sql.split('?') {
            if binds > 0 {
                positional.push('$');
                positional.push_str(&binds.to_string());
            }
            binds += 1;
            positional.push_str(segment);
        }
        assert_eq!(binds - 1, legacy.bind_count);
        assert_eq!(positional, PG_LEGAL_REQUEST_SOURCE_IMAGE);
        assert_eq!(legacy.sql, SQL_LEGAL_REQUEST_SOURCE_IMAGE);
        assert!(!legacy.sql.contains('$'), "the planned dialect keeps `?`");
        assert!(
            !PG_LEGAL_REQUEST_SOURCE_IMAGE.contains('?'),
            "the executed dialect keeps `$`"
        );
    }
}
