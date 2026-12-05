//! Owner-owned SQL registry for the Maintenance read, guard, write and lock plans.
//!
//! The mounted `maintenance/command-plan` route resolves one closed kind to the
//! exact fixed statement. The TypeScript caller executes the returned statement
//! on its own open unit, so no SQL is composed in TypeScript and no statement is
//! executed by this route. A guard is a fixed boolean condition for the Workflow
//! assertion writer; a write is an owner effect; a lock is a caller-unit lock.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlanClass {
    Read,
    Guard,
    Write,
    Lock,
}

impl PlanClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Guard => "guard",
            Self::Write => "write",
            Self::Lock => "lock",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlanStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
    pub class: PlanClass,
}

/// Attachment target provider image (work + optional physical asset).
pub const MAINTENANCE_RD_ATTACHMENT_IMAGE: &str = "maintenance_rd_attachment_image";

/// Maintenance workspace items with owner eligibility and reviewer image.
pub const MAINTENANCE_RD_WORK_ITEMS: &str = "maintenance_rd_work_items";

/// Assets eligible for new maintenance work.
pub const MAINTENANCE_RD_WORK_ASSETS: &str = "maintenance_rd_work_assets";

/// Part consumptions for one work order.
pub const MAINTENANCE_RD_WORK_CONSUMPTIONS: &str = "maintenance_rd_work_consumptions";

/// Work event history ordered by version.
pub const MAINTENANCE_RD_WORK_HISTORY: &str = "maintenance_rd_work_history";

/// Bounded downtime evidence with optional text, cursor and record filters.
pub const MAINTENANCE_RD_WORK_DOWNTIME: &str = "maintenance_rd_work_downtime";

/// Package settlement facts for work, plans and ambiguous occurrences.
pub const MAINTENANCE_RD_PACKAGE_FACTS: &str = "maintenance_rd_package_facts";

/// Attachment owner version condition for one Work row.
pub const MAINTENANCE_GD_ATTACHMENT_WORK: &str = "maintenance_gd_attachment_work";

/// Atomic attachment version step for one Work row.
pub const MAINTENANCE_WR_ATTACHMENT_WORK_VERSION: &str = "maintenance_wr_attachment_work_version";

/// Package settlement source lock.
pub const MAINTENANCE_LK_PACKAGE_SOURCES: &str = "maintenance_lk_package_sources";

/// Asset settlement reference lock retained for the Assets caller.
pub const MAINTENANCE_LK_SETTLEMENT_REFS: &str = "maintenance_lk_settlement_refs";

/// Finance lineage source lock retained for the Finance callers.
pub const MAINTENANCE_LK_FINANCE_SOURCES: &str = "maintenance_lk_finance_sources";

/// Purchase source lock retained for the Assets caller.
pub const MAINTENANCE_LK_PURCHASE_SOURCES: &str = "maintenance_lk_purchase_sources";

pub const STATEMENTS: &[PlanStatement] = &[
    PlanStatement {
        kind: MAINTENANCE_RD_ATTACHMENT_IMAGE,
        sql: r#"SELECT jsonb_build_object('work',to_jsonb(work),'asset',to_jsonb(asset))::text image
 FROM maintenance_work_orders work LEFT JOIN (SELECT "id","company_id","branch_id","department_id","code","name","category","currency","cost_minor","condition","lifecycle_status","placement","custodian_id","acquired_date","warranty_end","retirement_reason","version","created_by","created_at","updated_at","finance_asset_id","finance_asset_version" FROM operational_assets) asset ON asset.id=work.asset_id AND asset.company_id=work.company_id
 WHERE work.id=? AND work.company_id=?"#,
        bind_count: 2,
        class: PlanClass::Read,
    },
    PlanStatement {
        kind: MAINTENANCE_RD_WORK_ITEMS,
        sql: r#"SELECT w.*,a.code asset_code,a.name asset_name,CASE WHEN EXISTS(SELECT 1 FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) x JOIN (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) p ON p.user_id=x.user_id AND p.company_id=x.company_id JOIN (SELECT "id","person_id","company_id","branch_id","department_id","worker_type","employment_type","status","start_date","end_date","manager_person_id","job_title","currency","version","created_by","created_at","updated_at","pay_group_id","level_id","position_id","self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id WHERE x.company_id=w.company_id AND x.user_id=w.owner_id AND iam_assignment_active(x.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(x.user_id,x.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(x.role,x.company_id,'records.write') AND (x.scope_kind='holding' OR (x.scope_kind='branch' AND x.scope_node_id=w.branch_id) OR (x.scope_kind='department' AND x.scope_node_id=w.department_id)) AND p.status='active' AND p.merged_into_id IS NULL AND e.status='active' AND e.start_date<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.end_date IS NULL OR e.end_date>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))) THEN 1 ELSE 0 END owner_eligible,CASE WHEN EXISTS(SELECT 1 FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) x JOIN (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) p ON p.user_id=x.user_id AND p.company_id=x.company_id JOIN (SELECT "id","person_id","company_id","branch_id","department_id","worker_type","employment_type","status","start_date","end_date","manager_person_id","job_title","currency","version","created_by","created_at","updated_at","pay_group_id","level_id","position_id","self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id WHERE x.company_id=w.company_id AND x.user_id=? AND iam_assignment_active(x.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(x.user_id,x.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(x.role,x.company_id,'records.review') AND (x.scope_kind='holding' OR (x.scope_kind='branch' AND x.scope_node_id=w.branch_id) OR (x.scope_kind='department' AND x.scope_node_id=w.department_id)) AND p.status='active' AND p.merged_into_id IS NULL AND e.status='active' AND e.start_date<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.end_date IS NULL OR e.end_date>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))) THEN 1 ELSE 0 END can_review,(SELECT legal_name FROM (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) hr_people WHERE company_id=w.company_id AND user_id=w.owner_id AND merged_into_id IS NULL LIMIT 1) owner_name FROM maintenance_work_orders w JOIN (SELECT "id","company_id","branch_id","department_id","code","name","category","currency","cost_minor","condition","lifecycle_status","placement","custodian_id","acquired_date","warranty_end","retirement_reason","version","created_by","created_at","updated_at","finance_asset_id","finance_asset_version" FROM operational_assets) a ON a.id=w.asset_id WHERE w.company_id=? AND (?::text IS NULL OR w.branch_id=?) AND (?::text IS NULL OR w.department_id=?) ORDER BY w.updated_at DESC,w.id"#,
        bind_count: 6,
        class: PlanClass::Read,
    },
    PlanStatement {
        kind: MAINTENANCE_RD_WORK_ASSETS,
        sql: r#"SELECT a.id,a.code,a.name,a.version,a.condition,a.lifecycle_status FROM (SELECT "id","company_id","branch_id","department_id","code","name","category","currency","cost_minor","condition","lifecycle_status","placement","custodian_id","acquired_date","warranty_end","retirement_reason","version","created_by","created_at","updated_at","finance_asset_id","finance_asset_version" FROM operational_assets) a WHERE a.company_id=? AND (?::text IS NULL OR a.branch_id=?) AND (?::text IS NULL OR a.department_id=?) AND a.lifecycle_status IN ('in_service','registered','maintenance') AND NOT EXISTS(SELECT 1 FROM maintenance_work_orders w WHERE w.asset_id=a.id AND w.status NOT IN ('completed','cancelled')) ORDER BY a.code"#,
        bind_count: 5,
        class: PlanClass::Read,
    },
    PlanStatement {
        kind: MAINTENANCE_RD_WORK_CONSUMPTIONS,
        sql: r#"SELECT p.*,j.status journal_status,product.name product_name FROM (SELECT "id","company_id","branch_id","department_id","source_kind","source_id","source_version","warehouse_id","product_id","quantity_milli","value_minor","currency","movement_date","journal_id","reason","created_by","created_at" FROM operational_inventory_consumptions) p JOIN (SELECT "id","company_id","chart_id","period_id","journal_number","entry_date","currency","fx_rate_micros","source_type","source_id","memo","status","is_opening","version","created_by","posted_by","posted_at","reversed_by","reversed_at","created_at","updated_at" FROM finance_journals) j ON j.id=p.journal_id JOIN (SELECT "id","company_id","sku","name","unit","price_minor","tax_bps","status","version","tracking_mode" FROM commerce_products) product ON product.id=p.product_id WHERE p.source_kind='maintenance' AND p.source_id=? ORDER BY p.created_at,p.id"#,
        bind_count: 1,
        class: PlanClass::Read,
    },
    PlanStatement {
        kind: MAINTENANCE_RD_WORK_HISTORY,
        sql: r#"SELECT * FROM maintenance_work_events WHERE work_order_id=? ORDER BY version"#,
        bind_count: 1,
        class: PlanClass::Read,
    },
    PlanStatement {
        kind: MAINTENANCE_RD_WORK_DOWNTIME,
        sql: r#"SELECT w.id,w.version::text version,w.status,w.title,a.code asset_code,a.name asset_name,w.downtime_started_at::text downtime_started_at,w.downtime_ended_at::text downtime_ended_at FROM maintenance_work_orders w JOIN (SELECT "id","company_id","branch_id","department_id","code","name","category","currency","cost_minor","condition","lifecycle_status","placement","custodian_id","acquired_date","warranty_end","retirement_reason","version","created_by","created_at","updated_at","finance_asset_id","finance_asset_version" FROM operational_assets) a ON a.id=w.asset_id AND a.company_id=w.company_id WHERE w.company_id=? AND (?::text IS NULL OR w.branch_id=?) AND (?::text IS NULL OR w.department_id=?) AND w.status IN ('completed','cancelled') AND w.downtime_started_at IS NOT NULL AND w.downtime_ended_at IS NOT NULL AND w.downtime_ended_at>w.downtime_started_at AND w.downtime_started_at<? AND w.downtime_ended_at>? AND position(lower(?) in lower(concat_ws(' ',w.title,a.code,a.name)))>0 AND (w.downtime_ended_at,w.id)<(?::bigint,?) AND w.id=? ORDER BY w.downtime_ended_at DESC,w.id DESC LIMIT ?"#,
        bind_count: 12,
        class: PlanClass::Read,
    },
    PlanStatement {
        kind: MAINTENANCE_RD_PACKAGE_FACTS,
        sql: r#"WITH scope AS(SELECT ?::text company_id,?::text package_id),work AS MATERIALIZED(SELECT work.* FROM (SELECT work.*,COALESCE(asset.source_valid AND asset.branch_id=work.branch_id AND asset.department_id IS NOT DISTINCT FROM work.department_id,false) source_valid FROM maintenance_work_orders work LEFT JOIN (SELECT asset.*,COALESCE(EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) branch WHERE branch.id=asset.branch_id AND branch.company_id=asset.company_id AND branch.kind IN ('branch','headquarters')) AND (asset.department_id IS NULL OR EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) department WHERE department.id=asset.department_id AND department.company_id=asset.company_id AND department.branch_id=asset.branch_id AND department.kind='department')),false) source_valid FROM operational_assets asset) asset ON asset.id=work.asset_id AND asset.company_id=work.company_id) work,scope WHERE work.company_id=scope.company_id AND (scope.package_id='assets' OR scope.package_id='assets-preventive' AND EXISTS(SELECT 1 FROM maintenance_preventive_occurrences occurrence WHERE occurrence.work_order_id=work.id) OR scope.package_id='assets-parts-costs' AND EXISTS(SELECT 1 FROM (SELECT * FROM operational_inventory_consumptions WHERE source_kind='maintenance') part WHERE part.source_id=work.id))),plans AS MATERIALIZED(SELECT plan.* FROM (SELECT plan.*,COALESCE(asset.source_valid AND asset.branch_id=plan.branch_id AND asset.department_id IS NOT DISTINCT FROM plan.department_id,false) source_valid FROM maintenance_preventive_plans plan LEFT JOIN (SELECT asset.*,COALESCE(EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) branch WHERE branch.id=asset.branch_id AND branch.company_id=asset.company_id AND branch.kind IN ('branch','headquarters')) AND (asset.department_id IS NULL OR EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) department WHERE department.id=asset.department_id AND department.company_id=asset.company_id AND department.branch_id=asset.branch_id AND department.kind='department')),false) source_valid FROM operational_assets asset) asset ON asset.id=plan.asset_id AND asset.company_id=plan.company_id) plan,scope WHERE plan.company_id=scope.company_id AND scope.package_id<>'assets-parts-costs')
 SELECT 'work' kind,work.id,work.version,work.status state,NOT work.source_valid OR work.status NOT IN ('completed','cancelled') OR work.downtime_started_at IS NOT NULL AND work.downtime_ended_at IS NULL pending FROM work
 UNION ALL SELECT 'preventive-plan',plan.id,plan.version,plan.status,NOT plan.source_valid OR plan.status<>'cancelled' FROM plans plan
 UNION ALL SELECT 'occurrence',occurrence.id,occurrence.plan_version,'ambiguous-source',true FROM maintenance_preventive_occurrences occurrence JOIN plans plan ON plan.id=occurrence.plan_id LEFT JOIN (SELECT work.* FROM (SELECT work.*,COALESCE(asset.source_valid AND asset.branch_id=work.branch_id AND asset.department_id IS NOT DISTINCT FROM work.department_id,false) source_valid FROM maintenance_work_orders work LEFT JOIN (SELECT asset.*,COALESCE(EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) branch WHERE branch.id=asset.branch_id AND branch.company_id=asset.company_id AND branch.kind IN ('branch','headquarters')) AND (asset.department_id IS NULL OR EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) department WHERE department.id=asset.department_id AND department.company_id=asset.company_id AND department.branch_id=asset.branch_id AND department.kind='department')),false) source_valid FROM operational_assets asset) asset ON asset.id=work.asset_id AND asset.company_id=work.company_id) work,scope WHERE work.company_id=scope.company_id AND (scope.package_id='assets' OR scope.package_id='assets-preventive' AND EXISTS(SELECT 1 FROM maintenance_preventive_occurrences occurrence WHERE occurrence.work_order_id=work.id) OR scope.package_id='assets-parts-costs' AND EXISTS(SELECT 1 FROM (SELECT * FROM operational_inventory_consumptions WHERE source_kind='maintenance') part WHERE part.source_id=work.id))) generated ON generated.id=occurrence.work_order_id AND generated.company_id=plan.company_id WHERE generated.id IS NULL OR generated.asset_id<>plan.asset_id OR occurrence.plan_version>plan.version OR NOT generated.source_valid OR occurrence.source_asset_version>(SELECT version FROM (SELECT asset.*,COALESCE(EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) branch WHERE branch.id=asset.branch_id AND branch.company_id=asset.company_id AND branch.kind IN ('branch','headquarters')) AND (asset.department_id IS NULL OR EXISTS(SELECT 1 FROM (SELECT id,company_id,branch_id,kind,status FROM organization_nodes) department WHERE department.id=asset.department_id AND department.company_id=asset.company_id AND department.branch_id=asset.branch_id AND department.kind='department')),false) source_valid FROM operational_assets asset) actual WHERE actual.id=plan.asset_id AND actual.company_id=plan.company_id)
 ORDER BY kind,id"#,
        bind_count: 2,
        class: PlanClass::Read,
    },
    PlanStatement {
        kind: MAINTENANCE_GD_ATTACHMENT_WORK,
        sql: r#"EXISTS(SELECT 1 FROM maintenance_work_orders WHERE id=? AND company_id=? AND version=?)"#,
        bind_count: 3,
        class: PlanClass::Guard,
    },
    PlanStatement {
        kind: MAINTENANCE_WR_ATTACHMENT_WORK_VERSION,
        sql: r#"UPDATE maintenance_work_orders SET version=version+1,updated_at=? WHERE id=? AND version=?"#,
        bind_count: 3,
        class: PlanClass::Write,
    },
    PlanStatement {
        kind: MAINTENANCE_LK_PACKAGE_SOURCES,
        sql: r#"LOCK TABLE maintenance_work_orders,maintenance_work_events,maintenance_preventive_plans,maintenance_preventive_events,maintenance_preventive_occurrences IN SHARE MODE"#,
        bind_count: 0,
        class: PlanClass::Lock,
    },
    PlanStatement {
        kind: MAINTENANCE_LK_SETTLEMENT_REFS,
        sql: r#"LOCK TABLE maintenance_work_orders,maintenance_preventive_plans IN SHARE MODE"#,
        bind_count: 0,
        class: PlanClass::Lock,
    },
    PlanStatement {
        kind: MAINTENANCE_LK_FINANCE_SOURCES,
        sql: r#"LOCK TABLE operational_inventory_consumptions,maintenance_work_orders,operational_assets IN SHARE MODE"#,
        bind_count: 0,
        class: PlanClass::Lock,
    },
    PlanStatement {
        kind: MAINTENANCE_LK_PURCHASE_SOURCES,
        sql: r#"LOCK TABLE maintenance_work_orders,maintenance_preventive_plans,maintenance_preventive_occurrences IN SHARE ROW EXCLUSIVE MODE"#,
        bind_count: 0,
        class: PlanClass::Lock,
    },
];

pub fn plan_statement(kind: &str) -> Option<&'static PlanStatement> {
    STATEMENTS.iter().find(|statement| statement.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_kinds_are_unique_and_bounded() {
        assert_eq!(STATEMENTS.len(), 13);
        for (index, statement) in STATEMENTS.iter().enumerate() {
            assert!(statement.kind.starts_with("maintenance_"));
            assert!(STATEMENTS[index + 1..]
                .iter()
                .all(|other| other.kind != statement.kind));
            assert_eq!(statement.sql.matches('?').count(), statement.bind_count);
            assert!(!statement.sql.contains("INSERT"));
            assert!(!statement.sql.contains("DELETE"));
            match statement.class {
                PlanClass::Read => {
                    assert!(
                        statement.sql.starts_with("SELECT ") || statement.sql.starts_with("WITH ")
                    )
                }
                PlanClass::Guard => assert!(statement.sql.starts_with("EXISTS(SELECT 1 FROM ")),
                PlanClass::Write => assert!(statement
                    .sql
                    .starts_with("UPDATE maintenance_work_orders SET ")),
                PlanClass::Lock => assert!(statement.sql.starts_with("LOCK TABLE ")),
            }
            assert_eq!(
                plan_statement(statement.kind).map(|found| found.kind),
                Some(statement.kind)
            );
        }
        assert!(plan_statement("maintenance_rd_missing").is_none());
        assert!(plan_statement("SELECT * FROM maintenance_work_orders").is_none());
    }

    #[test]
    fn statement_bytes_are_pinned_to_the_retired_typescript_compositions() {
        for (kind, length) in [
            (MAINTENANCE_RD_ATTACHMENT_IMAGE, 566usize),
            (MAINTENANCE_RD_WORK_ITEMS, 4147usize),
            (MAINTENANCE_RD_WORK_ASSETS, 713usize),
            (MAINTENANCE_RD_WORK_CONSUMPTIONS, 901usize),
            (MAINTENANCE_RD_WORK_HISTORY, 76usize),
            (MAINTENANCE_RD_WORK_DOWNTIME, 1095usize),
            (MAINTENANCE_RD_PACKAGE_FACTS, 5200usize),
            (MAINTENANCE_GD_ATTACHMENT_WORK, 87usize),
            (MAINTENANCE_WR_ATTACHMENT_WORK_VERSION, 90usize),
            (MAINTENANCE_LK_PACKAGE_SOURCES, 166usize),
            (MAINTENANCE_LK_SETTLEMENT_REFS, 77usize),
            (MAINTENANCE_LK_FINANCE_SOURCES, 102usize),
            (MAINTENANCE_LK_PURCHASE_SOURCES, 126usize),
        ] {
            let statement = plan_statement(kind).unwrap();
            assert_eq!(statement.sql.len(), length, "{kind}");
        }
        assert_eq!(
            plan_statement(MAINTENANCE_GD_ATTACHMENT_WORK).unwrap().sql,
            "EXISTS(SELECT 1 FROM maintenance_work_orders WHERE id=? AND company_id=? AND version=?)"
        );
        assert_eq!(
            plan_statement(MAINTENANCE_WR_ATTACHMENT_WORK_VERSION).unwrap().sql,
            "UPDATE maintenance_work_orders SET version=version+1,updated_at=? WHERE id=? AND version=?"
        );
        assert_eq!(
            plan_statement(MAINTENANCE_LK_PACKAGE_SOURCES).unwrap().sql,
            "LOCK TABLE maintenance_work_orders,maintenance_work_events,maintenance_preventive_plans,maintenance_preventive_events,maintenance_preventive_occurrences IN SHARE MODE"
        );
        assert_eq!(
            plan_statement(MAINTENANCE_LK_SETTLEMENT_REFS).unwrap().sql,
            "LOCK TABLE maintenance_work_orders,maintenance_preventive_plans IN SHARE MODE"
        );
        assert_eq!(
            plan_statement(MAINTENANCE_LK_FINANCE_SOURCES).unwrap().sql,
            "LOCK TABLE operational_inventory_consumptions,maintenance_work_orders,operational_assets IN SHARE MODE"
        );
        assert_eq!(
            plan_statement(MAINTENANCE_LK_PURCHASE_SOURCES).unwrap().sql,
            "LOCK TABLE maintenance_work_orders,maintenance_preventive_plans,maintenance_preventive_occurrences IN SHARE ROW EXCLUSIVE MODE"
        );
    }
}
