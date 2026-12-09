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
/// POS startup-entry scope probe retired from `startup-entry.ts`: the fixed
/// non-production (`TRUE AND TRUE AND TRUE` scheduled segment) renderings of
/// the branch (`FALSE` finance) and non-branch (finance permission) shapes.
/// The production scheduled segment embeds deployment attestation literals,
/// so that shape keeps its retained TypeScript builder. Binds stay retired.
pub const STARTUP_ENTRY_BRANCH: &str = "pos_read_startup_entry_branch";
pub const STARTUP_ENTRY_NONBRANCH: &str = "pos_read_startup_entry_nonbranch";
/// POS startup-entry scope probe, production unbuilt-artifact shape retired
/// from `startup-entry.ts`: the fixed scheduled segment (release modules
/// pos/inventory/finance, engineering FALSE, unbuilt artifact) renderings of
/// the branch (`FALSE` finance) and non-branch (finance permission) shapes.
/// The built-artifact and engineering-attestation shapes keep their retained
/// TypeScript builder. Binds stay retired.
pub const STARTUP_ENTRY_PROD_UNBUILT_BRANCH: &str = "pos_read_startup_entry_prod_unbuilt_branch";
pub const STARTUP_ENTRY_PROD_UNBUILT_NONBRANCH: &str = "pos_read_startup_entry_prod_unbuilt_nonbranch";
/// POS product-image source lock retired from `pos-image-source.ts`: the
/// `FOR SHARE OF image,source,link,set_row` lease with its file-owner
/// projection joins rendered byte-identical. Binds stay retired.
pub const PRODUCT_IMAGE_SOURCE_LOCK: &str = "pos_lock_product_image_source";
/// PMS rollout POS facts probe retired from `pms-rollout-facts.ts`.
pub const PMS_ROLLOUT_FACTS: &str = "pos_read_pms_rollout_facts";
/// POS executive metric projections retired from
/// `executive-metric-projections.ts`: one kind per collapsed breakdown label
/// (pos-sales status/branch/month, net branch/month, payment-mix
/// branch/month/default). Binds stay in the retired order.
pub const EXEC_POS_SALES_STATUS: &str = "pos_read_exec_metric_pos_sales_status";
pub const EXEC_POS_SALES_BRANCH: &str = "pos_read_exec_metric_pos_sales_branch";
pub const EXEC_POS_SALES_MONTH: &str = "pos_read_exec_metric_pos_sales_month";
pub const EXEC_NET_POS_SALES_BRANCH: &str = "pos_read_exec_metric_net_pos_sales_branch";
pub const EXEC_NET_POS_SALES_MONTH: &str = "pos_read_exec_metric_net_pos_sales_month";
pub const EXEC_POS_PAYMENT_MIX_BRANCH: &str = "pos_read_exec_metric_pos_payment_mix_branch";
pub const EXEC_POS_PAYMENT_MIX_MONTH: &str = "pos_read_exec_metric_pos_payment_mix_month";
pub const EXEC_POS_PAYMENT_MIX_DEFAULT: &str = "pos_read_exec_metric_pos_payment_mix_default";
/// POS attachment policy product probe retired from `attachments-policy-facts.ts`:
/// the fixed product/catalog/assignment/register scope read. Binds stay retired.
pub const ATTACHMENT_POLICY_PRODUCT: &str = "pos_read_attachment_policy_product";
/// POS attachment backfill image scan retired from `attachment-migration-facts.ts`:
/// the fixed company-free specialized-attachment image read. No binds.
pub const ATTACHMENT_BACKFILL_IMAGES: &str = "pos_read_attachment_backfill_images";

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
    STARTUP_ENTRY_BRANCH,
    STARTUP_ENTRY_NONBRANCH,
    STARTUP_ENTRY_PROD_UNBUILT_BRANCH,
    STARTUP_ENTRY_PROD_UNBUILT_NONBRANCH,
    PRODUCT_IMAGE_SOURCE_LOCK,
    PMS_ROLLOUT_FACTS,
    EXEC_POS_SALES_STATUS,
    EXEC_POS_SALES_BRANCH,
    EXEC_POS_SALES_MONTH,
    EXEC_NET_POS_SALES_BRANCH,
    EXEC_NET_POS_SALES_MONTH,
    EXEC_POS_PAYMENT_MIX_BRANCH,
    EXEC_POS_PAYMENT_MIX_MONTH,
    EXEC_POS_PAYMENT_MIX_DEFAULT,
    ATTACHMENT_POLICY_PRODUCT,
    ATTACHMENT_BACKFILL_IMAGES,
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
        STARTUP_ENTRY_BRANCH => r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND (FALSE OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND TRUE AND TRUE AND TRUE
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#,
        STARTUP_ENTRY_NONBRANCH => r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND ((EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.write')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) OR EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.approve')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)))) OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND TRUE AND TRUE AND TRUE
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#,
        STARTUP_ENTRY_PROD_UNBUILT_BRANCH => r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND (FALSE OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='pos' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='inventory' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='finance' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#,
        STARTUP_ENTRY_PROD_UNBUILT_NONBRANCH => r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND ((EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.write')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) OR EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.approve')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)))) OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='pos' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='inventory' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='finance' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#,
        PRODUCT_IMAGE_SOURCE_LOCK => r#"SELECT image.*,set_row.state set_state,link.state link_state,
      set_row.expected_target_version,set_row.component_ref
    FROM pos_product_images image
    JOIN (SELECT "id","upload_id","owner_type","owner_id","purpose","object_key","revision","original_name","media_type","bytes","checksum_sha256","created_by","legal_hold","created_at","revoked_at","company_id","detected_media_type","source_state","scanned_at","scanner_definition_at","preview_object_key","preview_media_type","preview_checksum_sha256","preview_bytes","destroyed_at","legacy_sanitized_only" FROM attachments) source ON source.id=image.attachment_source_id AND source.company_id=image.company_id
      AND source.owner_type='product' AND source.owner_id=image.product_id AND source.source_state='available'
      AND source.checksum_sha256=image.sha256 AND source.object_key=image.object_key
    JOIN (SELECT "id","set_id","attachment_id","upload_intent_id","caption","state","supersedes_link_id","created_by","created_at","expires_at","bound_at","binding_type","binding_id","withdrawn_at","withdrawn_by","withdrawal_reason" FROM attachment_links) link ON link.id=image.attachment_link_id AND link.attachment_id=source.id
    JOIN (SELECT "id","company_id","branch_id","department_id","target_type","target_id","component_kind","component_ref","purpose_key","expected_target_version","policy_version","classification","audience_json","retention_policy_key","retention_policy_version","retain_until","destruction_mode","required_count","max_files","state","created_by","created_at","updated_at","bound_at","bound_command_id" FROM attachment_sets) set_row ON set_row.id=image.attachment_set_id AND link.set_id=set_row.id
      AND set_row.company_id=image.company_id AND set_row.target_type='product' AND set_row.target_id=image.product_id
      AND set_row.purpose_key='product_image' AND set_row.component_kind='record'
    WHERE image.id=? AND image.company_id=? AND (?::text IS NULL OR image.product_id=?)
    FOR SHARE OF image,source,link,set_row"#,
        PMS_ROLLOUT_FACTS => r#"SELECT 1 FROM pos_settings s WHERE s.company_id=? AND s.enabled=true
      AND EXISTS(SELECT 1 FROM pos_registers r WHERE r.company_id=s.company_id AND r.active=true)
      AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","sku","name","unit","price_minor","tax_bps","status","version","tracking_mode" FROM commerce_products) p WHERE p.company_id=s.company_id AND p.status='active')"#,
        EXEC_POS_SALES_STATUS => r#"SELECT s.state label,sum(s.total_minor)::text value FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ? AND s.state='completed' GROUP BY 1 ORDER BY 1"#,
        EXEC_POS_SALES_BRANCH => r#"SELECT COALESCE((SELECT display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) organization_nodes WHERE id=s.branch_id AND company_id=s.company_id),'Company-wide') label,sum(s.total_minor)::text value FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ? AND s.state='completed' GROUP BY 1 ORDER BY 1"#,
        EXEC_POS_SALES_MONTH => r#"SELECT substring(s.business_date,1,7) label,sum(s.total_minor)::text value FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ? AND s.state='completed' GROUP BY 1 ORDER BY 1"#,
        EXEC_NET_POS_SALES_BRANCH => r#"WITH sales AS (
        SELECT s.id,s.id sale_id,s.company_id,s.branch_id,s.business_date event_date,s.total_minor amount_minor
        FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=?
          AND s.business_date BETWEEN ? AND ? AND s.state='completed'
      ), refunds AS (
        SELECT r.id,s.id sale_id,s.company_id,s.branch_id,r.accounting_date event_date,-r.amount_minor amount_minor
        FROM pos_refunds r JOIN pos_sales s ON s.id=r.sale_id AND s.company_id=r.company_id
        WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND s.currency=?
          AND r.accounting_date BETWEEN ? AND ? AND r.kind='sale' AND r.state='completed'
      ), net_events AS (SELECT * FROM sales UNION ALL SELECT * FROM refunds)
      SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=x.branch_id AND n.company_id=x.company_id),'Company-wide') label,COALESCE(sum(x.amount_minor),0)::text value FROM net_events x GROUP BY 1 ORDER BY 1"#,
        EXEC_NET_POS_SALES_MONTH => r#"WITH sales AS (
        SELECT s.id,s.id sale_id,s.company_id,s.branch_id,s.business_date event_date,s.total_minor amount_minor
        FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=?
          AND s.business_date BETWEEN ? AND ? AND s.state='completed'
      ), refunds AS (
        SELECT r.id,s.id sale_id,s.company_id,s.branch_id,r.accounting_date event_date,-r.amount_minor amount_minor
        FROM pos_refunds r JOIN pos_sales s ON s.id=r.sale_id AND s.company_id=r.company_id
        WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND s.currency=?
          AND r.accounting_date BETWEEN ? AND ? AND r.kind='sale' AND r.state='completed'
      ), net_events AS (SELECT * FROM sales UNION ALL SELECT * FROM refunds)
      SELECT substring(x.event_date,1,7) label,COALESCE(sum(x.amount_minor),0)::text value FROM net_events x GROUP BY 1 ORDER BY 1"#,
        EXEC_POS_PAYMENT_MIX_BRANCH => r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=s.branch_id AND n.company_id=s.company_id),'Company-wide') label,COALESCE(sum(p.amount_minor-COALESCE((SELECT sum(rp.amount_minor) FROM pos_refund_payments rp
        JOIN pos_refunds r ON r.id=rp.refund_id AND r.company_id=p.company_id
        WHERE rp.payment_id=p.id AND rp.state='succeeded' AND r.kind='sale'),0)),0)::text value
      FROM pos_payments p JOIN pos_sales s ON s.id=p.sale_id AND s.company_id=p.company_id
      WHERE p.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ?
        AND s.state='completed' AND p.state='succeeded' GROUP BY 1 ORDER BY 1"#,
        EXEC_POS_PAYMENT_MIX_MONTH => r#"SELECT substring(s.business_date,1,7) label,COALESCE(sum(p.amount_minor-COALESCE((SELECT sum(rp.amount_minor) FROM pos_refund_payments rp
        JOIN pos_refunds r ON r.id=rp.refund_id AND r.company_id=p.company_id
        WHERE rp.payment_id=p.id AND rp.state='succeeded' AND r.kind='sale'),0)),0)::text value
      FROM pos_payments p JOIN pos_sales s ON s.id=p.sale_id AND s.company_id=p.company_id
      WHERE p.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ?
        AND s.state='completed' AND p.state='succeeded' GROUP BY 1 ORDER BY 1"#,
        EXEC_POS_PAYMENT_MIX_DEFAULT => r#"SELECT p.method label,COALESCE(sum(p.amount_minor-COALESCE((SELECT sum(rp.amount_minor) FROM pos_refund_payments rp
        JOIN pos_refunds r ON r.id=rp.refund_id AND r.company_id=p.company_id
        WHERE rp.payment_id=p.id AND rp.state='succeeded' AND r.kind='sale'),0)),0)::text value
      FROM pos_payments p JOIN pos_sales s ON s.id=p.sale_id AND s.company_id=p.company_id
      WHERE p.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ?
        AND s.state='completed' AND p.state='succeeded' GROUP BY 1 ORDER BY 1"#,
        ATTACHMENT_POLICY_PRODUCT => r#"SELECT product.company_id,product.version FROM (SELECT "id","company_id","sku","name","unit","price_minor","tax_bps","status","version","tracking_mode" FROM commerce_products) product
    JOIN pos_catalog catalog ON catalog.product_id=product.id AND catalog.company_id=product.company_id
    WHERE product.id=? AND product.company_id=? AND ?::text IS NULL
      AND EXISTS(SELECT 1 FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) grant_row WHERE grant_row.id=? AND grant_row.user_id=?
        AND grant_row.role=? AND grant_row.company_id=product.company_id
        AND iam_assignment_active(grant_row.id,?) AND iam_principal_active(grant_row.user_id,grant_row.company_id,?)
        AND iam_role_allows(grant_row.role,grant_row.company_id,?)
        AND (grant_row.scope_kind='holding' OR grant_row.scope_kind='branch' AND grant_row.scope_node_id=?))
      AND (?::text IS NULL OR EXISTS(SELECT 1 FROM pos_register_catalog selected
        JOIN pos_registers register_row ON register_row.id=selected.register_id
        WHERE selected.product_id=product.id AND register_row.company_id=product.company_id
          AND register_row.branch_id=? AND selected.enabled=true))"#,
        ATTACHMENT_BACKFILL_IMAGES => r#"SELECT image.*,product.version product_version FROM pos_product_images image
    JOIN (SELECT "id","company_id","sku","name","unit","price_minor","tax_bps","status","version","tracking_mode" FROM commerce_products) product ON product.id=image.product_id AND product.company_id=image.company_id
    WHERE image.attachment_source_id IS NULL ORDER BY image.created_at,image.id"#,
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
        (STARTUP_ENTRY_BRANCH, r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND (FALSE OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND TRUE AND TRUE AND TRUE
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#, 12),        (STARTUP_ENTRY_NONBRANCH, r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND ((EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.write')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) OR EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.approve')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)))) OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND TRUE AND TRUE AND TRUE
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#, 21),        (PRODUCT_IMAGE_SOURCE_LOCK, r#"SELECT image.*,set_row.state set_state,link.state link_state,
      set_row.expected_target_version,set_row.component_ref
    FROM pos_product_images image
    JOIN (SELECT "id","upload_id","owner_type","owner_id","purpose","object_key","revision","original_name","media_type","bytes","checksum_sha256","created_by","legal_hold","created_at","revoked_at","company_id","detected_media_type","source_state","scanned_at","scanner_definition_at","preview_object_key","preview_media_type","preview_checksum_sha256","preview_bytes","destroyed_at","legacy_sanitized_only" FROM attachments) source ON source.id=image.attachment_source_id AND source.company_id=image.company_id
      AND source.owner_type='product' AND source.owner_id=image.product_id AND source.source_state='available'
      AND source.checksum_sha256=image.sha256 AND source.object_key=image.object_key
    JOIN (SELECT "id","set_id","attachment_id","upload_intent_id","caption","state","supersedes_link_id","created_by","created_at","expires_at","bound_at","binding_type","binding_id","withdrawn_at","withdrawn_by","withdrawal_reason" FROM attachment_links) link ON link.id=image.attachment_link_id AND link.attachment_id=source.id
    JOIN (SELECT "id","company_id","branch_id","department_id","target_type","target_id","component_kind","component_ref","purpose_key","expected_target_version","policy_version","classification","audience_json","retention_policy_key","retention_policy_version","retain_until","destruction_mode","required_count","max_files","state","created_by","created_at","updated_at","bound_at","bound_command_id" FROM attachment_sets) set_row ON set_row.id=image.attachment_set_id AND link.set_id=set_row.id
      AND set_row.company_id=image.company_id AND set_row.target_type='product' AND set_row.target_id=image.product_id
      AND set_row.purpose_key='product_image' AND set_row.component_kind='record'
    WHERE image.id=? AND image.company_id=? AND (?::text IS NULL OR image.product_id=?)
    FOR SHARE OF image,source,link,set_row"#, 4),        (PMS_ROLLOUT_FACTS, r#"SELECT 1 FROM pos_settings s WHERE s.company_id=? AND s.enabled=true
      AND EXISTS(SELECT 1 FROM pos_registers r WHERE r.company_id=s.company_id AND r.active=true)
      AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","sku","name","unit","price_minor","tax_bps","status","version","tracking_mode" FROM commerce_products) p WHERE p.company_id=s.company_id AND p.status='active')"#, 1),        (EXEC_POS_SALES_STATUS, r#"SELECT s.state label,sum(s.total_minor)::text value FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ? AND s.state='completed' GROUP BY 1 ORDER BY 1"#, 6),        (EXEC_POS_SALES_BRANCH, r#"SELECT COALESCE((SELECT display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) organization_nodes WHERE id=s.branch_id AND company_id=s.company_id),'Company-wide') label,sum(s.total_minor)::text value FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ? AND s.state='completed' GROUP BY 1 ORDER BY 1"#, 6),        (EXEC_POS_SALES_MONTH, r#"SELECT substring(s.business_date,1,7) label,sum(s.total_minor)::text value FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ? AND s.state='completed' GROUP BY 1 ORDER BY 1"#, 6),        (EXEC_NET_POS_SALES_BRANCH, r#"WITH sales AS (
        SELECT s.id,s.id sale_id,s.company_id,s.branch_id,s.business_date event_date,s.total_minor amount_minor
        FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=?
          AND s.business_date BETWEEN ? AND ? AND s.state='completed'
      ), refunds AS (
        SELECT r.id,s.id sale_id,s.company_id,s.branch_id,r.accounting_date event_date,-r.amount_minor amount_minor
        FROM pos_refunds r JOIN pos_sales s ON s.id=r.sale_id AND s.company_id=r.company_id
        WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND s.currency=?
          AND r.accounting_date BETWEEN ? AND ? AND r.kind='sale' AND r.state='completed'
      ), net_events AS (SELECT * FROM sales UNION ALL SELECT * FROM refunds)
      SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=x.branch_id AND n.company_id=x.company_id),'Company-wide') label,COALESCE(sum(x.amount_minor),0)::text value FROM net_events x GROUP BY 1 ORDER BY 1"#, 12),        (EXEC_NET_POS_SALES_MONTH, r#"WITH sales AS (
        SELECT s.id,s.id sale_id,s.company_id,s.branch_id,s.business_date event_date,s.total_minor amount_minor
        FROM pos_sales s WHERE s.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=?
          AND s.business_date BETWEEN ? AND ? AND s.state='completed'
      ), refunds AS (
        SELECT r.id,s.id sale_id,s.company_id,s.branch_id,r.accounting_date event_date,-r.amount_minor amount_minor
        FROM pos_refunds r JOIN pos_sales s ON s.id=r.sale_id AND s.company_id=r.company_id
        WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND s.currency=?
          AND r.accounting_date BETWEEN ? AND ? AND r.kind='sale' AND r.state='completed'
      ), net_events AS (SELECT * FROM sales UNION ALL SELECT * FROM refunds)
      SELECT substring(x.event_date,1,7) label,COALESCE(sum(x.amount_minor),0)::text value FROM net_events x GROUP BY 1 ORDER BY 1"#, 12),        (EXEC_POS_PAYMENT_MIX_BRANCH, r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=s.branch_id AND n.company_id=s.company_id),'Company-wide') label,COALESCE(sum(p.amount_minor-COALESCE((SELECT sum(rp.amount_minor) FROM pos_refund_payments rp
        JOIN pos_refunds r ON r.id=rp.refund_id AND r.company_id=p.company_id
        WHERE rp.payment_id=p.id AND rp.state='succeeded' AND r.kind='sale'),0)),0)::text value
      FROM pos_payments p JOIN pos_sales s ON s.id=p.sale_id AND s.company_id=p.company_id
      WHERE p.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ?
        AND s.state='completed' AND p.state='succeeded' GROUP BY 1 ORDER BY 1"#, 6),        (EXEC_POS_PAYMENT_MIX_MONTH, r#"SELECT substring(s.business_date,1,7) label,COALESCE(sum(p.amount_minor-COALESCE((SELECT sum(rp.amount_minor) FROM pos_refund_payments rp
        JOIN pos_refunds r ON r.id=rp.refund_id AND r.company_id=p.company_id
        WHERE rp.payment_id=p.id AND rp.state='succeeded' AND r.kind='sale'),0)),0)::text value
      FROM pos_payments p JOIN pos_sales s ON s.id=p.sale_id AND s.company_id=p.company_id
      WHERE p.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ?
        AND s.state='completed' AND p.state='succeeded' GROUP BY 1 ORDER BY 1"#, 6),        (EXEC_POS_PAYMENT_MIX_DEFAULT, r#"SELECT p.method label,COALESCE(sum(p.amount_minor-COALESCE((SELECT sum(rp.amount_minor) FROM pos_refund_payments rp
        JOIN pos_refunds r ON r.id=rp.refund_id AND r.company_id=p.company_id
        WHERE rp.payment_id=p.id AND rp.state='succeeded' AND r.kind='sale'),0)),0)::text value
      FROM pos_payments p JOIN pos_sales s ON s.id=p.sale_id AND s.company_id=p.company_id
      WHERE p.company_id=? AND (?::text IS NULL OR s.branch_id=?) AND s.currency=? AND s.business_date BETWEEN ? AND ?
        AND s.state='completed' AND p.state='succeeded' GROUP BY 1 ORDER BY 1"#, 6),
        (ATTACHMENT_POLICY_PRODUCT, r#"SELECT product.company_id,product.version FROM (SELECT "id","company_id","sku","name","unit","price_minor","tax_bps","status","version","tracking_mode" FROM commerce_products) product
    JOIN pos_catalog catalog ON catalog.product_id=product.id AND catalog.company_id=product.company_id
    WHERE product.id=? AND product.company_id=? AND ?::text IS NULL
      AND EXISTS(SELECT 1 FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) grant_row WHERE grant_row.id=? AND grant_row.user_id=?
        AND grant_row.role=? AND grant_row.company_id=product.company_id
        AND iam_assignment_active(grant_row.id,?) AND iam_principal_active(grant_row.user_id,grant_row.company_id,?)
        AND iam_role_allows(grant_row.role,grant_row.company_id,?)
        AND (grant_row.scope_kind='holding' OR grant_row.scope_kind='branch' AND grant_row.scope_node_id=?))
      AND (?::text IS NULL OR EXISTS(SELECT 1 FROM pos_register_catalog selected
        JOIN pos_registers register_row ON register_row.id=selected.register_id
        WHERE selected.product_id=product.id AND register_row.company_id=product.company_id
          AND register_row.branch_id=? AND selected.enabled=true))"#, 12),
        (ATTACHMENT_BACKFILL_IMAGES, r#"SELECT image.*,product.version product_version FROM pos_product_images image
    JOIN (SELECT "id","company_id","sku","name","unit","price_minor","tax_bps","status","version","tracking_mode" FROM commerce_products) product ON product.id=image.product_id AND product.company_id=image.company_id
    WHERE image.attachment_source_id IS NULL ORDER BY image.created_at,image.id"#, 0),
        (STARTUP_ENTRY_PROD_UNBUILT_BRANCH, r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND (FALSE OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='pos' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='inventory' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='finance' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#, 12),
        (STARTUP_ENTRY_PROD_UNBUILT_NONBRANCH, r#"WITH pos_startup_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT a.id FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a CROSS JOIN (SELECT ?::text company_id,?::text branch_id,NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
  WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
  AND ((EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.write')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) OR EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.approve')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)))) OR (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id)) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=pos_startup_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'inventory.prepare')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=pos_startup_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=pos_startup_scope.department_id))))
  AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='pos' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='inventory' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) AND EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=pos_startup_scope.company_id AND f.module_id='finance' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))
  AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=pos_startup_scope.company_id AND starts_at<=pos_startup_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=pos_startup_scope.company_id AND retained_at<=pos_startup_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)))"#, 21),
    ];

    #[test]
    fn r34_sql_is_byte_identical_with_expected_binds() {
        assert_eq!(KINDS.len(), 33);
        assert_eq!(EXPECTED.len(), 33);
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
            PMS_ROLLOUT_FACTS,
            EXEC_POS_SALES_STATUS,
            EXEC_POS_SALES_BRANCH,
            EXEC_POS_SALES_MONTH,
            EXEC_POS_PAYMENT_MIX_BRANCH,
            EXEC_POS_PAYMENT_MIX_MONTH,
            EXEC_POS_PAYMENT_MIX_DEFAULT,
            ATTACHMENT_POLICY_PRODUCT,
            ATTACHMENT_BACKFILL_IMAGES,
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
        assert!(sql(PRODUCT_IMAGE_SOURCE_LOCK)
            .unwrap()
            .ends_with(" FOR SHARE OF image,source,link,set_row"));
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
