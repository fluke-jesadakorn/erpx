//! Allow-listed caller-unit read plans for Records.
//!
//! The mounted `records/command-plan` route resolves a typed kind here and
//! returns the exact owner statement for the caller to prepare on its own open
//! unit. No SQL is accepted from the wire and no TypeScript SQL remains for
//! these kinds. Reads carry no receipt, audit or outbox ledger.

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
const SQL_LEGAL_REQUEST_SOURCE_IMAGE: &str = r#"SELECT jsonb_build_object('request',to_jsonb(r),'events',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.created_at,e.id) FROM employee_request_events e WHERE e.request_id=r.id AND e.company_id=r.company_id),'children',(SELECT jsonb_agg(to_jsonb(child) ORDER BY child.id) FROM employee_requests child WHERE child.parent_request_id=r.id AND child.company_id=r.company_id),'approvals',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(i),'steps',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM approval_steps s WHERE s.instance_id=i.id),'decisions',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM approval_decisions d WHERE d.instance_id=i.id)) ORDER BY i.id) FROM approval_instances i WHERE i.record_id=r.id AND i.company_id=r.company_id))::text image FROM employee_requests r WHERE r.id=? AND r.company_id=?"#;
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
        assert!(read.sql.contains("jsonb_build_object('request',to_jsonb(r)"));
        assert!(read.sql.contains("ORDER BY e.created_at,e.id"));
        assert!(read.sql.contains("child.parent_request_id=r.id"));
        assert!(read.sql.contains("FROM approval_instances i WHERE i.record_id=r.id"));
        assert!(read.sql.contains("ORDER BY s.id"));
        assert!(read.sql.contains("ORDER BY d.id"));
        assert!(read.sql.contains("WHERE r.id=? AND r.company_id=?"));
    }
}
