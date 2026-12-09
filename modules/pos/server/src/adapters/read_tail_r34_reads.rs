//! Native POS read-tail round 34 owner statements.
//!
//! Closed, fixed statements retired from the POS TypeScript read tail:
//! the attachment owner version guard/read/step family, the POS package
//! obligation source lease, the product-image source read and lease, the
//! startup source-state image and the POS record-source row lease. The bridge
//! sends a typed kind and positional values; this module selects the SQL. No
//! TypeScript SQL, mirror or fallback remains for this family. Genuine
//! cross-owner projection builders stay in their POS adapters.

pub const ATTACH_OWNER_SALE: &str = "pos_attachment_owner_sale";
pub const ATTACH_OWNER_REFUND: &str = "pos_attachment_owner_refund";
pub const ATTACH_OWNER_SHIFT: &str = "pos_attachment_owner_shift";
pub const ATTACH_GUARD_SALE: &str = "pos_attachment_guard_sale";
pub const ATTACH_GUARD_REFUND: &str = "pos_attachment_guard_refund";
pub const ATTACH_GUARD_SHIFT: &str = "pos_attachment_guard_shift";
pub const ATTACH_STEP_SALE: &str = "pos_attachment_version_step_sale";
pub const ATTACH_STEP_REFUND: &str = "pos_attachment_version_step_refund";
pub const ATTACH_STEP_SHIFT: &str = "pos_attachment_version_step_shift";
pub const PACKAGE_OBLIGATION_LOCK: &str = "pos_lock_package_obligation_sources";
pub const PRODUCT_IMAGE_READ: &str = "pos_read_product_image";
pub const PRODUCT_IMAGE_LOCK: &str = "pos_lock_product_image_read";
pub const STARTUP_SOURCE_STATE: &str = "pos_read_startup_source_state";
pub const RECORD_SOURCE_SALE_LOCK: &str = "pos_lock_record_source_sale";
pub const RECORD_SOURCE_SALE_READ: &str = "pos_read_record_source_sale";
pub const RECORD_SOURCE_SALE_GUARD: &str = "pos_record_source_sale_guard";
/// Metric-history assignment scope probe retired from `metric-purchases.ts`:
/// the fixed `assignmentReadSql("metric_scope", "pos.reports")` EXISTS probe
/// over the closed three-column scope head. Binds stay in the retired order.
pub const METRIC_HISTORY_SCOPE: &str = "pos_read_metric_history_scope";

pub const KINDS: &[&str] = &[
    ATTACH_OWNER_SALE,
    ATTACH_OWNER_REFUND,
    ATTACH_OWNER_SHIFT,
    ATTACH_GUARD_SALE,
    ATTACH_GUARD_REFUND,
    ATTACH_GUARD_SHIFT,
    ATTACH_STEP_SALE,
    ATTACH_STEP_REFUND,
    ATTACH_STEP_SHIFT,
    PACKAGE_OBLIGATION_LOCK,
    PRODUCT_IMAGE_READ,
    PRODUCT_IMAGE_LOCK,
    STARTUP_SOURCE_STATE,
    RECORD_SOURCE_SALE_LOCK,
    RECORD_SOURCE_SALE_READ,
    RECORD_SOURCE_SALE_GUARD,
    METRIC_HISTORY_SCOPE,
];

pub fn supported(kind: &str) -> bool {
    KINDS.contains(&kind)
}

/// Authoritative SQL for the round-34 POS read-tail kinds, byte-identical to
/// the retired TypeScript literals. Lock kinds carry the original transaction
/// lease; guard/step kinds keep their original condition and bind order.
pub fn sql(kind: &str) -> Option<&'static str> {
    Some(match kind {
        ATTACH_OWNER_SALE => {
            "SELECT company_id,branch_id,NULL::text department_id,version FROM pos_sales WHERE id=? AND company_id=?"
        }
        ATTACH_OWNER_REFUND => {
            "SELECT company_id,branch_id,NULL::text department_id,version FROM pos_refunds WHERE id=? AND company_id=?"
        }
        ATTACH_OWNER_SHIFT => {
            "SELECT company_id,branch_id,NULL::text department_id,version FROM pos_shifts WHERE id=? AND company_id=?"
        }
        ATTACH_GUARD_SALE => {
            "EXISTS(SELECT 1 FROM pos_sales WHERE id=? AND company_id=? AND version=?)"
        }
        ATTACH_GUARD_REFUND => {
            "EXISTS(SELECT 1 FROM pos_refunds WHERE id=? AND company_id=? AND version=?)"
        }
        ATTACH_GUARD_SHIFT => {
            "EXISTS(SELECT 1 FROM pos_shifts WHERE id=? AND company_id=? AND version=?)"
        }
        ATTACH_STEP_SALE => {
            "UPDATE pos_sales SET version=version+1,updated_at=? WHERE id=? AND version=?"
        }
        ATTACH_STEP_REFUND => {
            "UPDATE pos_refunds SET version=version+1,updated_at=? WHERE id=? AND version=?"
        }
        ATTACH_STEP_SHIFT => {
            "UPDATE pos_shifts SET version=version+1,updated_at=? WHERE id=? AND version=?"
        }
        PACKAGE_OBLIGATION_LOCK => {
            "LOCK TABLE pos_sales,pos_registers,pos_settings,pos_shifts,pos_cash_movements,pos_lines,pos_fulfillments,pos_reservations,pos_stock_moves,pos_payments,pos_refunds,pos_refund_payments,pos_jobs,pos_stripe_events,pos_settlements,pos_connections,pos_day_closes,pos_room_charge_reversals,pos_room_charge_reversal_requests,pos_postings IN SHARE MODE"
        }
        PRODUCT_IMAGE_READ => {
            "SELECT jsonb_build_object('image',to_jsonb(image),'catalog',to_jsonb(catalog),\n 'registers',(SELECT jsonb_agg(jsonb_build_object('selection',to_jsonb(selection),'register',to_jsonb(register_row)) ORDER BY selection.register_id)\n FROM pos_register_catalog selection JOIN pos_registers register_row ON register_row.id=selection.register_id\n WHERE selection.product_id=image.product_id AND register_row.company_id=image.company_id))::text image\n FROM pos_product_images image LEFT JOIN pos_catalog catalog ON catalog.product_id=image.product_id AND catalog.company_id=image.company_id\n WHERE image.id=? AND image.company_id=?"
        }
        PRODUCT_IMAGE_LOCK => {
            "LOCK TABLE pos_product_images,pos_catalog,pos_register_catalog,pos_registers IN SHARE ROW EXCLUSIVE MODE"
        }
        STARTUP_SOURCE_STATE => {
            "SELECT\n EXISTS(SELECT 1 FROM pos_settings WHERE company_id=?) OR EXISTS(SELECT 1 FROM pos_sales WHERE company_id=?) OR EXISTS(SELECT 1 FROM pos_shifts WHERE company_id=?) OR EXISTS(SELECT 1 FROM pos_postings WHERE company_id=?) economics,\n jsonb_build_object('settings',(SELECT to_jsonb(s) FROM pos_settings s WHERE s.company_id=?),'registers',(SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id) FROM pos_registers r WHERE r.company_id=?),'catalog',(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.product_id) FROM pos_catalog c WHERE c.company_id=?),'registerCatalog',(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.register_id,c.product_id) FROM pos_register_catalog c JOIN pos_registers r ON r.id=c.register_id WHERE r.company_id=?),'sales',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM pos_sales s WHERE s.company_id=?),'shifts',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM pos_shifts s WHERE s.company_id=?),'payments',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.id) FROM pos_payments p WHERE p.company_id=?),'refunds',(SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id) FROM pos_refunds r WHERE r.company_id=?),'postings',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.source_key) FROM pos_postings p WHERE p.company_id=?))::text image"
        }
        RECORD_SOURCE_SALE_LOCK => {
            "SELECT id FROM pos_sales WHERE id=? AND company_id=? FOR SHARE"
        }
        RECORD_SOURCE_SALE_READ => {
            "SELECT s.id,s.company_id,s.branch_id,NULL::text department_id,s.version,s.number title,s.state status FROM pos_sales s WHERE s.id=? AND s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND (?::text IS NULL OR NULL::text=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=s.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'pos.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=s.branch_id OR g.scope_kind='department' AND g.scope_node_id=NULL::text))"
        }
        RECORD_SOURCE_SALE_GUARD => {
            "EXISTS(SELECT 1 FROM pos_sales s WHERE s.id=? AND s.company_id=? AND s.version=? AND (?::text IS NULL OR s.branch_id=?) AND (?::text IS NULL OR NULL::text=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=s.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'pos.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=s.branch_id OR g.scope_kind='department' AND g.scope_node_id=NULL::text)))"
        }
        METRIC_HISTORY_SCOPE => {
            "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=metric_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'pos.reports')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=metric_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=metric_scope.department_id)) allowed\n    FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) metric_scope"
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED: &[(&str, &str, usize)] = &[
        (ATTACH_OWNER_SALE, "SELECT company_id,branch_id,NULL::text department_id,version FROM pos_sales WHERE id=? AND company_id=?", 2),
        (ATTACH_OWNER_REFUND, "SELECT company_id,branch_id,NULL::text department_id,version FROM pos_refunds WHERE id=? AND company_id=?", 2),
        (ATTACH_OWNER_SHIFT, "SELECT company_id,branch_id,NULL::text department_id,version FROM pos_shifts WHERE id=? AND company_id=?", 2),
        (ATTACH_GUARD_SALE, "EXISTS(SELECT 1 FROM pos_sales WHERE id=? AND company_id=? AND version=?)", 3),
        (ATTACH_GUARD_REFUND, "EXISTS(SELECT 1 FROM pos_refunds WHERE id=? AND company_id=? AND version=?)", 3),
        (ATTACH_GUARD_SHIFT, "EXISTS(SELECT 1 FROM pos_shifts WHERE id=? AND company_id=? AND version=?)", 3),
        (ATTACH_STEP_SALE, "UPDATE pos_sales SET version=version+1,updated_at=? WHERE id=? AND version=?", 3),
        (ATTACH_STEP_REFUND, "UPDATE pos_refunds SET version=version+1,updated_at=? WHERE id=? AND version=?", 3),
        (ATTACH_STEP_SHIFT, "UPDATE pos_shifts SET version=version+1,updated_at=? WHERE id=? AND version=?", 3),
        (PACKAGE_OBLIGATION_LOCK, "LOCK TABLE pos_sales,pos_registers,pos_settings,pos_shifts,pos_cash_movements,pos_lines,pos_fulfillments,pos_reservations,pos_stock_moves,pos_payments,pos_refunds,pos_refund_payments,pos_jobs,pos_stripe_events,pos_settlements,pos_connections,pos_day_closes,pos_room_charge_reversals,pos_room_charge_reversal_requests,pos_postings IN SHARE MODE", 0),
        (PRODUCT_IMAGE_READ, "SELECT jsonb_build_object('image',to_jsonb(image),'catalog',to_jsonb(catalog),\n 'registers',(SELECT jsonb_agg(jsonb_build_object('selection',to_jsonb(selection),'register',to_jsonb(register_row)) ORDER BY selection.register_id)\n FROM pos_register_catalog selection JOIN pos_registers register_row ON register_row.id=selection.register_id\n WHERE selection.product_id=image.product_id AND register_row.company_id=image.company_id))::text image\n FROM pos_product_images image LEFT JOIN pos_catalog catalog ON catalog.product_id=image.product_id AND catalog.company_id=image.company_id\n WHERE image.id=? AND image.company_id=?", 2),
        (PRODUCT_IMAGE_LOCK, "LOCK TABLE pos_product_images,pos_catalog,pos_register_catalog,pos_registers IN SHARE ROW EXCLUSIVE MODE", 0),
        (STARTUP_SOURCE_STATE, "SELECT\n EXISTS(SELECT 1 FROM pos_settings WHERE company_id=?) OR EXISTS(SELECT 1 FROM pos_sales WHERE company_id=?) OR EXISTS(SELECT 1 FROM pos_shifts WHERE company_id=?) OR EXISTS(SELECT 1 FROM pos_postings WHERE company_id=?) economics,\n jsonb_build_object('settings',(SELECT to_jsonb(s) FROM pos_settings s WHERE s.company_id=?),'registers',(SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id) FROM pos_registers r WHERE r.company_id=?),'catalog',(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.product_id) FROM pos_catalog c WHERE c.company_id=?),'registerCatalog',(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.register_id,c.product_id) FROM pos_register_catalog c JOIN pos_registers r ON r.id=c.register_id WHERE r.company_id=?),'sales',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM pos_sales s WHERE s.company_id=?),'shifts',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM pos_shifts s WHERE s.company_id=?),'payments',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.id) FROM pos_payments p WHERE p.company_id=?),'refunds',(SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id) FROM pos_refunds r WHERE r.company_id=?),'postings',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.source_key) FROM pos_postings p WHERE p.company_id=?))::text image", 13),
        (RECORD_SOURCE_SALE_LOCK, "SELECT id FROM pos_sales WHERE id=? AND company_id=? FOR SHARE", 2),
        (RECORD_SOURCE_SALE_READ, "SELECT s.id,s.company_id,s.branch_id,NULL::text department_id,s.version,s.number title,s.state status FROM pos_sales s WHERE s.id=? AND s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND (?::text IS NULL OR NULL::text=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=s.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'pos.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=s.branch_id OR g.scope_kind='department' AND g.scope_node_id=NULL::text))", 9),
        (RECORD_SOURCE_SALE_GUARD, "EXISTS(SELECT 1 FROM pos_sales s WHERE s.id=? AND s.company_id=? AND s.version=? AND (?::text IS NULL OR s.branch_id=?) AND (?::text IS NULL OR NULL::text=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=s.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'pos.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=s.branch_id OR g.scope_kind='department' AND g.scope_node_id=NULL::text)))", 10),
        (METRIC_HISTORY_SCOPE, "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=metric_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'pos.reports')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=metric_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=metric_scope.department_id)) allowed\n    FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) metric_scope", 6),
    ];

    #[test]
    fn r34_sql_is_byte_identical_with_expected_binds() {
        assert_eq!(KINDS.len(), 17);
        assert_eq!(EXPECTED.len(), 17);
        for (kind, expected, binds) in EXPECTED {
            assert!(supported(kind), "r34 kind must be allow listed: {kind}");
            let stmt = sql(kind).unwrap_or_else(|| panic!("missing SQL for {kind}"));
            assert_eq!(stmt, *expected, "r34 SQL drifted for {kind}");
            assert_eq!(
                stmt.matches('?').count(),
                *binds,
                "bind count drifted for {kind}"
            );
        }
    }

    #[test]
    fn r34_read_kinds_are_select_only_and_lock_free() {
        for kind in [
            ATTACH_OWNER_SALE,
            ATTACH_OWNER_REFUND,
            ATTACH_OWNER_SHIFT,
            PRODUCT_IMAGE_READ,
            STARTUP_SOURCE_STATE,
            RECORD_SOURCE_SALE_READ,
            METRIC_HISTORY_SCOPE,
        ] {
            let stmt = sql(kind).expect("read kind");
            assert!(
                stmt.starts_with("SELECT"),
                "read kind must be SELECT-only: {kind}"
            );
            for forbidden in [
                "INSERT",
                "UPDATE ",
                "DELETE",
                "RETURNING",
                "FOR UPDATE",
                "FOR SHARE",
                "LOCK TABLE",
                "pg_advisory",
            ] {
                assert!(
                    !stmt.contains(forbidden),
                    "read kind must be lock-free: {kind} contains {forbidden}"
                );
            }
        }
    }

    #[test]
    fn r34_lock_kinds_keep_the_original_transaction_lease() {
        assert!(sql(PACKAGE_OBLIGATION_LOCK)
            .unwrap()
            .starts_with("LOCK TABLE "));
        assert!(sql(PRODUCT_IMAGE_LOCK).unwrap().starts_with("LOCK TABLE "));
        assert!(sql(RECORD_SOURCE_SALE_LOCK)
            .unwrap()
            .ends_with(" FOR SHARE"));
        assert_eq!(
            sql(RECORD_SOURCE_SALE_LOCK)
                .unwrap()
                .matches(" FOR SHARE")
                .count(),
            1
        );
    }

    #[test]
    fn r34_guard_and_step_kinds_keep_their_original_shape() {
        for kind in [ATTACH_GUARD_SALE, ATTACH_GUARD_REFUND, ATTACH_GUARD_SHIFT, RECORD_SOURCE_SALE_GUARD] {
            assert!(
                sql(kind).unwrap().starts_with("EXISTS(SELECT 1 FROM "),
                "guard must stay an EXISTS: {kind}"
            );
        }
        for kind in [ATTACH_STEP_SALE, ATTACH_STEP_REFUND, ATTACH_STEP_SHIFT] {
            assert!(
                sql(kind).unwrap().starts_with("UPDATE "),
                "step must stay an UPDATE: {kind}"
            );
        }
    }

    #[test]
    fn unknown_r34_kind_fails_closed() {
        assert!(!supported("pos_r34_unlisted"));
        assert!(sql("pos_r34_unlisted").is_none());
    }
}
