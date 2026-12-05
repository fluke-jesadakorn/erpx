//! Native-owned Ecommerce read-tail r3 statement contract.
//!
//! The fixed cart/checkout reads and caller-unit source locks that remained in
//! TypeScript now live in this owner JSON contract, bound into Rust with
//! `include_str!` and imported by the TypeScript plan adapter. A kind is a
//! closed owner discriminator; no caller-supplied SQL or relation name is
//! accepted. The platform helpers execute the planned statement on the caller's
//! open unit so binds, lock order and transaction scope stay unchanged.
use serde::Deserialize;
use std::sync::OnceLock;

/// Native-owned r3 statement contract.
pub const ECOMMERCE_READ_TAIL_R3_SOURCES_JSON: &str =
    include_str!("ecommerce-read-tail-r3-sources.json");

#[derive(Clone, Debug, Deserialize)]
pub struct EcommerceReadTailR3Sources {
    #[serde(rename = "ecommerceCartRead")]
    pub ecommerce_cart_read: String,
    #[serde(rename = "ecommerceCartLock")]
    pub ecommerce_cart_lock: String,
    #[serde(rename = "ecommerceCheckoutLock")]
    pub ecommerce_checkout_lock: String,
    #[serde(rename = "ecommerceCommerceProductsLock")]
    pub ecommerce_commerce_products_lock: String,
    #[serde(rename = "ecommerceEcommerceSourcesLock")]
    pub ecommerce_ecommerce_sources_lock: String,
    #[serde(rename = "ecommercePackageSourcesLock")]
    pub ecommerce_package_sources_lock: String,
}

static SOURCES: OnceLock<EcommerceReadTailR3Sources> = OnceLock::new();

pub fn ecommerce_read_tail_r3_sources() -> &'static EcommerceReadTailR3Sources {
    SOURCES.get_or_init(|| {
        serde_json::from_str(ECOMMERCE_READ_TAIL_R3_SOURCES_JSON)
            .expect("ecommerce read-tail r3 SQL contract must be valid JSON")
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlanCategory {
    Read,
    Lock,
}

/// A planned owner statement. `sql` is the exact statement the retired owner
/// literal prepared; `bind_count` is the positional argument count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativePlanStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
    pub category: PlanCategory,
}

pub const RD_CART: &str = "ecommerce_rd_cart";
pub const LOCK_CART: &str = "ecommerce_lock_cart";
pub const LOCK_CHECKOUT: &str = "ecommerce_lock_checkout";
pub const LOCK_COMMERCE_PRODUCTS: &str = "ecommerce_lock_commerce_products";
pub const LOCK_ECOMMERCE_SOURCES: &str = "ecommerce_lock_ecommerce_sources";
pub const LOCK_PACKAGE_SOURCES: &str = "ecommerce_lock_package_sources";

/// Resolve one allow-listed plan. Unknown or caller-shaped kinds stay
/// unsupported; the contract carries no dynamic SQL.
pub fn plan(kind: &str) -> Option<NativePlanStatement> {
    let sources = ecommerce_read_tail_r3_sources();
    Some(match kind {
        RD_CART => NativePlanStatement {
            kind: RD_CART,
            sql: &sources.ecommerce_cart_read,
            bind_count: 6,
            category: PlanCategory::Read,
        },
        LOCK_CART => NativePlanStatement {
            kind: LOCK_CART,
            sql: &sources.ecommerce_cart_lock,
            bind_count: 6,
            category: PlanCategory::Lock,
        },
        LOCK_CHECKOUT => NativePlanStatement {
            kind: LOCK_CHECKOUT,
            sql: &sources.ecommerce_checkout_lock,
            bind_count: 6,
            category: PlanCategory::Lock,
        },
        LOCK_COMMERCE_PRODUCTS => NativePlanStatement {
            kind: LOCK_COMMERCE_PRODUCTS,
            sql: &sources.ecommerce_commerce_products_lock,
            bind_count: 0,
            category: PlanCategory::Lock,
        },
        LOCK_ECOMMERCE_SOURCES => NativePlanStatement {
            kind: LOCK_ECOMMERCE_SOURCES,
            sql: &sources.ecommerce_ecommerce_sources_lock,
            bind_count: 0,
            category: PlanCategory::Lock,
        },
        LOCK_PACKAGE_SOURCES => NativePlanStatement {
            kind: LOCK_PACKAGE_SOURCES,
            sql: &sources.ecommerce_package_sources_lock,
            bind_count: 0,
            category: PlanCategory::Lock,
        },
        _ => return None,
    })
}

pub fn is_lock(kind: &str) -> bool {
    matches!(
        kind,
        LOCK_CART | LOCK_CHECKOUT | LOCK_COMMERCE_PRODUCTS | LOCK_ECOMMERCE_SOURCES | LOCK_PACKAGE_SOURCES
    )
}

pub fn is_read(kind: &str) -> bool {
    matches!(kind, RD_CART)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CART_SCOPE: &str =
        "c.company_id=? AND (?::text IS NULL OR c.branch_id=?) AND (?::text IS NULL OR c.department_id=?)";
    const CART_READ: &str =
        "SELECT c.* FROM ecommerce_carts c WHERE c.id=? AND c.company_id=? AND (?::text IS NULL OR c.branch_id=?) AND (?::text IS NULL OR c.department_id=?)";

    fn fixed(kind: &str) -> &'static str {
        plan(kind).expect("closed r3 plan").sql
    }

    #[test]
    fn retired_statements_are_byte_identical_and_bound_once() {
        assert_eq!(
            fixed(RD_CART),
            CART_READ
        );
        assert_eq!(fixed(LOCK_CART), format!("{CART_READ} FOR UPDATE"));
        assert_eq!(
            fixed(LOCK_COMMERCE_PRODUCTS),
            "LOCK TABLE commerce_products IN SHARE MODE"
        );
        assert_eq!(
            fixed(LOCK_ECOMMERCE_SOURCES),
            "LOCK TABLE ecommerce_channels,ecommerce_listings,ecommerce_carts,ecommerce_cart_lines,ecommerce_checkouts,ecommerce_fulfillment_links,ecommerce_return_links IN SHARE ROW EXCLUSIVE MODE"
        );
        assert_eq!(
            fixed(LOCK_PACKAGE_SOURCES),
            "LOCK TABLE command_receipts,audit_events,money_transaction_snapshots IN SHARE MODE"
        );
        let checkout = fixed(LOCK_CHECKOUT);
        assert!(checkout.starts_with(
            "SELECT x.*,c.branch_id,c.department_id,o.version current_order_version,o.state order_state FROM ecommerce_checkouts x JOIN ecommerce_carts c ON c.id=x.cart_id JOIN ("
        ));
        assert!(checkout.contains(" FROM commerce_orders) o ON o.id=x.sales_order_id"));
        assert!(checkout.ends_with(&format!("x.id=? AND {CART_SCOPE} FOR UPDATE OF x,c,o")));
    }

    #[test]
    fn bind_counts_match_the_positional_placeholders() {
        for kind in [
            RD_CART,
            LOCK_CART,
            LOCK_CHECKOUT,
            LOCK_COMMERCE_PRODUCTS,
            LOCK_ECOMMERCE_SOURCES,
            LOCK_PACKAGE_SOURCES,
        ] {
            let statement = plan(kind).expect("closed kind");
            assert_eq!(statement.sql.matches('?').count(), statement.bind_count, "{kind}");
            assert!(!statement.sql.contains(';'), "{kind}");
            assert!(!statement.sql.trim().is_empty(), "{kind}");
        }
    }

    #[test]
    fn lock_kinds_are_caller_unit_locks_and_reads_stay_lock_free() {
        for kind in [
            LOCK_CART,
            LOCK_CHECKOUT,
            LOCK_COMMERCE_PRODUCTS,
            LOCK_ECOMMERCE_SOURCES,
            LOCK_PACKAGE_SOURCES,
        ] {
            let statement = plan(kind).expect("closed lock");
            assert_eq!(statement.category, PlanCategory::Lock);
            assert!(is_lock(kind));
            let upper = statement.sql.to_ascii_uppercase();
            assert!(
                upper.contains("FOR UPDATE") || upper.contains("LOCK TABLE"),
                "{kind}"
            );
        }
        let read = plan(RD_CART).expect("closed read");
        assert_eq!(read.category, PlanCategory::Read);
        assert!(is_read(RD_CART));
        assert!(!is_lock(RD_CART));
        assert!(!read.sql.to_ascii_uppercase().contains("FOR UPDATE"));
    }

    #[test]
    fn kind_discriminator_is_closed_and_never_accepts_caller_sql() {
        for bad in [
            "",
            "ecommerce_rd_carts",
            "ecommerce_lock_ecommerce_sources IN SHARE MODE",
            "ecommerce_lock_checkout FOR UPDATE",
            "SELECT * FROM ecommerce_carts",
            "commerce_rd_settings_by_company",
        ] {
            assert!(plan(bad).is_none(), "{bad}");
            assert!(!is_lock(bad));
            assert!(!is_read(bad));
        }
        for kind in [RD_CART, LOCK_CART, LOCK_CHECKOUT, LOCK_COMMERCE_PRODUCTS, LOCK_ECOMMERCE_SOURCES, LOCK_PACKAGE_SOURCES] {
            assert!(plan(kind).is_some(), "{kind}");
        }
        assert_eq!(
            ECOMMERCE_READ_TAIL_R3_SOURCES_JSON
                .matches("\"ecommerceCartRead\"")
                .count(),
            1
        );
    }
}
