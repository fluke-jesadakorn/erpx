//! Native-owned lock-plan registry for Procurement caller-unit leases.
//!
//! The exact `LOCK TABLE`, `FOR SHARE` and `FOR UPDATE` statements formerly
//! embedded in TypeScript adapters live in this owner's JSON contract. Rust
//! binds the contract with `include_str!`; the TypeScript bridges select the
//! same contract entry and execute it on the caller's already-open unit, so the
//! lock still covers the caller's transaction and lock order. Unknown kinds
//! fail closed; no caller-supplied SQL is accepted.
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Native-owned lock-plan SQL contract.
pub const PROCUREMENT_LOCK_PLAN_SOURCES_JSON: &str = include_str!("lock-plan-sources.json");

/// Procurement and Commerce source lease used by attachment purchase reads.
pub const LOCK_ATTACHMENT_SOURCE_READ: &str = "procurement_lock_attachment_source_read";
/// Supplier-bill and Purchase source lease for bill matching commands.
pub const LOCK_SUPPLIER_BILL_SOURCE_READ: &str = "procurement_lock_supplier_bill_source_read";
/// Closed Procurement plus Commerce source lease shared with Commerce units.
pub const LOCK_COMMERCE_SOURCE_READ: &str = "procurement_lock_commerce_source_read";
/// Supply package settlement obligation source lease.
pub const LOCK_PACKAGE_OBLIGATION_SOURCES: &str = "procurement_lock_package_obligation_sources";
/// RFQ attachment target row share lock.
pub const LOCK_ATTACHMENT_RFQ_ROW: &str = "procurement_lock_attachment_rfq_row";
/// Supplier-bill attachment target row share lock.
pub const LOCK_ATTACHMENT_BILL_ROW: &str = "procurement_lock_attachment_bill_row";
/// Assignment owner row share lock.
pub const LOCK_ASSIGNMENT_ROW: &str = "procurement_lock_assignment_row";
/// Purchase receipt row share lock for bill capture.
pub const LOCK_PURCHASE_RECEIPT_ROW: &str = "procurement_lock_purchase_receipt_row";
/// Locked RFQ source image for the purchasing command boundary.
pub const LOCK_SOURCE_RFQ: &str = "procurement_lock_source_rfq";
/// Locked Purchase order source image for the purchasing command boundary.
pub const LOCK_SOURCE_PURCHASE: &str = "procurement_lock_source_purchase";

static LOCKS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

fn locks() -> &'static BTreeMap<String, String> {
    LOCKS.get_or_init(|| {
        serde_json::from_str(PROCUREMENT_LOCK_PLAN_SOURCES_JSON)
            .expect("procurement lock-plan SQL contract must be valid JSON")
    })
}

/// Resolve one allow-listed lock kind to its exact owner statement.
pub fn lock_plan_sql(kind: &str) -> Option<&'static str> {
    locks().get(kind).map(String::as_str)
}

/// Positional bind count for one allow-listed lock kind.
pub fn lock_plan_bind_count(kind: &str) -> Option<usize> {
    lock_plan_sql(kind).map(|sql| sql.matches('?').count())
}

/// Every registry kind in contract order.
pub fn lock_plan_kinds() -> impl Iterator<Item = &'static str> {
    locks().keys().map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binds(sql: &str) -> usize {
        sql.matches('?').count()
    }

    #[test]
    fn every_kind_resolves_to_its_exact_lock_statement() {
        for (kind, sql) in [
            (
                LOCK_ATTACHMENT_SOURCE_READ,
                "LOCK TABLE procurement_rfqs,commerce_orders,commerce_fulfillments,procurement_bill_matches,procurement_bill_match_receipts IN SHARE MODE",
            ),
            (
                LOCK_SUPPLIER_BILL_SOURCE_READ,
                "LOCK TABLE commerce_orders,commerce_fulfillments,procurement_bill_matches,procurement_bill_match_receipts IN SHARE MODE",
            ),
            (
                LOCK_COMMERCE_SOURCE_READ,
                "LOCK TABLE procurement_rfqs,procurement_rfq_lines,procurement_rfq_offers,procurement_rfq_offer_lines,procurement_rfq_events,\n procurement_request_orders,procurement_request_item_commitments,procurement_delivery_promises,procurement_delivery_promise_lines,\n procurement_bill_matches,procurement_bill_match_lines,procurement_bill_match_events,procurement_bill_match_receipts IN SHARE ROW EXCLUSIVE MODE",
            ),
            (
                LOCK_PACKAGE_OBLIGATION_SOURCES,
                "LOCK TABLE procurement_rfqs,procurement_rfq_lines,procurement_rfq_offers,procurement_rfq_offer_lines,procurement_rfq_events,\n procurement_request_orders,procurement_request_item_commitments,procurement_delivery_promises,procurement_delivery_promise_lines,\n procurement_bill_matches,procurement_bill_match_lines,procurement_bill_match_events,procurement_bill_match_receipts,\n procurement_invoice_policies,procurement_invoice_policy_events,command_receipts IN SHARE MODE",
            ),
            (
                LOCK_ATTACHMENT_RFQ_ROW,
                "SELECT id FROM procurement_rfqs WHERE id=? AND company_id=? FOR SHARE",
            ),
            (
                LOCK_ATTACHMENT_BILL_ROW,
                "SELECT id FROM procurement_bill_matches WHERE id=? AND company_id=? FOR SHARE",
            ),
            (
                LOCK_ASSIGNMENT_ROW,
                "SELECT id FROM assignments WHERE id=? AND company_id=? FOR SHARE",
            ),
            (
                LOCK_PURCHASE_RECEIPT_ROW,
                "SELECT o.id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE f.id=? AND o.kind='purchase' AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) FOR SHARE OF f,o",
            ),
            (
                LOCK_SOURCE_RFQ,
                "SELECT r.id,r.company_id,r.branch_id,r.department_id,(jsonb_build_object('record',to_jsonb(r),\n 'lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_lines line WHERE line.rfq_id=r.id),\n 'offers',(SELECT jsonb_agg(to_jsonb(offer) ORDER BY offer.id) FROM procurement_rfq_offers offer WHERE offer.rfq_id=r.id),\n 'offerLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_offer_lines line JOIN procurement_rfq_offers offer ON offer.id=line.offer_id WHERE offer.rfq_id=r.id),\n 'events',(SELECT jsonb_agg(to_jsonb(event) ORDER BY event.id) FROM procurement_rfq_events event WHERE event.rfq_id=r.id),\n 'handoffs',(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.request_id,binding.order_id) FROM procurement_request_orders binding WHERE binding.rfq_id=r.id)))::text image FROM procurement_rfqs r WHERE r.id=? FOR UPDATE",
            ),
            (
                LOCK_SOURCE_PURCHASE,
                "SELECT r.id,r.company_id,r.branch_id,r.department_id,(jsonb_build_object('record',to_jsonb(r),\n 'lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM (SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind='purchase') line WHERE line.order_id=r.id),\n 'receipts',(SELECT jsonb_agg(to_jsonb(receipt) ORDER BY receipt.id) FROM (SELECT receipt.* FROM commerce_fulfillments receipt JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase') receipt WHERE receipt.order_id=r.id),\n 'promises',(SELECT jsonb_agg(to_jsonb(promise) ORDER BY promise.id) FROM procurement_delivery_promises promise WHERE promise.order_id=r.id),\n 'promiseLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_delivery_promise_lines line JOIN procurement_delivery_promises promise ON promise.id=line.promise_id WHERE promise.order_id=r.id),\n 'handoffs',(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.request_id,binding.order_id) FROM procurement_request_orders binding WHERE binding.order_id=r.id)))::text image FROM commerce_orders r WHERE r.id=? AND r.kind='purchase' FOR UPDATE",
            ),
        ] {
            assert_eq!(lock_plan_sql(kind), Some(sql), "{kind}");
            assert_eq!(lock_plan_bind_count(kind), Some(binds(sql)), "{kind}");
            assert!(sql.starts_with("LOCK TABLE ")
                || sql.contains(" FOR SHARE")
                || sql.ends_with(" FOR UPDATE"));
            assert!(!sql.contains("INSERT INTO"));
            assert!(!sql.contains("DELETE FROM"));
            assert!(!sql.contains("UPDATE "));
        }
        assert_eq!(lock_plan_sql("procurement_lock_unknown"), None);
        assert_eq!(lock_plan_kinds().count(), 10);
    }

    #[test]
    fn contract_contains_only_lock_statements() {
        for sql in locks().values() {
            assert!(
                sql.starts_with("LOCK TABLE ")
                    || sql.contains(" FOR SHARE")
                    || sql.ends_with(" FOR UPDATE"),
                "{sql}"
            );
        }
    }

    #[test]
    fn every_statement_keeps_its_parentheses_balanced() {
        // The rfq and purchase source images were flattened with one stray
        // close after the handoff aggregate; both now match the pre-migration
        // rendering, where the caller supplied the frame close itself.
        for (kind, sql) in locks() {
            let mut depth = 0isize;
            let mut index = 0;
            let bytes = sql.as_bytes();
            while index < bytes.len() {
                match bytes[index] {
                    b'\'' => {
                        index += 1;
                        let mut closed = false;
                        while index < bytes.len() {
                            if bytes[index] != b'\'' {
                                index += 1;
                                continue;
                            }
                            if bytes.get(index + 1) == Some(&b'\'') {
                                index += 2;
                                continue;
                            }
                            index += 1;
                            closed = true;
                            break;
                        }
                        assert!(closed, "{kind}: unterminated string literal");
                    }
                    b'(' => {
                        depth += 1;
                        index += 1;
                    }
                    b')' => {
                        depth -= 1;
                        assert!(depth >= 0, "{kind}: close before open");
                        index += 1;
                    }
                    _ => index += 1,
                }
            }
            assert_eq!(depth, 0, "{kind}");
        }
    }
}
