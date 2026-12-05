//! Owner-owned caller-unit read plans for Projects. Generated from the retired
//! TypeScript SELECT literals with their exact positional payload; the caller
//! resolves a closed kind here and composes the returned statement inside its
//! own transaction. A caller never supplies SQL or a relation name and no
//! TypeScript SQL remains for these kinds.
//!
//! Reads carry no receipt/audit/outbox ledger: the caller runs them on the same
//! unit as the surrounding work, so they observe uncommitted effects.

/// A planned owner read. `kind` is the allow-listed discriminator, `sql` the
/// exact statement the retired owner literal bound and `bind_count` the
/// positional argument count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

/// Native successor of the r44 `final-root-owner-projection-sources` member
/// projection. Both closed final-root sources now delegate to the single owner
/// renderer `selectProjectionFrom` (read-tail-r40); this crate records their
/// exact byte-identical statements.
pub const RD_FINAL_ROOT_MEMBERS: &str = "projects_rd_final_root_members";
const SQL_FINAL_ROOT_MEMBERS: &str =
    "SELECT \"project_id\",\"user_id\",\"added_by\",\"created_at\" FROM staff_project_members";
const READ_FINAL_ROOT_MEMBERS: NativeReadStatement = NativeReadStatement {
    kind: RD_FINAL_ROOT_MEMBERS,
    sql: SQL_FINAL_ROOT_MEMBERS,
    bind_count: 0,
};

/// Native successor of the r44 final-root projects projection.
pub const RD_FINAL_ROOT_PROJECTS: &str = "projects_rd_final_root_projects";
const SQL_FINAL_ROOT_PROJECTS: &str =
    "SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"title\",\"description\",\"owner_user_id\",\"version\",\"created_at\",\"updated_at\",\"lifecycle_status\" FROM staff_projects";
const READ_FINAL_ROOT_PROJECTS: NativeReadStatement = NativeReadStatement {
    kind: RD_FINAL_ROOT_PROJECTS,
    sql: SQL_FINAL_ROOT_PROJECTS,
    bind_count: 0,
};

/// Native successors of the static Projects task-alert, purchase and attachment
/// point reads. Each statement keeps the exact retired TypeScript literal and
/// positional bind count; locks and caller-varying fragments stay with their
/// callers.
pub const RD_TASK_ALERT_IMAGE: &str = "projects_rd_task_alert_image";
const SQL_TASK_ALERT_IMAGE: &str = "SELECT jsonb_build_object('task',to_jsonb(t),'project',(SELECT to_jsonb(p) FROM staff_projects p WHERE p.id=t.project_id AND p.company_id=t.company_id),'delegations',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM staff_task_delegations d WHERE d.task_id=t.id AND d.company_id=t.company_id),'approval',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(i),'steps',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM approval_steps s WHERE s.instance_id=i.id)) ORDER BY i.id) FROM approval_instances i WHERE i.record_type='task' AND i.record_id=t.id AND i.company_id=t.company_id),'origin',(SELECT jsonb_agg(jsonb_build_object('origin',to_jsonb(o),'post',to_jsonb(p)) ORDER BY o.post_id) FROM social_task_origins o LEFT JOIN social_posts p ON p.id=o.post_id WHERE o.task_id=t.id))::text image FROM staff_tasks t WHERE t.id=? AND t.company_id=?";
const READ_TASK_ALERT_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_ALERT_IMAGE,
    sql: SQL_TASK_ALERT_IMAGE,
    bind_count: 2,
};

pub const RD_ALERT_RECIPIENT_ASSIGNMENTS: &str = "projects_rd_alert_recipient_assignments";
const SQL_ALERT_RECIPIENT_ASSIGNMENTS: &str = "SELECT id,version FROM assignments WHERE user_id=? AND company_id=? AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(user_id,company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(role,company_id,'records.read') ORDER BY id";
const READ_ALERT_RECIPIENT_ASSIGNMENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_ALERT_RECIPIENT_ASSIGNMENTS,
    sql: SQL_ALERT_RECIPIENT_ASSIGNMENTS,
    bind_count: 2,
};

pub const RD_PURCHASE_SOURCE: &str = "projects_rd_purchase_source";
const SQL_PURCHASE_SOURCE: &str = "SELECT p.id,p.company_id,p.branch_id,p.department_id,p.owner_user_id FROM staff_projects p\n WHERE p.id=? AND p.company_id=?\n AND (NOT ?::boolean OR p.owner_user_id=? OR EXISTS(SELECT 1 FROM staff_project_members m WHERE m.project_id=p.id AND m.user_id=?))";
const READ_PURCHASE_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_PURCHASE_SOURCE,
    sql: SQL_PURCHASE_SOURCE,
    bind_count: 5,
};

pub const RD_COMMAND_RECEIPT_OPERATION: &str = "projects_rd_command_receipt_operation";
const SQL_COMMAND_RECEIPT_OPERATION: &str = "SELECT operation FROM command_receipts WHERE command_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const READ_COMMAND_RECEIPT_OPERATION: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMAND_RECEIPT_OPERATION,
    sql: SQL_COMMAND_RECEIPT_OPERATION,
    bind_count: 3,
};

pub const RD_PROJECT_MEMBER_ROWS: &str = "projects_rd_project_member_rows";
const SQL_PROJECT_MEMBER_ROWS: &str = "SELECT user_id FROM staff_project_members WHERE project_id=? ORDER BY user_id";
const READ_PROJECT_MEMBER_ROWS: NativeReadStatement = NativeReadStatement {
    kind: RD_PROJECT_MEMBER_ROWS,
    sql: SQL_PROJECT_MEMBER_ROWS,
    bind_count: 1,
};

pub const RD_TASK_IMAGE: &str = "projects_rd_task_image";
const SQL_TASK_IMAGE: &str = "SELECT (to_jsonb(t)-'updated_at')::text image FROM staff_tasks t WHERE id=? AND company_id=?";
const READ_TASK_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_IMAGE,
    sql: SQL_TASK_IMAGE,
    bind_count: 2,
};

pub const RD_ATTACHMENT_PROJECT_DESCRIPTOR: &str = "projects_rd_attachment_project_descriptor";
const SQL_ATTACHMENT_PROJECT_DESCRIPTOR: &str = "SELECT company_id,branch_id AS branch_id,department_id AS department_id,version AS version FROM staff_projects WHERE id=? AND company_id=?";
const READ_ATTACHMENT_PROJECT_DESCRIPTOR: NativeReadStatement = NativeReadStatement {
    kind: RD_ATTACHMENT_PROJECT_DESCRIPTOR,
    sql: SQL_ATTACHMENT_PROJECT_DESCRIPTOR,
    bind_count: 2,
};

pub const RD_ATTACHMENT_PROJECT_OWNER: &str = "projects_rd_attachment_project_owner";
const SQL_ATTACHMENT_PROJECT_OWNER: &str = "SELECT p.company_id,p.branch_id,p.department_id,p.version,p.lifecycle_status,\n      CASE WHEN iam_same_person(p.owner_user_id,?,p.company_id) THEN 1 ELSE 0 END is_owner\n      FROM staff_projects p WHERE p.id=? AND p.company_id=? AND\n      (iam_same_person(p.owner_user_id,?,p.company_id) OR EXISTS(SELECT 1 FROM staff_project_members m WHERE m.project_id=p.id AND m.user_id=?))";
const READ_ATTACHMENT_PROJECT_OWNER: NativeReadStatement = NativeReadStatement {
    kind: RD_ATTACHMENT_PROJECT_OWNER,
    sql: SQL_ATTACHMENT_PROJECT_OWNER,
    bind_count: 5,
};

pub const RD_COLLABORATION_HOME_PROJECTS: &str = "projects_rd_collaboration_home_projects";
const SQL_COLLABORATION_HOME_PROJECTS: &str = "SELECT p.id,p.title FROM staff_projects p WHERE p.company_id=?\n      AND (p.owner_user_id=? OR EXISTS(SELECT 1 FROM staff_project_members m WHERE m.project_id=p.id AND m.user_id=?))\n      ORDER BY p.title,p.id LIMIT 100";
const READ_COLLABORATION_HOME_PROJECTS: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLABORATION_HOME_PROJECTS,
    sql: SQL_COLLABORATION_HOME_PROJECTS,
    bind_count: 3,
};

pub const RD_ASSIGNMENT_VERSION: &str = "projects_rd_assignment_version";
const SQL_ASSIGNMENT_VERSION: &str =
    "SELECT version FROM assignments WHERE id=? AND user_id=? AND company_id=? AND role=?";
const READ_ASSIGNMENT_VERSION: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSIGNMENT_VERSION,
    sql: SQL_ASSIGNMENT_VERSION,
    bind_count: 4,
};

pub const RD_TASK_PROJECT_ID: &str = "projects_rd_task_project_id";
const SQL_TASK_PROJECT_ID: &str =
    "SELECT project_id FROM staff_tasks WHERE id=? AND company_id=?";
const READ_TASK_PROJECT_ID: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_PROJECT_ID,
    sql: SQL_TASK_PROJECT_ID,
    bind_count: 2,
};

/// Native successors of the fixed Projects purchase-target, assignment
/// authority and native-source identity reads. The permission literal in the
/// two authority statements is a positional bind now (the only SQL change);
/// every relation, predicate, alias, whitespace byte and bind order is the
/// retired TypeScript literal's.
pub const RD_PURCHASE_TARGET_MILESTONE: &str = "projects_rd_purchase_target_milestone";
const SQL_RD_PURCHASE_TARGET_MILESTONE: &str = "SELECT id,company_id,project_id FROM staff_project_milestones WHERE company_id=? AND id=?";
const READ_RD_PURCHASE_TARGET_MILESTONE: NativeReadStatement = NativeReadStatement { kind: RD_PURCHASE_TARGET_MILESTONE, sql: SQL_RD_PURCHASE_TARGET_MILESTONE, bind_count: 2 };

pub const RD_PURCHASE_TARGET_WORK_LOG: &str = "projects_rd_purchase_target_work_log";
const SQL_RD_PURCHASE_TARGET_WORK_LOG: &str = "SELECT id,company_id,project_id,user_id FROM staff_project_work_logs WHERE company_id=? AND id=?";
const READ_RD_PURCHASE_TARGET_WORK_LOG: NativeReadStatement = NativeReadStatement { kind: RD_PURCHASE_TARGET_WORK_LOG, sql: SQL_RD_PURCHASE_TARGET_WORK_LOG, bind_count: 2 };

pub const RD_PURCHASE_TARGET_WORK_DATE: &str = "projects_rd_purchase_target_work_date";
const SQL_RD_PURCHASE_TARGET_WORK_DATE: &str = "SELECT id,company_id,project_id,user_id FROM staff_project_work_logs WHERE company_id=? AND project_id=? AND work_date=? AND iam_same_person(user_id,?,company_id)";
const READ_RD_PURCHASE_TARGET_WORK_DATE: NativeReadStatement = NativeReadStatement { kind: RD_PURCHASE_TARGET_WORK_DATE, sql: SQL_RD_PURCHASE_TARGET_WORK_DATE, bind_count: 4 };

pub const RD_PURCHASE_TARGET_ALLOCATION: &str = "projects_rd_purchase_target_allocation";
const SQL_RD_PURCHASE_TARGET_ALLOCATION: &str = "SELECT id,company_id,project_id,journal_line_id,created_by FROM staff_project_cost_allocations WHERE company_id=? AND id=?";
const READ_RD_PURCHASE_TARGET_ALLOCATION: NativeReadStatement = NativeReadStatement { kind: RD_PURCHASE_TARGET_ALLOCATION, sql: SQL_RD_PURCHASE_TARGET_ALLOCATION, bind_count: 2 };

pub const RD_PURCHASE_TARGET_COST_LINE: &str = "projects_rd_purchase_target_cost_line";
const SQL_RD_PURCHASE_TARGET_COST_LINE: &str = "SELECT id,company_id,project_id,journal_line_id,created_by FROM staff_project_cost_allocations WHERE company_id=? AND project_id=? AND journal_line_id=?";
const READ_RD_PURCHASE_TARGET_COST_LINE: NativeReadStatement = NativeReadStatement { kind: RD_PURCHASE_TARGET_COST_LINE, sql: SQL_RD_PURCHASE_TARGET_COST_LINE, bind_count: 3 };

pub const RD_PURCHASE_TARGET_HANDOFF: &str = "projects_rd_purchase_target_handoff";
const SQL_RD_PURCHASE_TARGET_HANDOFF: &str = "SELECT id,company_id,project_id,source_project_version,recipient_id,prepared_by FROM staff_project_handoffs WHERE company_id=? AND id=?";
const READ_RD_PURCHASE_TARGET_HANDOFF: NativeReadStatement = NativeReadStatement { kind: RD_PURCHASE_TARGET_HANDOFF, sql: SQL_RD_PURCHASE_TARGET_HANDOFF, bind_count: 2 };

pub const RD_PURCHASE_ASSIGNMENT_AUTHORITY: &str = "projects_rd_purchase_assignment_authority";
const SQL_RD_PURCHASE_ASSIGNMENT_AUTHORITY: &str = "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=project_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,?)\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=project_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=project_scope.department_id)) allowed FROM\n (SELECT ?::text company_id,?::text branch_id,?::text department_id) project_scope";
const READ_RD_PURCHASE_ASSIGNMENT_AUTHORITY: NativeReadStatement = NativeReadStatement { kind: RD_PURCHASE_ASSIGNMENT_AUTHORITY, sql: SQL_RD_PURCHASE_ASSIGNMENT_AUTHORITY, bind_count: 7 };

pub const RD_METRIC_ASSIGNMENT_AUTHORITY: &str = "projects_rd_metric_assignment_authority";
const SQL_RD_METRIC_ASSIGNMENT_AUTHORITY: &str = "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=project_metric_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,?)\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=project_metric_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=project_metric_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) project_metric_scope";
const READ_RD_METRIC_ASSIGNMENT_AUTHORITY: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ASSIGNMENT_AUTHORITY, sql: SQL_RD_METRIC_ASSIGNMENT_AUTHORITY, bind_count: 7 };

pub const RD_TASK_SOURCE: &str = "projects_rd_task_source";
const SQL_RD_TASK_SOURCE: &str = "SELECT id,company_id,branch_id,department_id,creator_user_id,assignee_user_id,project_id,template_id,schedule_id,state,version FROM staff_tasks WHERE id=? AND company_id=?";
const READ_RD_TASK_SOURCE: NativeReadStatement = NativeReadStatement { kind: RD_TASK_SOURCE, sql: SQL_RD_TASK_SOURCE, bind_count: 2 };

pub const RD_NATIVE_SOURCE_IDENTITY: &str = "projects_rd_native_source_identity";
const SQL_RD_NATIVE_SOURCE_IDENTITY: &str = "SELECT 1 FROM (SELECT id,id project_id,company_id,'project' kind,'projects.wbs' capability,NULL::text source_user_id FROM staff_projects\n UNION ALL SELECT id,project_id,company_id,'milestone','projects.wbs',NULL::text FROM staff_project_milestones\n UNION ALL SELECT id,project_id,company_id,'work_log','projects.time',user_id FROM staff_project_work_logs\n UNION ALL SELECT id,project_id,company_id,'allocation','projects.costs',NULL::text FROM staff_project_cost_allocations\n UNION ALL SELECT id,project_id,company_id,'handoff','projects.handover',NULL::text FROM staff_project_handoffs\n UNION ALL SELECT id,project_id,company_id,'task','projects.tasks',NULL::text FROM staff_tasks WHERE project_id IS NOT NULL) native WHERE id=?";
const READ_RD_NATIVE_SOURCE_IDENTITY: NativeReadStatement = NativeReadStatement { kind: RD_NATIVE_SOURCE_IDENTITY, sql: SQL_RD_NATIVE_SOURCE_IDENTITY, bind_count: 1 };

const READS: &[NativeReadStatement] = &[
    READ_FINAL_ROOT_MEMBERS,
    READ_FINAL_ROOT_PROJECTS,
    READ_TASK_ALERT_IMAGE,
    READ_ALERT_RECIPIENT_ASSIGNMENTS,
    READ_PURCHASE_SOURCE,
    READ_COMMAND_RECEIPT_OPERATION,
    READ_PROJECT_MEMBER_ROWS,
    READ_TASK_IMAGE,
    READ_ATTACHMENT_PROJECT_DESCRIPTOR,
    READ_ATTACHMENT_PROJECT_OWNER,
    READ_COLLABORATION_HOME_PROJECTS,
    READ_ASSIGNMENT_VERSION,
    READ_TASK_PROJECT_ID,
    READ_RD_PURCHASE_TARGET_MILESTONE,
    READ_RD_PURCHASE_TARGET_WORK_LOG,
    READ_RD_PURCHASE_TARGET_WORK_DATE,
    READ_RD_PURCHASE_TARGET_ALLOCATION,
    READ_RD_PURCHASE_TARGET_COST_LINE,
    READ_RD_PURCHASE_TARGET_HANDOFF,
    READ_RD_PURCHASE_ASSIGNMENT_AUTHORITY,
    READ_RD_METRIC_ASSIGNMENT_AUTHORITY,
    READ_RD_TASK_SOURCE,
    READ_RD_NATIVE_SOURCE_IDENTITY,
];

/// Whether a kind is an allow-listed owner read (never a write command).
pub fn is_read(kind: &str) -> bool {
    read_statement(kind).is_some()
}

/// Resolve an owner read kind to its planned statement.
pub fn read_statement(kind: &str) -> Option<&'static NativeReadStatement> {
    READS.iter().find(|statement| statement.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Canonical owner form of the universal projection head retired from the
    /// TypeScript read tail. The TS renderer `selectProjectionFrom` must
    /// reproduce this exact prefix; this crate records the native literal.
    fn projection_from_sql(columns: &str, relation: &str) -> String {
        format!("SELECT {columns} FROM {relation}")
    }

    #[test]
    fn read_plans_are_read_only_and_bounded() {
        assert!(READS.len() >= 13);
        for read in READS {
            let kind = read.kind;
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT"), "{kind}");
            assert!(!upper.contains("INSERT"), "{kind}");
            assert!(!upper.contains("UPDATE "), "{kind}");
            assert!(!upper.contains("DELETE"), "{kind}");
            assert!(!upper.contains("FOR UPDATE"), "{kind}");
            assert!(!upper.contains("FOR SHARE"), "{kind}");
            assert!(!upper.contains("LOCK TABLE"), "{kind}");
            assert_eq!(read.sql.matches('?').count(), read.bind_count, "{kind}");
            assert!(is_read(kind));
        }
        assert!(!is_read("projects_stmt_1"));
        assert!(read_statement("not_a_native_read").is_none());
    }

    #[test]
    fn final_root_statements_match_retired_typescript_literals() {
        assert_eq!(
            read_statement(RD_FINAL_ROOT_MEMBERS).expect("members").sql,
            "SELECT \"project_id\",\"user_id\",\"added_by\",\"created_at\" FROM staff_project_members"
        );
        assert_eq!(
            read_statement(RD_FINAL_ROOT_PROJECTS).expect("projects").sql,
            "SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"title\",\"description\",\"owner_user_id\",\"version\",\"created_at\",\"updated_at\",\"lifecycle_status\" FROM staff_projects"
        );
    }

    #[test]
    fn retired_read_statements_match_literals_and_binds() {
        let cases = [
            (
                RD_TASK_ALERT_IMAGE,
                "SELECT jsonb_build_object('task',to_jsonb(t),'project',(SELECT to_jsonb(p) FROM staff_projects p WHERE p.id=t.project_id AND p.company_id=t.company_id),'delegations',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM staff_task_delegations d WHERE d.task_id=t.id AND d.company_id=t.company_id),'approval',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(i),'steps',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM approval_steps s WHERE s.instance_id=i.id)) ORDER BY i.id) FROM approval_instances i WHERE i.record_type='task' AND i.record_id=t.id AND i.company_id=t.company_id),'origin',(SELECT jsonb_agg(jsonb_build_object('origin',to_jsonb(o),'post',to_jsonb(p)) ORDER BY o.post_id) FROM social_task_origins o LEFT JOIN social_posts p ON p.id=o.post_id WHERE o.task_id=t.id))::text image FROM staff_tasks t WHERE t.id=? AND t.company_id=?",
                2usize,
            ),
            (
                RD_ALERT_RECIPIENT_ASSIGNMENTS,
                "SELECT id,version FROM assignments WHERE user_id=? AND company_id=? AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(user_id,company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(role,company_id,'records.read') ORDER BY id",
                2,
            ),
            (
                RD_PURCHASE_SOURCE,
                "SELECT p.id,p.company_id,p.branch_id,p.department_id,p.owner_user_id FROM staff_projects p\n WHERE p.id=? AND p.company_id=?\n AND (NOT ?::boolean OR p.owner_user_id=? OR EXISTS(SELECT 1 FROM staff_project_members m WHERE m.project_id=p.id AND m.user_id=?))",
                5,
            ),
            (
                RD_COMMAND_RECEIPT_OPERATION,
                "SELECT operation FROM command_receipts WHERE command_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?",
                3,
            ),
            (
                RD_PROJECT_MEMBER_ROWS,
                "SELECT user_id FROM staff_project_members WHERE project_id=? ORDER BY user_id",
                1,
            ),
            (
                RD_TASK_IMAGE,
                "SELECT (to_jsonb(t)-'updated_at')::text image FROM staff_tasks t WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_ATTACHMENT_PROJECT_DESCRIPTOR,
                "SELECT company_id,branch_id AS branch_id,department_id AS department_id,version AS version FROM staff_projects WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_ATTACHMENT_PROJECT_OWNER,
                "SELECT p.company_id,p.branch_id,p.department_id,p.version,p.lifecycle_status,\n      CASE WHEN iam_same_person(p.owner_user_id,?,p.company_id) THEN 1 ELSE 0 END is_owner\n      FROM staff_projects p WHERE p.id=? AND p.company_id=? AND\n      (iam_same_person(p.owner_user_id,?,p.company_id) OR EXISTS(SELECT 1 FROM staff_project_members m WHERE m.project_id=p.id AND m.user_id=?))",
                5,
            ),
            (
                RD_COLLABORATION_HOME_PROJECTS,
                "SELECT p.id,p.title FROM staff_projects p WHERE p.company_id=?\n      AND (p.owner_user_id=? OR EXISTS(SELECT 1 FROM staff_project_members m WHERE m.project_id=p.id AND m.user_id=?))\n      ORDER BY p.title,p.id LIMIT 100",
                3,
            ),
            (
                RD_ASSIGNMENT_VERSION,
                "SELECT version FROM assignments WHERE id=? AND user_id=? AND company_id=? AND role=?",
                4,
            ),
            (
                RD_TASK_PROJECT_ID,
                "SELECT project_id FROM staff_tasks WHERE id=? AND company_id=?",
                2,
            ),
        ];
        for (kind, literal, binds) in cases {
            let read = read_statement(kind).expect("read kind");
            assert_eq!(read.kind, kind);
            assert_eq!(read.sql, literal, "{kind}");
            assert_eq!(read.bind_count, binds, "{kind}");
            assert_eq!(read.sql.matches('?').count(), binds, "{kind}");
        }
    }

    #[test]
    fn purchase_and_identity_reads_match_retired_literals_and_binds() {
        let cases = [
            (
                RD_PURCHASE_TARGET_MILESTONE,
                "SELECT id,company_id,project_id FROM staff_project_milestones WHERE company_id=? AND id=?",
                2usize,
            ),
            (
                RD_PURCHASE_TARGET_WORK_LOG,
                "SELECT id,company_id,project_id,user_id FROM staff_project_work_logs WHERE company_id=? AND id=?",
                2,
            ),
            (
                RD_PURCHASE_TARGET_WORK_DATE,
                "SELECT id,company_id,project_id,user_id FROM staff_project_work_logs WHERE company_id=? AND project_id=? AND work_date=? AND iam_same_person(user_id,?,company_id)",
                4,
            ),
            (
                RD_PURCHASE_TARGET_ALLOCATION,
                "SELECT id,company_id,project_id,journal_line_id,created_by FROM staff_project_cost_allocations WHERE company_id=? AND id=?",
                2,
            ),
            (
                RD_PURCHASE_TARGET_COST_LINE,
                "SELECT id,company_id,project_id,journal_line_id,created_by FROM staff_project_cost_allocations WHERE company_id=? AND project_id=? AND journal_line_id=?",
                3,
            ),
            (
                RD_PURCHASE_TARGET_HANDOFF,
                "SELECT id,company_id,project_id,source_project_version,recipient_id,prepared_by FROM staff_project_handoffs WHERE company_id=? AND id=?",
                2,
            ),
        ];
        for (kind, literal, binds) in cases {
            let read = read_statement(kind).expect("read kind");
            assert_eq!(read.sql, literal, "{kind}");
            assert_eq!(read.bind_count, binds, "{kind}");
        }

        // The only SQL change in the authority pair is the permission literal
        // becoming the fourth positional bind; everything else is the exact
        // retired r23 render.
        let purchase = read_statement(RD_PURCHASE_ASSIGNMENT_AUTHORITY).expect("purchase authority");
        assert_eq!(purchase.bind_count, 7);
        assert!(purchase.sql.starts_with("SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=project_scope.company_id\n"));
        assert!(purchase.sql.contains("AND iam_role_allows(g.role,g.company_id,?)\n"));
        assert!(purchase.sql.ends_with("allowed FROM\n (SELECT ?::text company_id,?::text branch_id,?::text department_id) project_scope"));
        let metric = read_statement(RD_METRIC_ASSIGNMENT_AUTHORITY).expect("metric authority");
        assert_eq!(metric.bind_count, 7);
        assert!(metric.sql.contains("g.company_id=project_metric_scope.company_id\n"));
        assert!(metric.sql.ends_with("allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) project_metric_scope"));

        let task = read_statement(RD_TASK_SOURCE).expect("task source");
        assert_eq!(task.bind_count, 2);
        assert_eq!(
            task.sql,
            "SELECT id,company_id,branch_id,department_id,creator_user_id,assignee_user_id,project_id,template_id,schedule_id,state,version FROM staff_tasks WHERE id=? AND company_id=?"
        );

        let identity = read_statement(RD_NATIVE_SOURCE_IDENTITY).expect("native source identity");
        assert_eq!(identity.bind_count, 1);
        assert_eq!(identity.sql.len(), 729);
        assert!(identity.sql.starts_with("SELECT 1 FROM (SELECT id,id project_id,company_id,'project' kind,'projects.wbs' capability,NULL::text source_user_id FROM staff_projects\n"));
        assert!(identity.sql.ends_with(" WHERE id=?"));
    }

    #[test]
    fn final_root_family_matches_the_owner_projection_renderer() {
        let cases = [
            (
                RD_FINAL_ROOT_MEMBERS,
                projection_from_sql(
                    "\"project_id\",\"user_id\",\"added_by\",\"created_at\"",
                    "staff_project_members",
                ),
                SQL_FINAL_ROOT_MEMBERS,
            ),
            (
                RD_FINAL_ROOT_PROJECTS,
                projection_from_sql(
                    "\"id\",\"company_id\",\"branch_id\",\"department_id\",\"title\",\"description\",\"owner_user_id\",\"version\",\"created_at\",\"updated_at\",\"lifecycle_status\"",
                    "staff_projects",
                ),
                SQL_FINAL_ROOT_PROJECTS,
            ),
        ];
        for (kind, rendered, expected) in cases {
            assert_eq!(rendered, expected, "{kind}");
            assert_eq!(rendered.matches("SELECT ").count(), 1, "{kind}");
            let upper = rendered.to_ascii_uppercase();
            assert!(!upper.contains("INSERT"), "{kind}");
            assert!(!upper.contains("UPDATE "), "{kind}");
            assert!(!upper.contains("DELETE"), "{kind}");
            assert!(!upper.contains("FOR UPDATE"), "{kind}");
            assert!(!upper.contains("LOCK TABLE"), "{kind}");
        }
    }

    /// Canonical owner form of the bare projection head retired from the r28,
    /// r29, r41 and evaluation-source TypeScript helpers. The TS renderer
    /// `selectBodySql` must reproduce each exact prefix; this crate records it.
    fn select_body_sql(body: &str) -> String {
        format!("SELECT {body}")
    }

    #[test]
    fn bare_select_body_matches_retired_owner_literals() {
        let cases = [
            (
                "assignment viewer head",
                select_body_sql("g.id assignment_id,g.user_id,g.role,"),
                "SELECT g.id assignment_id,g.user_id,g.role,",
            ),
            (
                "ordered image aggregate head",
                select_body_sql("jsonb_agg(to_jsonb(d) ORDER BY d.id)"),
                "SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id)",
            ),
            (
                "clock projection head",
                select_body_sql("floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms"),
                "SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms",
            ),
            (
                "source identity columns",
                select_body_sql("id,project_id,company_id,"),
                "SELECT id,project_id,company_id,",
            ),
        ];
        for (name, rendered, expected) in cases {
            assert_eq!(rendered, expected, "{name}");
            assert_eq!(rendered.matches("SELECT ").count(), 1, "{name}");
            let upper = rendered.to_ascii_uppercase();
            assert!(!upper.contains("INSERT"), "{name}");
            assert!(!upper.contains("UPDATE "), "{name}");
            assert!(!upper.contains("DELETE"), "{name}");
            assert!(!upper.contains("FOR UPDATE"), "{name}");
            assert!(!upper.contains("LOCK TABLE"), "{name}");
        }
    }
}
