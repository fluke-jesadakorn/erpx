//! Native-owned statement heads for the Customer Authority read tail.
//!
//! Six owner-local TypeScript read-tail builders opened the same universal
//! projection head. Its exact template now lives in this owner's JSON
//! contract, bound into Rust with `include_str!` and read by the TypeScript
//! renderers through the same contract file. Callers keep their own
//! projection/FROM/WHERE tails, binds, locks and transactions; no statement
//! token remains in the TypeScript read tail and no caller supplies SQL.

/// Native-owned SQL contract for the universal read-tail projection head.
pub const CA_READ_HEAD_SOURCES_JSON: &str = include_str!("read-head-sources.json");

#[derive(serde::Deserialize)]
struct ReadHeadSources {
    #[serde(rename = "selectHead")]
    select_head: String,
}

static SOURCES: std::sync::OnceLock<ReadHeadSources> = std::sync::OnceLock::new();

fn sources() -> &'static ReadHeadSources {
    SOURCES.get_or_init(|| {
        serde_json::from_str(CA_READ_HEAD_SOURCES_JSON)
            .expect("customer authority read-head SQL contract must be valid JSON")
    })
}

/// Frozen `SELECT <projection><tail>` statement head.
pub fn select_head() -> &'static str {
    &sources().select_head
}

/// Render the retired universal head from the owner contract.
pub fn render_select(projection: &str, tail: &str) -> String {
    select_head()
        .replace("{projection}", projection)
        .replace("{tail}", tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_is_byte_exact_to_the_retired_typescript_head() {
        assert_eq!(select_head(), "SELECT {projection}{tail}");
        assert_eq!(select_head().len(), 25);
        assert_eq!(select_head().matches("SELECT").count(), 1);
        for banned in [
            "INSERT",
            "DELETE",
            "UPDATE ",
            "FOR UPDATE",
            "LOCK ",
            "pg_advisory",
        ] {
            assert!(!select_head().contains(banned), "contains {banned}");
        }
        assert_eq!(CA_READ_HEAD_SOURCES_JSON.matches("SELECT").count(), 1);
    }

    #[test]
    fn renderers_reproduce_every_retired_builder_head() {
        assert_eq!(render_select("id", ""), "SELECT id");
        assert_eq!(
            render_select("1 ", "FROM bindings b WHERE b.id=?"),
            "SELECT 1 FROM bindings b WHERE b.id=?"
        );
        assert_eq!(
            render_select(
                "'binding-event',event.id,to_jsonb(event),false",
                " FROM customer_access_events event JOIN bindings binding ON binding.id=event.binding_id",
            ),
            "SELECT 'binding-event',event.id,to_jsonb(event),false FROM customer_access_events event JOIN bindings binding ON binding.id=event.binding_id"
        );
        assert_eq!(
            render_select(
                "b.*,o.number,o.state order_state,o.branch_id,o.department_id",
                " FROM customer_access_bindings b JOIN (commerce_orders) o ON o.id=b.order_id AND o.company_id=b.company_id WHERE b.id=? AND o.company_id=?",
            ),
            "SELECT b.*,o.number,o.state order_state,o.branch_id,o.department_id FROM customer_access_bindings b JOIN (commerce_orders) o ON o.id=b.order_id AND o.company_id=b.company_id WHERE b.id=? AND o.company_id=?"
        );
        assert_eq!(
            render_select(
                "c.*,p.name customer_name,CASE WHEN mgr THEN 1 ELSE 0 END actor_eligible",
                " FROM customer_identity_changes c JOIN (parties) p ON p.id=c.customer_id WHERE c.company_id=? ORDER BY c.updated_at DESC,c.id",
            ),
            "SELECT c.*,p.name customer_name,CASE WHEN mgr THEN 1 ELSE 0 END actor_eligible FROM customer_identity_changes c JOIN (parties) p ON p.id=c.customer_id WHERE c.company_id=? ORDER BY c.updated_at DESC,c.id"
        );
        let aggregate = format!(
            "({}",
            render_select("jsonb_agg(to_jsonb(b) ORDER BY b.id)", "")
        );
        assert_eq!(aggregate, "(SELECT jsonb_agg(to_jsonb(b) ORDER BY b.id)");
    }

    #[test]
    fn typescript_read_tail_heads_carry_no_statement_token() {
        for (name, source) in [
            (
                "customer-authority-read-sql.ts",
                include_str!("customer-authority-read-sql.ts"),
            ),
            (
                "customer-authority-read-tail-r24-sources.ts",
                include_str!("customer-authority-read-tail-r24-sources.ts"),
            ),
            (
                "customer-authority-read-tail-r26-sources.ts",
                include_str!("customer-authority-read-tail-r26-sources.ts"),
            ),
            (
                "customer-authority-read-tail-r29-sources.ts",
                include_str!("customer-authority-read-tail-r29-sources.ts"),
            ),
            (
                "customer-authority-read-tail-r40-sources.ts",
                include_str!("customer-authority-read-tail-r40-sources.ts"),
            ),
            (
                "customer-authority-read-tail-r45-sources.ts",
                include_str!("customer-authority-read-tail-r45-sources.ts"),
            ),
        ] {
            for token in ["SELECT", "INSERT", "DELETE", "UPDATE "] {
                assert!(!source.contains(token), "{name} contains {token}");
            }
        }
        assert!(include_str!("customer-authority-read-tail-r40-sources.ts")
            .contains("read-head-sources"));
        assert!(include_str!("customer-authority-read-tail-r24-sources.ts")
            .contains("selectProjection("));
        assert!(include_str!("customer-authority-read-tail-r26-sources.ts")
            .contains("selectProjection("));
        assert!(include_str!("customer-authority-read-tail-r29-sources.ts")
            .contains("selectProjection("));
        assert!(include_str!("customer-authority-read-tail-r45-sources.ts")
            .contains("selectProjection("));
        assert!(include_str!("customer-authority-read-sql.ts").contains("selectProjection("));
    }

    #[test]
    fn public_facade_exposes_the_native_head_contract() {
        let port = include_str!("../public/owner_read.rs");
        for symbol in ["CA_READ_HEAD_SOURCES_JSON", "select_head", "render_select"] {
            assert!(port.contains(symbol), "{symbol}");
        }
    }
}
