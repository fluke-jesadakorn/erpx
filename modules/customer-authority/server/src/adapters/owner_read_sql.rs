//! Owner-owned caller-unit read plans for Customer Authority. The SQL is the
//! native authority: it was copied from the retired TypeScript read literal
//! with the exact positional payloads. Statements are written with `$1..$n`
//! placeholders; the mounted customer-access `command-plan` route resolves the
//! allow-listed kind, converts them to the caller's `?` dialect and returns the
//! statement. The TypeScript caller prepares and executes it on its own
//! already-open unit. No SQL is accepted from the wire and no TypeScript
//! mirror remains for these reads.
//!
//! Reads carry no receipt/audit/outbox ledger: the caller executes them on the
//! same unit as the surrounding command, so they observe uncommitted effects.

/// A planned owner read. `kind` is the allow-listed discriminator, `sql` the
/// exact statement the retired owner literal bound, and `bind_count` the
/// positional argument count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

/// Native successor of the TypeScript `sales-review-counts` read. The owner
/// plans the literal; the caller binds `[companyId, companyId, companyId,
/// branchId, branchId, departmentId, departmentId]` on its open unit.
pub const RD_SALES_REVIEW_COUNTS: &str = "customer_authority_rd_sales_review_counts";

/// The closed commerce order projection is inlined verbatim from the owner
/// projection contract so the planned statement is byte-equal to the retired
/// TypeScript statement.
const SQL_RD_SALES_REVIEW_COUNTS: &str = concat!(
    "SELECT 'identity' kind,COUNT(*) count FROM customer_identity_changes WHERE company_id=$1 AND status='pending' ",
    "UNION ALL SELECT 'duplicates',COUNT(*) FROM customer_duplicate_reviews WHERE company_id=$2 AND status='pending' ",
    "UNION ALL SELECT 'access',COUNT(*) FROM customer_access_bindings b JOIN (",
    "SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",",
    "\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",",
    "\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",",
    "\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders",
    ") o ON o.id=b.order_id AND o.company_id=b.company_id ",
    "WHERE o.company_id=$3 AND ($4::text IS NULL OR o.branch_id=$5) AND ($6::text IS NULL OR o.department_id=$7) AND b.status='pending'",
);

const READ_SALES_REVIEW_COUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_SALES_REVIEW_COUNTS,
    sql: SQL_RD_SALES_REVIEW_COUNTS,
    bind_count: 7,
};

/// Native successor of the TypeScript `identity.ts` change-history read. The
/// owner plans the literal; the caller binds `[changeId]` on its open unit.
pub const RD_IDENTITY_CHANGE_HISTORY: &str = "customer_authority_rd_identity_change_history";

const SQL_RD_IDENTITY_CHANGE_HISTORY: &str =
    "SELECT * FROM customer_identity_change_events WHERE change_id=$1 ORDER BY version";

const READ_IDENTITY_CHANGE_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_IDENTITY_CHANGE_HISTORY,
    sql: SQL_RD_IDENTITY_CHANGE_HISTORY,
    bind_count: 1,
};

/// Native successor of the TypeScript `duplicates.ts` review-history read.
pub const RD_DUPLICATE_REVIEW_HISTORY: &str = "customer_authority_rd_duplicate_review_history";

const SQL_RD_DUPLICATE_REVIEW_HISTORY: &str =
    "SELECT * FROM customer_duplicate_events WHERE review_id=$1 ORDER BY version";

const READ_DUPLICATE_REVIEW_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_DUPLICATE_REVIEW_HISTORY,
    sql: SQL_RD_DUPLICATE_REVIEW_HISTORY,
    bind_count: 1,
};

/// Native successors of the TypeScript customer-access history reads. The
/// owner plans the literal; the caller binds `[bindingId]` on its open unit.
pub const RD_ACCESS_EVENTS: &str = "customer_authority_rd_access_events";
pub const RD_ACCESS_READS: &str = "customer_authority_rd_access_reads";

const SQL_RD_ACCESS_EVENTS: &str =
    "SELECT version,action,actor_id,reason,created_at FROM customer_access_events WHERE binding_id=$1 ORDER BY version";

const SQL_RD_ACCESS_READS: &str =
    "SELECT binding_version,user_id,read_at,projection_version FROM customer_access_reads WHERE binding_id=$1 ORDER BY read_at DESC LIMIT 100";

const READ_ACCESS_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCESS_EVENTS,
    sql: SQL_RD_ACCESS_EVENTS,
    bind_count: 1,
};

const READ_ACCESS_READS: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCESS_READS,
    sql: SQL_RD_ACCESS_READS,
    bind_count: 1,
};

/// Native successor of the TypeScript `access.ts` bound-identity existence
/// read. The owner plans the literal; the caller binds `[bindingId]` on its
/// open unit and treats any row as "an identity is already bound".
pub const RD_ACCESS_IDENTITIES: &str = "customer_authority_rd_access_identities";

const SQL_RD_ACCESS_IDENTITIES: &str =
    "SELECT 1 FROM customer_access_identities WHERE binding_id=$1";

const READ_ACCESS_IDENTITIES: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCESS_IDENTITIES,
    sql: SQL_RD_ACCESS_IDENTITIES,
    bind_count: 1,
};

/// Native successor of the TypeScript `executive-metric-projections.ts`
/// pending duplicate-review metric count. The owner plans the literal; the
/// caller binds `[companyId]` on its own unit and reuses the exact planned
/// statement for executive source drill-down. It is a distinct owner-local
/// count read, not the duplicate review-history event read.
pub const RD_DUPLICATE_REVIEWS_PENDING: &str = "customer_authority_rd_duplicate_reviews_pending";

const SQL_RD_DUPLICATE_REVIEWS_PENDING: &str =
    "SELECT 'Pending reviews' label,count(*)::text value FROM customer_duplicate_reviews WHERE company_id=$1 AND status='pending'";

const READ_DUPLICATE_REVIEWS_PENDING: NativeReadStatement = NativeReadStatement {
    kind: RD_DUPLICATE_REVIEWS_PENDING,
    sql: SQL_RD_DUPLICATE_REVIEWS_PENDING,
    bind_count: 1,
};

/// Native successors of the TypeScript `executive-metric-projections.ts`
/// identity-change-events breakdown. The owner plans the literal; the caller
/// binds `[companyId, from, to]` on its own unit and reuses the exact planned
/// statement for executive source drill-down. The month/default and action
/// breakdowns are distinct owner-local fixed statements; no TypeScript mirror
/// remains for either.
pub const RD_IDENTITY_CHANGE_EVENTS_MONTH: &str = "customer_authority_rd_identity_change_events_month";
pub const RD_IDENTITY_CHANGE_EVENTS_ACTION: &str = "customer_authority_rd_identity_change_events_action";

const SQL_RD_IDENTITY_CHANGE_EVENTS_MONTH: &str = concat!(
    "SELECT to_char(to_timestamp(e.created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') label,count(*)::text value ",
    "FROM customer_identity_change_events e JOIN customer_identity_changes c ON c.id=e.change_id ",
    "WHERE c.company_id=$1 AND e.created_at>=$2 AND e.created_at<$3 GROUP BY 1 ORDER BY 1",
);

const SQL_RD_IDENTITY_CHANGE_EVENTS_ACTION: &str = concat!(
    "SELECT e.action label,count(*)::text value ",
    "FROM customer_identity_change_events e JOIN customer_identity_changes c ON c.id=e.change_id ",
    "WHERE c.company_id=$1 AND e.created_at>=$2 AND e.created_at<$3 GROUP BY 1 ORDER BY 1",
);

const READ_IDENTITY_CHANGE_EVENTS_MONTH: NativeReadStatement = NativeReadStatement {
    kind: RD_IDENTITY_CHANGE_EVENTS_MONTH,
    sql: SQL_RD_IDENTITY_CHANGE_EVENTS_MONTH,
    bind_count: 3,
};

const READ_IDENTITY_CHANGE_EVENTS_ACTION: NativeReadStatement = NativeReadStatement {
    kind: RD_IDENTITY_CHANGE_EVENTS_ACTION,
    sql: SQL_RD_IDENTITY_CHANGE_EVENTS_ACTION,
    bind_count: 3,
};

/// Native successor of the TypeScript `access.ts` sources read: confirmed or
/// converted sales/quote orders joined to their customer party. The caller
/// binds `[companyId, branchId, branchId, departmentId, departmentId]` on its
/// own unit. Both closed owner-owned source projections are inlined verbatim.
pub const RD_ACCESS_SOURCES: &str = "customer_authority_rd_access_sources";

const SQL_RD_ACCESS_SOURCES: &str = concat!(
    "SELECT o.id,o.number,o.version,p.name FROM (",
    "SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",",
    "\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",",
    "\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",",
    "\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",",
    "\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders",
    ") o JOIN (",
    "SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",",
    "\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",",
    "\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",",
    "\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties",
    ") p ON p.id=o.party_id AND p.company_id=o.company_id ",
    "WHERE o.company_id=$1 AND ($2::text IS NULL OR o.branch_id=$3) ",
    "AND ($4::text IS NULL OR o.department_id=$5) ",
    "AND o.kind IN ('sales','quote') ",
    "AND o.state IN ('confirmed','converted','partially_fulfilled','fulfilled') ",
    "ORDER BY o.updated_at DESC LIMIT 250"
);

const READ_ACCESS_SOURCES: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCESS_SOURCES,
    sql: SQL_RD_ACCESS_SOURCES,
    bind_count: 5,
};

/// Closed commerce order projection reused verbatim by the portal reads. The
/// owner inlines it at plan time; no caller supplies a projection.
macro_rules! commerce_orders {
    () => {
        "SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders"
    };
}

/// Native successors of the TypeScript portal purchase witness. Staff reads
/// bind `[targetId, companyId, branchId, branchId, departmentId,
/// departmentId]`; external reads bind `[userId, email, targetId, companyId,
/// email]` and keep the approved, unexpired, identity-bound policy.
pub const RD_PORTAL_PURCHASE_WITNESS_STAFF: &str = "customer_authority_rd_portal_purchase_witness_staff";
pub const RD_PORTAL_PURCHASE_WITNESS_EXTERNAL: &str = "customer_authority_rd_portal_purchase_witness_external";

const SQL_RD_PORTAL_PURCHASE_WITNESS_STAFF: &str = concat!(
    "SELECT jsonb_build_array(to_jsonb(b)-'version'-'updated_at',o.id,o.company_id,o.branch_id,o.department_id,o.kind,o.party_id,o.version,o.state)::text ",
    " FROM customer_access_bindings b JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id AND o.party_id=b.customer_id AND o.kind IN ('sales','quote') ",
    " WHERE b.id=$1 AND b.company_id=$2 AND ($3::text IS NULL OR o.branch_id=$4) AND ($5::text IS NULL OR o.department_id=$6)",
);

const SQL_RD_PORTAL_PURCHASE_WITNESS_EXTERNAL: &str = concat!(
    "SELECT jsonb_build_array(to_jsonb(b)-'version'-'updated_at',o.id,o.company_id,o.branch_id,o.department_id,o.kind,o.party_id,o.version,o.state,i.binding_id,i.user_id,i.email,i.bound_at)::text ",
    " FROM customer_access_bindings b JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id AND o.party_id=b.customer_id AND o.kind IN ('sales','quote') AND o.state IN ('confirmed','converted','partially_fulfilled','fulfilled') ",
    " JOIN customer_access_identities i ON i.binding_id=b.id AND i.user_id=$1 AND i.email=$2 ",
    " WHERE b.id=$3 AND b.company_id=$4 AND b.status='approved' AND b.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND b.email=$5",
);

const READ_PORTAL_PURCHASE_WITNESS_STAFF: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_PURCHASE_WITNESS_STAFF,
    sql: SQL_RD_PORTAL_PURCHASE_WITNESS_STAFF,
    bind_count: 6,
};

const READ_PORTAL_PURCHASE_WITNESS_EXTERNAL: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_PURCHASE_WITNESS_EXTERNAL,
    sql: SQL_RD_PORTAL_PURCHASE_WITNESS_EXTERNAL,
    bind_count: 5,
};

/// Native successor of the TypeScript portal attachment source witness. The
/// caller binds `[bindingId, companyId]` and receives the closed binding/order/
/// identity image.
pub const RD_PORTAL_ATTACHMENT_WITNESS: &str = "customer_authority_rd_portal_attachment_witness";

const SQL_RD_PORTAL_ATTACHMENT_WITNESS: &str = concat!(
    "SELECT jsonb_build_object('binding',to_jsonb(b),'order',to_jsonb(o),\n",
    " 'identities',(SELECT jsonb_agg(to_jsonb(i) ORDER BY i.user_id) FROM customer_access_identities i WHERE i.binding_id=b.id))::text image\n",
    " FROM customer_access_bindings b JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id AND o.party_id=b.customer_id AND o.kind IN ('sales','quote')\n",
    " WHERE b.id=$1 AND b.company_id=$2",
);

const READ_PORTAL_ATTACHMENT_WITNESS: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_ATTACHMENT_WITNESS,
    sql: SQL_RD_PORTAL_ATTACHMENT_WITNESS,
    bind_count: 2,
};

/// Native successor of the TypeScript portal attachment staff authority read.
/// The caller binds `[assignmentId, userId, role, assignmentId, userId, role,
/// targetId, companyId]` and treats any truthy `allowed` as current staff
/// authority over the actual binding/order scope.
pub const RD_PORTAL_ATTACHMENT_STAFF_AUTHORITY: &str = "customer_authority_rd_portal_attachment_staff_authority";

const SQL_RD_PORTAL_ATTACHMENT_STAFF_AUTHORITY: &str = concat!(
    "SELECT (SELECT (EXISTS(SELECT 1 FROM assignments g WHERE g.id=$1 AND g.user_id=$2 AND g.role=$3 AND g.company_id=portal_file_staff.company_id\n",
    "    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n",
    "    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n",
    "    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n",
    "    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=portal_file_staff.branch_id OR g.scope_kind='department' AND g.scope_node_id=portal_file_staff.department_id)) OR EXISTS(SELECT 1 FROM assignments g WHERE g.id=$4 AND g.user_id=$5 AND g.role=$6 AND g.company_id=portal_file_staff.company_id\n",
    "    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n",
    "    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n",
    "    AND iam_role_allows(g.role,g.company_id,'support.read')\n",
    "    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=portal_file_staff.branch_id OR g.scope_kind='department' AND g.scope_node_id=portal_file_staff.department_id))) FROM (SELECT o.company_id,o.branch_id,o.department_id FROM customer_access_bindings b JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id WHERE b.id=$7 AND b.company_id=$8) portal_file_staff) allowed",
);

const READ_PORTAL_ATTACHMENT_STAFF_AUTHORITY: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_ATTACHMENT_STAFF_AUTHORITY,
    sql: SQL_RD_PORTAL_ATTACHMENT_STAFF_AUTHORITY,
    bind_count: 8,
};

/// Native successor of the TypeScript portal purchase source. The caller binds
/// `[bindingId, companyId, branchId, branchId, departmentId, departmentId]`.
pub const RD_PORTAL_PURCHASE_SOURCE: &str = "customer_authority_rd_portal_purchase_source";

const SQL_RD_PORTAL_PURCHASE_SOURCE: &str = concat!(
    "SELECT b.id,b.company_id,o.branch_id,o.department_id,b.created_by,b.version,o.state source_state,\n",
    "  jsonb_build_array(b.id,b.company_id,b.order_id,b.customer_id,b.email,o.id,o.company_id,o.branch_id,o.department_id,o.kind,o.party_id,o.state)::text identity,\n",
    "  jsonb_build_array(to_jsonb(b),o.id,o.company_id,o.branch_id,o.department_id,o.kind,o.party_id,o.state)::text image\n",
    " FROM customer_access_bindings b JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id AND o.party_id=b.customer_id AND o.kind IN ('quote','sales') WHERE b.id=$1 AND b.company_id=$2 AND ($3::text IS NULL OR o.branch_id=$4) AND ($5::text IS NULL OR o.department_id=$6)",
);

const READ_PORTAL_PURCHASE_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_PURCHASE_SOURCE,
    sql: SQL_RD_PORTAL_PURCHASE_SOURCE,
    bind_count: 6,
};

/// Native successor of the TypeScript portal access binding scope. The caller
/// binds `[userId, email, bindingId, email, now]` and separately proves the
/// portal purchase entitlement through `CA_RD_PORTAL_PURCHASE_*`.
pub const RD_PORTAL_BINDING_SCOPE: &str = "customer_authority_rd_portal_binding_scope";

const SQL_RD_PORTAL_BINDING_SCOPE: &str = concat!(
    "SELECT b.id,b.company_id,o.branch_id,o.department_id,b.version\n",
    "    FROM customer_access_bindings b\n",
    "    JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id AND o.party_id=b.customer_id\n",
    "    JOIN customer_access_identities i ON i.binding_id=b.id AND i.user_id=$1 AND i.email=$2\n",
    "    WHERE b.id=$3 AND b.email=$4 AND b.status='approved' AND b.expires_at>$5\n",
    "      AND o.kind IN ('sales','quote') AND o.state IN ('confirmed','converted','partially_fulfilled','fulfilled')",
);

const READ_PORTAL_BINDING_SCOPE: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_BINDING_SCOPE,
    sql: SQL_RD_PORTAL_BINDING_SCOPE,
    bind_count: 5,
};

/// Native successors of the TypeScript portal attachment binding facts. Staff
/// bind `[bindingId, companyId]`; external bind `[userId, email, bindingId,
/// companyId, now]`. The purchase entitlement is a separate fixed read.
pub const RD_PORTAL_BINDING_FACTS_STAFF: &str = "customer_authority_rd_portal_binding_facts_staff";
pub const RD_PORTAL_BINDING_FACTS_EXTERNAL: &str = "customer_authority_rd_portal_binding_facts_external";

const SQL_RD_PORTAL_BINDING_FACTS_STAFF: &str = concat!(
    "SELECT b.company_id,o.branch_id,o.department_id,b.version\n",
    "    FROM customer_access_bindings b\n",
    "    JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id AND o.party_id=b.customer_id\n",
    "    WHERE b.id=$1 AND b.company_id=$2\n",
    "      AND o.kind IN ('sales','quote')",
);

const SQL_RD_PORTAL_BINDING_FACTS_EXTERNAL: &str = concat!(
    "SELECT b.company_id,o.branch_id,o.department_id,b.version\n",
    "    FROM customer_access_bindings b\n",
    "    JOIN (", commerce_orders!(), ") o ON o.id=b.order_id AND o.company_id=b.company_id AND o.party_id=b.customer_id\n",
    "    JOIN customer_access_identities i ON i.binding_id=b.id AND i.user_id=$1 AND i.email=$2\n",
    "    WHERE b.id=$3 AND b.company_id=$4 AND b.status='approved' AND b.expires_at>$5\n",
    "      AND o.kind IN ('sales','quote') AND o.state IN ('confirmed','converted','partially_fulfilled','fulfilled')",
);

const READ_PORTAL_BINDING_FACTS_STAFF: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_BINDING_FACTS_STAFF,
    sql: SQL_RD_PORTAL_BINDING_FACTS_STAFF,
    bind_count: 2,
};

const READ_PORTAL_BINDING_FACTS_EXTERNAL: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_BINDING_FACTS_EXTERNAL,
    sql: SQL_RD_PORTAL_BINDING_FACTS_EXTERNAL,
    bind_count: 5,
};

/// Native successor of the shared portal binding-identity current probe. The
/// caller binds `[bindingId, companyId, userId, email, email]`.
pub const RD_PORTAL_IDENTITY_CURRENT: &str = "customer_authority_rd_portal_identity_current";

const SQL_RD_PORTAL_IDENTITY_CURRENT: &str = "SELECT 1 FROM customer_access_bindings binding JOIN customer_access_identities identity ON identity.binding_id=binding.id WHERE binding.id=$1 AND binding.company_id=$2 AND binding.status='approved' AND binding.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND identity.user_id=$3 AND identity.email=$4 AND binding.email=$5";

const READ_PORTAL_IDENTITY_CURRENT: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_IDENTITY_CURRENT,
    sql: SQL_RD_PORTAL_IDENTITY_CURRENT,
    bind_count: 5,
};

/// Fixed portal purchase entitlements. The owner plans the exact capability
/// predicate per purpose; callers bind `[companyId]` on their open unit. The
/// scheduled release gate stays a separate owner read so environment release
/// policy is never copied into the native SQL.
pub const RD_PORTAL_PURCHASE_HISTORY: &str = "customer_authority_rd_portal_purchase_history";
pub const RD_PORTAL_PURCHASE_SETTLE_EXISTING: &str = "customer_authority_rd_portal_purchase_settle_existing";
pub const RD_PORTAL_PURCHASE_NEW_WORK: &str = "customer_authority_rd_portal_purchase_new_work";

macro_rules! portal_purchase_head {
    () => {
        "SELECT EXISTS(WITH portal_purchase_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms),portal_purchase_scope AS MATERIALIZED(SELECT $1::text company_id) SELECT 1 FROM portal_purchase_clock,portal_purchase_scope WHERE "
    };
}

const SQL_PORTAL_PURCHASE_HISTORY: &str = concat!(
    portal_purchase_head!(),
    "((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=portal_purchase_scope.company_id AND starts_at<=portal_purchase_clock.now_ms AND state<>'inactive'\n",
    "      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=portal_purchase_scope.company_id AND retained_at<=portal_purchase_clock.now_ms\n",
    "        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales-portal' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=portal_purchase_scope.company_id AND starts_at<=portal_purchase_clock.now_ms AND state<>'inactive'\n",
    "      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=portal_purchase_scope.company_id AND retained_at<=portal_purchase_clock.now_ms\n",
    "        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='sales' AND parent.package_version IN (1)))) allowed",
);

const SQL_PORTAL_PURCHASE_SETTLE_EXISTING: &str = concat!(
    portal_purchase_head!(),
    "((EXISTS(SELECT 1 FROM company_package_grants purchase WHERE purchase.company_id=portal_purchase_scope.company_id AND purchase.package_id='sales-portal' AND purchase.package_version=1 AND purchase.starts_at<=portal_purchase_clock.now_ms AND purchase.state<>'inactive') AND EXISTS(SELECT 1 FROM company_package_grants parent WHERE parent.company_id=portal_purchase_scope.company_id AND parent.package_id='sales' AND parent.package_version IN (1) AND parent.starts_at<=portal_purchase_clock.now_ms AND parent.state<>'inactive'))) allowed",
);

const SQL_PORTAL_PURCHASE_NEW_WORK: &str = concat!(
    portal_purchase_head!(),
    "((EXISTS(SELECT 1 FROM company_package_grants purchase WHERE purchase.company_id=portal_purchase_scope.company_id AND purchase.package_id='sales-portal' AND purchase.package_version=1 AND purchase.starts_at<=portal_purchase_clock.now_ms AND purchase.state='active' AND (purchase.ends_at IS NULL OR purchase.ends_at>portal_purchase_clock.now_ms)) AND EXISTS(SELECT 1 FROM company_package_grants parent WHERE parent.company_id=portal_purchase_scope.company_id AND parent.package_id='sales' AND parent.package_version IN (1) AND parent.starts_at<=portal_purchase_clock.now_ms AND parent.state='active' AND (parent.ends_at IS NULL OR parent.ends_at>portal_purchase_clock.now_ms)))) allowed",
);

const READ_PORTAL_PURCHASE_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_PURCHASE_HISTORY,
    sql: SQL_PORTAL_PURCHASE_HISTORY,
    bind_count: 1,
};

const READ_PORTAL_PURCHASE_SETTLE_EXISTING: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_PURCHASE_SETTLE_EXISTING,
    sql: SQL_PORTAL_PURCHASE_SETTLE_EXISTING,
    bind_count: 1,
};

const READ_PORTAL_PURCHASE_NEW_WORK: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_PURCHASE_NEW_WORK,
    sql: SQL_PORTAL_PURCHASE_NEW_WORK,
    bind_count: 1,
};

/// Native successor of the TypeScript Files-link withdraw scope. The caller
/// binds `[linkId, companyId, targetType]`.
pub const RD_PORTAL_WITHDRAW_LINK: &str = "customer_authority_rd_portal_withdraw_link";

const SQL_RD_PORTAL_WITHDRAW_LINK: &str =
    "SELECT s.id set_id,s.company_id,s.target_id binding_id FROM attachment_links l JOIN attachment_sets s ON s.id=l.set_id WHERE l.id=$1 AND s.company_id=$2 AND s.target_type=$3";

const READ_PORTAL_WITHDRAW_LINK: NativeReadStatement = NativeReadStatement {
    kind: RD_PORTAL_WITHDRAW_LINK,
    sql: SQL_RD_PORTAL_WITHDRAW_LINK,
    bind_count: 3,
};

/// Convert owner `$n` placeholders to the caller's `?` dialect. Repeated
/// placeholders expand into one value per occurrence so the caller binds the
/// exact positional payload. Any out-of-range or malformed index is rejected.
pub fn question_placeholders(
    statement: &str,
    values: &[serde_json::Value],
) -> Option<(String, Vec<serde_json::Value>)> {
    // Portal read plans already use the caller's `?` dialect; their positional
    // values pass through unchanged.
    if !statement.contains('$') {
        return Some((statement.to_owned(), values.to_vec()));
    }
    let mut sql = String::with_capacity(statement.len());
    let mut expanded = Vec::new();
    let mut chars = statement.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '$' {
            sql.push(ch);
            continue;
        }
        let mut digits = String::new();
        while let Some(next) = chars.peek().copied() {
            if next.is_ascii_digit() {
                digits.push(next);
                chars.next();
            } else {
                break;
            }
        }
        let index: usize = digits.parse().ok()?;
        if index == 0 || index > values.len() {
            return None;
        }
        sql.push('?');
        expanded.push(values[index - 1].clone());
    }
    Some((sql, expanded))
}

const READS: &[NativeReadStatement] = &[
    READ_SALES_REVIEW_COUNTS,
    READ_IDENTITY_CHANGE_HISTORY,
    READ_DUPLICATE_REVIEW_HISTORY,
    READ_ACCESS_EVENTS,
    READ_ACCESS_READS,
    READ_ACCESS_IDENTITIES,
    READ_DUPLICATE_REVIEWS_PENDING,
    READ_IDENTITY_CHANGE_EVENTS_MONTH,
    READ_IDENTITY_CHANGE_EVENTS_ACTION,
    READ_ACCESS_SOURCES,
    READ_PORTAL_PURCHASE_WITNESS_STAFF,
    READ_PORTAL_PURCHASE_WITNESS_EXTERNAL,
    READ_PORTAL_ATTACHMENT_WITNESS,
    READ_PORTAL_ATTACHMENT_STAFF_AUTHORITY,
    READ_PORTAL_PURCHASE_SOURCE,
    READ_PORTAL_BINDING_SCOPE,
    READ_PORTAL_BINDING_FACTS_STAFF,
    READ_PORTAL_BINDING_FACTS_EXTERNAL,
    READ_PORTAL_IDENTITY_CURRENT,
    READ_PORTAL_PURCHASE_HISTORY,
    READ_PORTAL_PURCHASE_SETTLE_EXISTING,
    READ_PORTAL_PURCHASE_NEW_WORK,
    READ_PORTAL_WITHDRAW_LINK,
];

/// Resolve an owner read kind. `None` for every unregistered discriminator.
pub fn read_statement(kind: &str) -> Option<&'static NativeReadStatement> {
    READS.iter().find(|read| read.kind == kind)
}

/// Whether a discriminator is an owner read kind (never a write kind).
pub fn is_read(kind: &str) -> bool {
    read_statement(kind).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sales_review_counts_is_a_fixed_select_with_exact_binds() {
        let read = read_statement(RD_SALES_REVIEW_COUNTS).expect("read kind");
        assert!(is_read(RD_SALES_REVIEW_COUNTS));
        assert_eq!(read.bind_count, 7);
        assert_eq!(read.sql.matches('$').count(), 7);
        assert!(read.sql.starts_with("SELECT 'identity' kind,COUNT(*) count"));
        assert!(read.sql.contains("customer_duplicate_reviews"));
        assert!(read.sql.contains("customer_access_bindings"));
        assert!(read.sql.contains("commerce_orders"));
        assert!(!read.sql.to_uppercase().contains("INSERT INTO"));
        assert!(!read.sql.to_uppercase().contains("DELETE FROM"));
        assert!(!read.sql.to_uppercase().contains("UPDATE "));
    }

    #[test]
    fn history_reads_are_fixed_selects_with_exact_binds() {
        for (kind, table) in [
            (RD_IDENTITY_CHANGE_HISTORY, "customer_identity_change_events"),
            (RD_DUPLICATE_REVIEW_HISTORY, "customer_duplicate_events"),
        ] {
            let read = read_statement(kind).expect("read kind");
            assert!(is_read(kind));
            assert_eq!(read.bind_count, 1);
            assert_eq!(read.sql.matches('$').count(), 1);
            assert!(read.sql.starts_with("SELECT *"));
            assert!(read.sql.contains(table));
            assert!(read.sql.contains("ORDER BY version"));
            assert!(!read.sql.to_uppercase().contains("INSERT INTO"));
            assert!(!read.sql.to_uppercase().contains("DELETE FROM"));
            assert!(!read.sql.to_uppercase().contains("UPDATE "));
        }
    }

    #[test]
    fn access_history_reads_are_fixed_selects_with_exact_binds() {
        for (kind, table) in [
            (RD_ACCESS_EVENTS, "customer_access_events"),
            (RD_ACCESS_READS, "customer_access_reads"),
        ] {
            let read = read_statement(kind).expect("read kind");
            assert!(is_read(kind));
            assert_eq!(read.bind_count, 1);
            assert_eq!(read.sql.matches('$').count(), 1);
            assert!(read.sql.starts_with("SELECT"));
            assert!(read.sql.contains(table));
            assert!(read.sql.contains("binding_id=$1"));
            assert!(!read.sql.to_uppercase().contains("INSERT INTO"));
            assert!(!read.sql.to_uppercase().contains("DELETE FROM"));
            assert!(!read.sql.to_uppercase().contains("UPDATE "));
        }
    }

    #[test]
    fn access_identity_read_is_a_fixed_select_with_exact_binds() {
        let read = read_statement(RD_ACCESS_IDENTITIES).expect("read kind");
        assert!(is_read(RD_ACCESS_IDENTITIES));
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('$').count(), 1);
        assert!(read.sql.starts_with("SELECT 1 FROM customer_access_identities"));
        assert!(read.sql.contains("binding_id=$1"));
        assert!(!read.sql.to_uppercase().contains("INSERT INTO"));
        assert!(!read.sql.to_uppercase().contains("DELETE FROM"));
        assert!(!read.sql.to_uppercase().contains("UPDATE "));
    }

    #[test]
    fn duplicate_reviews_pending_is_a_fixed_select_with_exact_binds() {
        let read = read_statement(RD_DUPLICATE_REVIEWS_PENDING).expect("read kind");
        assert!(is_read(RD_DUPLICATE_REVIEWS_PENDING));
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('$').count(), 1);
        assert_eq!(
            read.sql,
            "SELECT 'Pending reviews' label,count(*)::text value FROM customer_duplicate_reviews WHERE company_id=$1 AND status='pending'"
        );
        assert!(read.sql.contains("count(*)::text value"));
        assert!(read.sql.contains("company_id=$1"));
        assert!(read.sql.contains("status='pending'"));
        assert!(!read.sql.to_uppercase().contains("INSERT INTO"));
        assert!(!read.sql.to_uppercase().contains("DELETE FROM"));
        assert!(!read.sql.to_uppercase().contains("UPDATE "));
    }

    #[test]
    fn identity_change_events_breakdowns_are_fixed_selects_with_exact_binds() {
        for (kind, label) in [
            (RD_IDENTITY_CHANGE_EVENTS_MONTH, "to_char(to_timestamp(e.created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') label"),
            (RD_IDENTITY_CHANGE_EVENTS_ACTION, "e.action label"),
        ] {
            let read = read_statement(kind).expect("read kind");
            assert!(is_read(kind));
            assert_eq!(read.bind_count, 3);
            assert_eq!(read.sql.matches('$').count(), 3);
            assert!(read.sql.starts_with(&format!("SELECT {label},count(*)::text value")));
            assert!(read.sql.contains("FROM customer_identity_change_events e JOIN customer_identity_changes c ON c.id=e.change_id"));
            assert!(read.sql.contains("WHERE c.company_id=$1 AND e.created_at>=$2 AND e.created_at<$3"));
            assert!(read.sql.ends_with("GROUP BY 1 ORDER BY 1"));
            assert!(!read.sql.to_uppercase().contains("INSERT INTO"));
            assert!(!read.sql.to_uppercase().contains("DELETE FROM"));
            assert!(!read.sql.to_uppercase().contains("UPDATE "));
        }
    }

    #[test]
    fn access_sources_is_a_fixed_select_with_exact_binds() {
        let read = read_statement(RD_ACCESS_SOURCES).expect("read kind");
        assert!(is_read(RD_ACCESS_SOURCES));
        assert_eq!(read.bind_count, 5);
        assert_eq!(read.sql.matches('$').count(), 5);
        assert!(read.sql.starts_with("SELECT o.id,o.number,o.version,p.name FROM ("));
        assert!(read.sql.contains(" FROM commerce_orders) o JOIN ("));
        assert!(read.sql.contains(" FROM finance_parties) p ON p.id=o.party_id"));
        assert!(read.sql.contains("AND o.kind IN ('sales','quote')"));
        assert!(read.sql.contains("AND o.state IN ('confirmed','converted','partially_fulfilled','fulfilled')"));
        assert!(read.sql.ends_with("ORDER BY o.updated_at DESC LIMIT 250"));
        for banned in ["INSERT", "DELETE", "UPDATE ", "LOCK TABLE", "FOR UPDATE", "pg_advisory"] {
            assert!(!read.sql.contains(banned), "contains {banned}");
        }
    }

    #[test]
    fn unregistered_kinds_are_rejected() {
        assert!(read_statement("unknown_read_kind").is_none());
        assert!(!is_read("portal_access_audit"));
    }

    #[test]
    fn every_read_uses_native_numbered_placeholders() {
        for read in READS {
            assert!(
                read.sql.matches('$').count() == read.bind_count,
                "{} placeholder count",
                read.kind
            );
            assert!(!read.sql.contains('?'), "{} must use $n", read.kind);
            for banned in ["INSERT", "DELETE", "UPDATE ", "LOCK TABLE", "pg_advisory"] {
                assert!(!read.sql.contains(banned), "{} contains {banned}", read.kind);
            }
        }
    }

    #[test]
    fn portal_reads_are_fixed_selects_with_exact_binds() {
        for (kind, binds) in [
            (RD_PORTAL_PURCHASE_WITNESS_STAFF, 6),
            (RD_PORTAL_PURCHASE_WITNESS_EXTERNAL, 5),
            (RD_PORTAL_ATTACHMENT_WITNESS, 2),
            (RD_PORTAL_ATTACHMENT_STAFF_AUTHORITY, 8),
            (RD_PORTAL_PURCHASE_SOURCE, 6),
            (RD_PORTAL_BINDING_SCOPE, 5),
            (RD_PORTAL_BINDING_FACTS_STAFF, 2),
            (RD_PORTAL_BINDING_FACTS_EXTERNAL, 5),
            (RD_PORTAL_IDENTITY_CURRENT, 5),
            (RD_PORTAL_PURCHASE_HISTORY, 1),
            (RD_PORTAL_PURCHASE_SETTLE_EXISTING, 1),
            (RD_PORTAL_PURCHASE_NEW_WORK, 1),
            (RD_PORTAL_WITHDRAW_LINK, 3),
        ] {
            let read = read_statement(kind).expect("read kind");
            assert!(is_read(kind));
            assert_eq!(read.bind_count, binds, "{kind}");
            assert!(read.sql.starts_with("SELECT "), "{kind}");
        }
        let purchase = read_statement(RD_PORTAL_PURCHASE_HISTORY).expect("purchase");
        assert!(purchase.sql.contains("sales-portal"));
        assert!(purchase.sql.contains("portal_purchase_scope.company_id"));
        assert!(purchase.sql.contains("portal_purchase_clock.now_ms"));
        assert!(purchase.sql.ends_with(") allowed"));
    }

    #[test]
    fn numbered_placeholders_convert_to_the_caller_dialect() {
        let values = vec![
            serde_json::json!("a"),
            serde_json::json!("b"),
            serde_json::json!("c"),
        ];
        let (sql, expanded) = question_placeholders("SELECT $1,$2,$3,$1", &values).expect("plan");
        assert_eq!(sql, "SELECT ?,?,?,?");
        assert_eq!(expanded.len(), 4);
        assert_eq!(expanded[3], serde_json::json!("a"));
        let (plain, same) = question_placeholders("SELECT ?", &values[..1]).expect("plain");
        assert_eq!(plain, "SELECT ?");
        assert_eq!(same.len(), 1);
        assert!(question_placeholders("SELECT $4", &values).is_none());
        assert!(question_placeholders("SELECT $0", &values).is_none());
        assert!(question_placeholders("SELECT $", &values).is_none());
    }
}
