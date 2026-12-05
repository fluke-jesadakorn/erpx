//! Native Customer 360 read and lock plan registry.
//!
//! Closed kinds copied byte-for-byte from the TypeScript statements they
//! replace. A caller asks the mounted owner route for a plan and executes the
//! returned statement on its own already-open unit; no TypeScript SQL mirror
//! remains. Read kinds cover the persisted portal action lookups, the whole
//! portal package-obligation fact UNION, the portal release scope and the order
//! timeline branch; the lock kind covers the portal action source lease.
//! Cross-owner projections and the native timeline/directory/activity ports are
//! unchanged.
use erpx_platform_shared_server::public::BusinessError;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Allow-listed native Customer 360 read kind: persisted portal action by request key.
pub const RD_PORTAL_ACTION_BY_KEY: &str = "c360_rd_portal_action_by_key";
/// Allow-listed native Customer 360 read kind: persisted portal action by binding and action.
pub const RD_PORTAL_ACTION_BY_BINDING: &str = "c360_rd_portal_action_by_binding";
/// Allow-listed native Customer 360 read kind: the whole portal package-obligation fact UNION.
pub const RD_PORTAL_PACKAGE_OBLIGATIONS: &str = "c360_rd_portal_package_obligations";
/// Allow-listed native Customer 360 read kind: one-value Company scope source aliased for the portal release probe.
pub const RD_COMPANY_SCOPE_PORTAL_RELEASE: &str = "c360_rd_company_scope_portal_release";
/// Allow-listed native Customer 360 read kind: order branch of the federated timeline events UNION.
pub const RD_TIMELINE_ORDER_EVENT: &str = "c360_rd_timeline_order_event";
/// Allow-listed native Customer 360 lock kind: the portal action source lease.
pub const LK_PORTAL_ACTIONS_SOURCE: &str = "c360_lk_portal_actions_source";

/// Exact zero-bind order event branch retired from `timeline.ts`.
const SQL_TIMELINE_ORDER_EVENT: &str = "SELECT 'order:'||o.id id,o.id source_id,'order' source_type,o.kind||' · '||o.number title,o.state status,o.version,o.updated_at at,'/commerce/orders/'||o.id href,o.party_id customer_id,p.name customer_name FROM scoped_orders o JOIN customers p ON p.id=o.party_id";

/// Exact zero-bind aliased Company scope source retired from `customer-read-sources.ts`.
const SQL_COMPANY_SCOPE_PORTAL_RELEASE: &str = "(SELECT ?::text company_id) portal_release";

/// Exact one-bind portal package-obligation fact UNION retired from
/// `package-obligations.ts`. The former TypeScript template composed native
/// heads with the Customer Authority support-conclusion projection; the retired
/// render is owner-inlined verbatim so the caller supplies only its Company.
const SQL_PORTAL_PACKAGE_OBLIGATIONS: &str = r#"WITH scope AS(SELECT ?::text company_id)
 SELECT 'action' kind,request.id,to_jsonb(request) fact,NOT COALESCE(request.company_id=binding.company_id AND request.order_id=binding.order_id AND request.customer_id=binding.customer_id AND original.company_id=request.company_id AND original.party_id=request.customer_id AND original.kind IN ('quote','sales') AND request.source_version<=original.version AND identity.user_id=request.user_id AND identity.email=binding.email AND EXISTS(SELECT 1 FROM audit_events audit JOIN outbox_events event ON event.command_id=audit.command_id AND event.event_type=audit.action AND event.aggregate_id=request.order_id AND event.aggregate_version=request.source_version WHERE audit.command_id=request.request_key AND audit.actor_id=request.user_id AND audit.assignment_id='external-customer' AND audit.action='customer.portal.'||request.action AND audit.record_id=request.order_id AND audit.record_version=request.source_version AND audit.authority_json::jsonb->>'bindingId'=request.binding_id AND event.payload_json::jsonb->>'bindingId'=request.binding_id AND event.payload_json::jsonb->>'customerId'=request.customer_id AND event.payload_json::jsonb->>'userId'=request.user_id AND event.payload_json::jsonb->>'note'=request.note) AND(request.action='acknowledge_delivery' OR request.action='request_support' AND EXISTS(SELECT 1 FROM (
 SELECT ack.request_id,ack.company_id,ack.id,'acknowledged' outcome FROM customer_portal_support_acknowledgements ack JOIN customer_portal_support_responses response ON response.id=ack.response_id AND response.request_id=ack.request_id AND response.response_version=ack.response_version AND response.company_id=ack.company_id AND response.binding_id=ack.binding_id AND response.order_id=ack.order_id AND response.customer_id=ack.customer_id AND response.customer_user_id=ack.user_id JOIN customer_portal_actions request ON request.id=ack.request_id AND request.company_id=ack.company_id AND request.binding_id=ack.binding_id AND request.order_id=ack.order_id AND request.customer_id=ack.customer_id AND request.user_id=ack.user_id AND request.action='request_support'
 WHERE response.response_version=(SELECT max(latest.response_version) FROM customer_portal_support_responses latest WHERE latest.request_id=ack.request_id) AND NOT EXISTS(SELECT 1 FROM customer_portal_support_closures closure WHERE closure.request_id=ack.request_id) AND EXISTS(SELECT 1 FROM audit_events audit JOIN outbox_events event ON event.command_id=audit.command_id AND event.event_type=audit.action AND event.aggregate_id=audit.record_id AND event.aggregate_version=audit.record_version WHERE audit.command_id=ack.request_key AND audit.actor_id=ack.user_id AND audit.assignment_id='external-customer' AND audit.action='customer.portal.support.acknowledge' AND audit.record_id=ack.request_id AND audit.record_version=ack.response_version AND audit.authority_json::jsonb->>'bindingId'=ack.binding_id AND event.payload_json::jsonb->>'responseId'=ack.response_id AND event.payload_json::jsonb->>'bindingId'=ack.binding_id AND event.payload_json::jsonb->>'userId'=ack.user_id)
 UNION ALL SELECT closure.request_id,closure.company_id,closure.id,closure.outcome FROM customer_portal_support_closures closure JOIN customer_portal_actions request ON request.id=closure.request_id AND request.company_id=closure.company_id AND request.binding_id=closure.binding_id AND request.action='request_support' JOIN customer_access_bindings binding ON binding.id=closure.binding_id AND binding.company_id=closure.company_id AND binding.version=closure.binding_version JOIN command_receipts receipt ON receipt.command_id=closure.command_id AND receipt.record_id=closure.request_id AND receipt.operation='customer.portal.support.close' AND receipt.actor_id=closure.actor_id AND receipt.authority_json::jsonb->>'companyId'=closure.company_id JOIN audit_events audit ON audit.command_id=receipt.command_id AND audit.record_id=closure.request_id AND audit.record_version=closure.response_version+1 AND audit.action=receipt.operation AND audit.actor_id=closure.actor_id
 WHERE closure.outcome='closed_without_customer_acknowledgement' AND closure.actor_id<>binding.created_by AND (binding.status IN ('revoked','rejected') OR binding.expires_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND closure.response_version=COALESCE((SELECT max(response.response_version) FROM customer_portal_support_responses response WHERE response.request_id=closure.request_id),0) AND NOT EXISTS(SELECT 1 FROM customer_portal_support_responses response WHERE response.request_id=closure.request_id AND response.response_version=closure.response_version AND response.actor_id=closure.actor_id) AND NOT EXISTS(SELECT 1 FROM customer_portal_support_acknowledgements ack WHERE ack.request_id=closure.request_id) AND receipt.result_json::jsonb->>'id'=closure.id AND receipt.result_json::jsonb->>'status'=closure.outcome AND receipt.result_json::jsonb->>'requestId'=closure.request_id AND receipt.result_json::jsonb->>'bindingId'=closure.binding_id AND receipt.result_json::jsonb->>'version'=(closure.response_version+1)::text) conclusion WHERE conclusion.request_id=request.id AND conclusion.company_id=request.company_id)),false) pending FROM customer_portal_actions request LEFT JOIN customer_access_bindings binding ON binding.id=request.binding_id LEFT JOIN commerce_orders original ON original.id=request.order_id LEFT JOIN customer_access_identities identity ON identity.binding_id=request.binding_id CROSS JOIN scope WHERE request.company_id=scope.company_id OR binding.company_id=scope.company_id
 UNION ALL SELECT 'acknowledgement',ack.id,to_jsonb(ack),NOT EXISTS(SELECT 1 FROM (
 SELECT ack.request_id,ack.company_id,ack.id,'acknowledged' outcome FROM customer_portal_support_acknowledgements ack JOIN customer_portal_support_responses response ON response.id=ack.response_id AND response.request_id=ack.request_id AND response.response_version=ack.response_version AND response.company_id=ack.company_id AND response.binding_id=ack.binding_id AND response.order_id=ack.order_id AND response.customer_id=ack.customer_id AND response.customer_user_id=ack.user_id JOIN customer_portal_actions request ON request.id=ack.request_id AND request.company_id=ack.company_id AND request.binding_id=ack.binding_id AND request.order_id=ack.order_id AND request.customer_id=ack.customer_id AND request.user_id=ack.user_id AND request.action='request_support'
 WHERE response.response_version=(SELECT max(latest.response_version) FROM customer_portal_support_responses latest WHERE latest.request_id=ack.request_id) AND NOT EXISTS(SELECT 1 FROM customer_portal_support_closures closure WHERE closure.request_id=ack.request_id) AND EXISTS(SELECT 1 FROM audit_events audit JOIN outbox_events event ON event.command_id=audit.command_id AND event.event_type=audit.action AND event.aggregate_id=audit.record_id AND event.aggregate_version=audit.record_version WHERE audit.command_id=ack.request_key AND audit.actor_id=ack.user_id AND audit.assignment_id='external-customer' AND audit.action='customer.portal.support.acknowledge' AND audit.record_id=ack.request_id AND audit.record_version=ack.response_version AND audit.authority_json::jsonb->>'bindingId'=ack.binding_id AND event.payload_json::jsonb->>'responseId'=ack.response_id AND event.payload_json::jsonb->>'bindingId'=ack.binding_id AND event.payload_json::jsonb->>'userId'=ack.user_id)
 UNION ALL SELECT closure.request_id,closure.company_id,closure.id,closure.outcome FROM customer_portal_support_closures closure JOIN customer_portal_actions request ON request.id=closure.request_id AND request.company_id=closure.company_id AND request.binding_id=closure.binding_id AND request.action='request_support' JOIN customer_access_bindings binding ON binding.id=closure.binding_id AND binding.company_id=closure.company_id AND binding.version=closure.binding_version JOIN command_receipts receipt ON receipt.command_id=closure.command_id AND receipt.record_id=closure.request_id AND receipt.operation='customer.portal.support.close' AND receipt.actor_id=closure.actor_id AND receipt.authority_json::jsonb->>'companyId'=closure.company_id JOIN audit_events audit ON audit.command_id=receipt.command_id AND audit.record_id=closure.request_id AND audit.record_version=closure.response_version+1 AND audit.action=receipt.operation AND audit.actor_id=closure.actor_id
 WHERE closure.outcome='closed_without_customer_acknowledgement' AND closure.actor_id<>binding.created_by AND (binding.status IN ('revoked','rejected') OR binding.expires_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND closure.response_version=COALESCE((SELECT max(response.response_version) FROM customer_portal_support_responses response WHERE response.request_id=closure.request_id),0) AND NOT EXISTS(SELECT 1 FROM customer_portal_support_responses response WHERE response.request_id=closure.request_id AND response.response_version=closure.response_version AND response.actor_id=closure.actor_id) AND NOT EXISTS(SELECT 1 FROM customer_portal_support_acknowledgements ack WHERE ack.request_id=closure.request_id) AND receipt.result_json::jsonb->>'id'=closure.id AND receipt.result_json::jsonb->>'status'=closure.outcome AND receipt.result_json::jsonb->>'requestId'=closure.request_id AND receipt.result_json::jsonb->>'bindingId'=closure.binding_id AND receipt.result_json::jsonb->>'version'=(closure.response_version+1)::text) conclusion WHERE conclusion.id=ack.id AND conclusion.company_id=scope.company_id) FROM customer_portal_support_acknowledgements ack CROSS JOIN scope LEFT JOIN customer_access_bindings binding ON binding.id=ack.binding_id WHERE ack.company_id=scope.company_id OR binding.company_id=scope.company_id ORDER BY kind,id"#;

/// Native-owned synchronous lock-plan SQL contract shared with the TypeScript
/// caller-unit bridge. The exact `LOCK TABLE` text is never mirrored in owner
/// TypeScript; Rust parses this same file for the async plan route.
pub const C360_LOCK_PLAN_SOURCES_JSON: &str = include_str!("customer-360-lock-plan-sources.json");

static LOCKS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

fn locks() -> &'static BTreeMap<String, String> {
    LOCKS.get_or_init(|| {
        serde_json::from_str(C360_LOCK_PLAN_SOURCES_JSON)
            .expect("customer 360 lock-plan SQL contract must be valid JSON")
    })
}

fn lock_sql(kind: &str) -> Option<&'static str> {
    locks().get(kind).map(String::as_str)
}

/// Exact one-bind statement retired from `portalRepository.replay`.
const SQL_PORTAL_ACTION_BY_KEY: &str = "SELECT id,binding_id,order_id,action,status,created_at,request_hash,user_id FROM customer_portal_actions WHERE request_key=?";
/// Exact two-bind statement retired from `portalRepository.existing`.
const SQL_PORTAL_ACTION_BY_BINDING: &str = "SELECT id,binding_id,order_id,action,status,created_at,request_hash,user_id FROM customer_portal_actions WHERE binding_id=? AND action=?";

/// One planned read: the exact retired statement and its positional bind count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

/// One planned caller-unit lock: a fixed statement and its positional bind count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeLockStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

fn invalid() -> BusinessError {
    BusinessError::invalid(
        "CUSTOMER_360_NATIVE_READ_INVALID",
        "Use one registered Customer 360 native plan.",
    )
}

/// Resolve a registered read kind. Unknown kinds and lock kinds fail closed;
/// no caller can supply SQL.
pub fn plan_for(kind: &str, binds: usize) -> Result<NativeReadStatement, BusinessError> {
    let planned = match kind {
        RD_PORTAL_ACTION_BY_KEY => NativeReadStatement {
            kind: RD_PORTAL_ACTION_BY_KEY,
            sql: SQL_PORTAL_ACTION_BY_KEY,
            bind_count: 1,
        },
        RD_PORTAL_ACTION_BY_BINDING => NativeReadStatement {
            kind: RD_PORTAL_ACTION_BY_BINDING,
            sql: SQL_PORTAL_ACTION_BY_BINDING,
            bind_count: 2,
        },
        RD_PORTAL_PACKAGE_OBLIGATIONS => NativeReadStatement {
            kind: RD_PORTAL_PACKAGE_OBLIGATIONS,
            sql: SQL_PORTAL_PACKAGE_OBLIGATIONS,
            bind_count: 1,
        },
        RD_COMPANY_SCOPE_PORTAL_RELEASE => NativeReadStatement {
            kind: RD_COMPANY_SCOPE_PORTAL_RELEASE,
            sql: SQL_COMPANY_SCOPE_PORTAL_RELEASE,
            bind_count: 0,
        },
        RD_TIMELINE_ORDER_EVENT => NativeReadStatement {
            kind: RD_TIMELINE_ORDER_EVENT,
            sql: SQL_TIMELINE_ORDER_EVENT,
            bind_count: 0,
        },
        _ => return Err(invalid()),
    };
    if binds != planned.bind_count {
        return Err(invalid());
    }
    Ok(planned)
}

/// Resolve a registered caller-unit lock kind. Read kinds fail closed so a
/// caller cannot run arbitrary registered reads as locks.
pub fn lock_for(kind: &str, binds: usize) -> Result<NativeLockStatement, BusinessError> {
    if kind != LK_PORTAL_ACTIONS_SOURCE {
        return Err(invalid());
    }
    let sql = lock_sql(kind).ok_or_else(invalid)?;
    let bind_count = sql.matches('?').count();
    if binds != bind_count {
        return Err(invalid());
    }
    Ok(NativeLockStatement {
        kind: LK_PORTAL_ACTIONS_SOURCE,
        sql,
        bind_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Byte-oracles copied verbatim from the retired portal.ts action helper.
    const TS_ACTION_SELECT: &str = "SELECT id,binding_id,order_id,action,status,created_at,request_hash,user_id FROM customer_portal_actions WHERE ";
    const TS_REPLAY_PREDICATE: &str = "request_key=?";
    const TS_EXISTING_PREDICATE: &str = "binding_id=? AND action=?";

    #[test]
    fn plans_are_byte_identical_to_the_retired_typescript_fragments() {
        let key = plan_for(RD_PORTAL_ACTION_BY_KEY, 1).expect("registered kind");
        assert_eq!(
            key.sql,
            format!("{TS_ACTION_SELECT}{TS_REPLAY_PREDICATE}")
        );
        assert_eq!(key.bind_count, 1);

        let existing = plan_for(RD_PORTAL_ACTION_BY_BINDING, 2).expect("registered kind");
        assert_eq!(
            existing.sql,
            format!("{TS_ACTION_SELECT}{TS_EXISTING_PREDICATE}")
        );
        assert_eq!(existing.bind_count, 2);
    }

    /// FNV-1a over the retired TypeScript render so one changed byte fails.
    fn fnv1a(value: &str) -> u64 {
        value.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    #[test]
    fn portal_package_obligations_is_byte_identical_to_the_retired_typescript_render() {
        // Retired render: SHA-256 815cc026b794298425fd2e4ef6b96f91647e6399fbe484b10223308c710ec5e5.
        let planned = plan_for(RD_PORTAL_PACKAGE_OBLIGATIONS, 1).expect("registered kind");
        assert_eq!(planned.sql.len(), 9783);
        assert_eq!(fnv1a(planned.sql), 0xad8869199a92384d);
        assert_eq!(planned.sql.matches('?').count(), 1);
        assert!(planned.sql.starts_with("WITH scope AS(SELECT ?::text company_id)\n SELECT 'action' kind,"));
        assert!(planned.sql.ends_with("ORDER BY kind,id"));
        assert_eq!(planned.bind_count, 1);
        assert!(!planned.sql.contains(';'));
    }

    #[test]
    fn portal_action_source_lock_is_byte_identical_to_the_retired_typescript_literal() {
        // Verbatim pre-cut literal shared by package-obligations.ts and portal-source-locks.ts.
        const TS_LOCK: &str = "LOCK TABLE customer_portal_actions IN SHARE ROW EXCLUSIVE MODE";
        let planned = lock_for(LK_PORTAL_ACTIONS_SOURCE, 0).expect("registered lock");
        assert_eq!(planned.sql, TS_LOCK);
        assert_eq!(planned.bind_count, 0);
        assert!(!planned.sql.contains(';'));
    }

    #[test]
    fn lock_plan_contract_is_exact_bounded_and_lock_only() {
        let contract = locks();
        assert_eq!(contract.len(), 1);
        let sql = lock_sql(LK_PORTAL_ACTIONS_SOURCE).expect("registered lock");
        assert!(sql.starts_with("LOCK TABLE "));
        assert!(!sql.contains(';'));
        assert!(!sql.contains("INSERT INTO"));
        assert!(!sql.contains("DELETE FROM"));
        assert!(!sql.contains("UPDATE "));
        assert!(!sql.contains("FOR UPDATE"));
        assert!(!sql.contains("FOR SHARE"));
        assert_eq!(sql.matches('?').count(), 0);
        assert!(lock_sql("c360_lk_unknown").is_none());
    }

    #[test]
    fn company_scope_portal_release_is_byte_identical_to_the_deleted_helper() {
        // Verbatim pre-cut rendering from customer-read-sources.ts.
        const TS_RELEASE: &str = "(SELECT ?::text company_id) portal_release";
        let release = plan_for(RD_COMPANY_SCOPE_PORTAL_RELEASE, 0).expect("registered kind");
        assert_eq!(release.sql, TS_RELEASE);
        assert_eq!(release.bind_count, 0);
    }

    #[test]
    fn timeline_order_event_is_byte_identical_to_the_retired_typescript_branch() {
        // Verbatim pre-cut branch from timelineEvents().
        const TS_ORDER: &str = "SELECT 'order:'||o.id id,o.id source_id,'order' source_type,o.kind||' · '||o.number title,o.state status,o.version,o.updated_at at,'/commerce/orders/'||o.id href,o.party_id customer_id,p.name customer_name FROM scoped_orders o JOIN customers p ON p.id=o.party_id";
        let planned = plan_for(RD_TIMELINE_ORDER_EVENT, 0).expect("registered kind");
        assert_eq!(planned.sql, TS_ORDER);
        assert_eq!(planned.bind_count, 0);
    }

    #[test]
    fn unknown_kind_or_wrong_bind_count_fails_closed() {
        assert!(plan_for("c360_rd_unknown", 1).is_err());
        assert!(plan_for(RD_PORTAL_ACTION_BY_KEY, 0).is_err());
        assert!(plan_for(RD_PORTAL_ACTION_BY_KEY, 2).is_err());
        assert!(plan_for(RD_PORTAL_ACTION_BY_BINDING, 1).is_err());
        assert!(plan_for(RD_PORTAL_PACKAGE_OBLIGATIONS, 0).is_err());
        assert!(plan_for(RD_PORTAL_PACKAGE_OBLIGATIONS, 2).is_err());
        assert!(plan_for(RD_COMPANY_SCOPE_PORTAL_RELEASE, 1).is_err());
        assert!(plan_for(RD_TIMELINE_ORDER_EVENT, 1).is_err());
        assert!(plan_for(LK_PORTAL_ACTIONS_SOURCE, 0).is_err());
        assert!(lock_for("c360_lk_unknown", 0).is_err());
        assert!(lock_for(LK_PORTAL_ACTIONS_SOURCE, 1).is_err());
        assert!(lock_for(RD_PORTAL_ACTION_BY_KEY, 1).is_err());
        assert!(!SQL_PORTAL_ACTION_BY_KEY.contains(";"));
        assert!(!SQL_PORTAL_ACTION_BY_BINDING.contains(";"));
        assert!(!SQL_PORTAL_PACKAGE_OBLIGATIONS.contains(";"));
    }
}
