//! Owner-owned caller-unit read plans for Operations. Generated from the
//! retired TypeScript SELECT literal with its exact positional payload; the
//! axum `command-plan` route resolves the kind here and returns the statement
//! for the caller to prepare and execute on its own already-open unit.
//!
//! Reads carry no receipt/audit/outbox ledger: the caller runs them on the same
//! unit as the surrounding work, so they observe uncommitted effects. No SQL is
//! ever accepted from the wire and no TypeScript SQL remains for these kinds.

/// A planned owner read. `kind` is the allow-listed discriminator, `sql` the
/// exact statement the retired owner literal bound, `bind_count` the positional
/// argument count and `scope` the routing scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
    pub scope: &'static str,
}

/// Native successor of the TypeScript `app-upload-task-source` read. The owner
/// plans this literal; the caller executes it on its open unit with the same
/// `[id, company_id]` bind.
pub const RD_APP_UPLOAD_TASK_STATE: &str = "operations_rd_app_upload_task_state";
const SQL_APP_UPLOAD_TASK_STATE: &str =
    "SELECT state FROM staff_tasks WHERE id=? AND company_id=?";
const READ_APP_UPLOAD_TASK_STATE: NativeReadStatement = NativeReadStatement {
    kind: RD_APP_UPLOAD_TASK_STATE,
    sql: SQL_APP_UPLOAD_TASK_STATE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `workflow-flow-routing-facts` read. The
/// owner plans this literal; the caller executes it on its open unit with the
/// same `[company_id, id]` bind. `id` may be a string, number or null exactly as
/// the retired owner literal bound it.
pub const RD_FLOW_DEFINITIONS_DELEGATION: &str = "operations_rd_flow_definitions_delegation";
const SQL_FLOW_DEFINITIONS_DELEGATION: &str = "SELECT delegate_user_id FROM staff_task_delegations WHERE company_id=? AND task_id=? AND status='active' AND starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint ORDER BY created_at DESC,id DESC LIMIT 1";
const READ_FLOW_DEFINITIONS_DELEGATION: NativeReadStatement = NativeReadStatement {
    kind: RD_FLOW_DEFINITIONS_DELEGATION,
    sql: SQL_FLOW_DEFINITIONS_DELEGATION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript beta-management `taskCompany` read. The
/// owner plans this literal; the caller executes it on its open unit with the
/// same `[id]` bind.
pub const RD_BETA_MANAGEMENT_TASK_COMPANY: &str = "operations_rd_beta_management_task_company";
const SQL_BETA_MANAGEMENT_TASK_COMPANY: &str =
    "SELECT company_id FROM staff_tasks WHERE id=?";
const READ_BETA_MANAGEMENT_TASK_COMPANY: NativeReadStatement = NativeReadStatement {
    kind: RD_BETA_MANAGEMENT_TASK_COMPANY,
    sql: SQL_BETA_MANAGEMENT_TASK_COMPANY,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript beta-management `taskFileOwner` fragment.
/// Unlike the other owner reads this statement is a correlated `EXISTS(...)`
/// predicate, not a standalone query: the owner plans the exact fragment and
/// the trusted caller embeds the returned SQL text in its own attachment query.
/// The `?` is bound by that caller, so the plan route carries no values for
/// this kind (`bind_count: 0`).
pub const RD_BETA_MANAGEMENT_TASK_FILE_OWNER: &str = "operations_rd_beta_management_task_file_owner";
const SQL_BETA_MANAGEMENT_TASK_FILE_OWNER: &str =
    "EXISTS(SELECT 1 FROM staff_tasks t WHERE t.id=a.owner_id AND t.company_id=?)";
const READ_BETA_MANAGEMENT_TASK_FILE_OWNER: NativeReadStatement = NativeReadStatement {
    kind: RD_BETA_MANAGEMENT_TASK_FILE_OWNER,
    sql: SQL_BETA_MANAGEMENT_TASK_FILE_OWNER,
    bind_count: 0,
    scope: "holding",
};

/// Native successor of the duplicated TypeScript routine-template-schedules
/// read. Both owners previously bound the same literal on their own unit; the
/// owner plans it once here and each caller executes it on its open unit with
/// the same `[template_id, company_id]` bind.
pub const RD_ROUTINE_TEMPLATE_SCHEDULES: &str = "operations_rd_routine_template_schedules";
const SQL_ROUTINE_TEMPLATE_SCHEDULES: &str =
    "SELECT * FROM routine_schedules WHERE template_id=? AND company_id=? ORDER BY created_at";
const READ_ROUTINE_TEMPLATE_SCHEDULES: NativeReadStatement = NativeReadStatement {
    kind: RD_ROUTINE_TEMPLATE_SCHEDULES,
    sql: SQL_ROUTINE_TEMPLATE_SCHEDULES,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `field-command-owner` exception routing
/// read. The owner plans this literal; the caller executes it on its open unit
/// with the same `[id, company_id]` bind.
pub const RD_FIELD_EXCEPTION: &str = "operations_rd_field_exception";
const SQL_FIELD_EXCEPTION: &str =
    "SELECT source_kind FROM operations_exceptions WHERE id=? AND company_id=?";
const READ_FIELD_EXCEPTION: NativeReadStatement = NativeReadStatement {
    kind: RD_FIELD_EXCEPTION,
    sql: SQL_FIELD_EXCEPTION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `field-command-owner` policy routing
/// read. The owner plans this literal; the caller executes it on its open unit
/// with the same `[id, company_id]` bind.
pub const RD_FIELD_POLICY: &str = "operations_rd_field_policy";
const SQL_FIELD_POLICY: &str =
    "SELECT source_kinds_json FROM operations_queue_policies WHERE id=? AND company_id=?";
const READ_FIELD_POLICY: NativeReadStatement = NativeReadStatement {
    kind: RD_FIELD_POLICY,
    sql: SQL_FIELD_POLICY,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `legacy-routine-access` templates read.
/// The owner plans this literal; the caller executes it on its open unit with
/// the same `[company_id, creator_user_id, is_owner]` bind.
pub const RD_LEGACY_ROUTINE_TEMPLATES: &str = "operations_rd_legacy_routine_templates";
const SQL_LEGACY_ROUTINE_TEMPLATES: &str =
    "SELECT t.* FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NULL AND (t.published=1 OR t.creator_user_id=? OR ?=1) ORDER BY t.id";
const READ_LEGACY_ROUTINE_TEMPLATES: NativeReadStatement = NativeReadStatement {
    kind: RD_LEGACY_ROUTINE_TEMPLATES,
    sql: SQL_LEGACY_ROUTINE_TEMPLATES,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the TypeScript `operations-exceptions` workspace queue
/// policies read. The owner plans this literal; the caller executes it on its
/// open unit with the same `[company_id]` bind. Field-only policies are excluded.
pub const RD_OPERATIONS_QUEUE_POLICIES: &str = "operations_rd_operations_queue_policies";
const SQL_OPERATIONS_QUEUE_POLICIES: &str =
    "SELECT * FROM operations_queue_policies WHERE company_id=? AND NOT (jsonb_typeof(source_kinds_json::jsonb)='array' AND source_kinds_json::jsonb<>'[]'::jsonb AND source_kinds_json::jsonb <@ '\"field_service_order\"'::jsonb) ORDER BY area,revision DESC";
const READ_OPERATIONS_QUEUE_POLICIES: NativeReadStatement = NativeReadStatement {
    kind: RD_OPERATIONS_QUEUE_POLICIES,
    sql: SQL_OPERATIONS_QUEUE_POLICIES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `operations-exceptions` detail events
/// read. The owner plans this literal; the caller executes it on its open unit
/// with the same `[exception_id]` bind.
pub const RD_OPERATIONS_EXCEPTION_EVENTS: &str = "operations_rd_operations_exception_events";
const SQL_OPERATIONS_EXCEPTION_EVENTS: &str =
    "SELECT * FROM operations_exception_events WHERE exception_id=? ORDER BY version";
const READ_OPERATIONS_EXCEPTION_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_OPERATIONS_EXCEPTION_EVENTS,
    sql: SQL_OPERATIONS_EXCEPTION_EVENTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `record-purchases` fixed task-source
/// read. The owner plans this literal; the caller executes it on its open unit
/// with the same `[id, company_id]` bind and takes the first row.
pub const RD_RECORD_TASK_PROJECT: &str = "operations_rd_record_task_project";
const SQL_RECORD_TASK_PROJECT: &str =
    "SELECT project_id FROM staff_tasks WHERE id=? AND company_id=?";
const READ_RECORD_TASK_PROJECT: NativeReadStatement = NativeReadStatement {
    kind: RD_RECORD_TASK_PROJECT,
    sql: SQL_RECORD_TASK_PROJECT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `work-task-purchases` fixed task-source
/// read. The owner plans this literal; the caller executes it on its open unit
/// with the same `[id, company_id]` bind and takes the first row.
pub const RD_WORK_TASK_SOURCE: &str = "operations_rd_work_task_source";
const SQL_WORK_TASK_SOURCE: &str =
    "SELECT id,company_id,branch_id,department_id,creator_user_id,assignee_user_id,project_id,template_id,schedule_id,state,version FROM staff_tasks WHERE id=? AND company_id=?";
const READ_WORK_TASK_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORK_TASK_SOURCE,
    sql: SQL_WORK_TASK_SOURCE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `task-attachment-purchases` assignee
/// identity read. The owner plans this literal; the caller executes it on its
/// open unit with the same `[assignee_user_id, user_id, company_id]` bind and
/// reads the `assigned` column exactly as the retired `.first('assigned')` did.
pub const RD_TASK_ATTACHMENT_ASSIGNEE: &str = "operations_rd_task_attachment_assignee";
const SQL_TASK_ATTACHMENT_ASSIGNEE: &str = "SELECT iam_same_person(?,?,?) assigned";
const READ_TASK_ATTACHMENT_ASSIGNEE: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_ATTACHMENT_ASSIGNEE,
    sql: SQL_TASK_ATTACHMENT_ASSIGNEE,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the TypeScript `work-task-alert-purchases` source read.
/// The owner plans this literal; the caller executes it on its open unit with
/// the same `[now, now, id, company_id]` bind and takes the first row exactly
/// as the retired `.first()` did. Both tables are owner-local.
pub const RD_WORK_TASK_ALERT_SOURCE: &str = "operations_rd_work_task_alert_source";
const SQL_WORK_TASK_ALERT_SOURCE: &str = "SELECT t.id,t.company_id,t.project_id,t.template_id,t.version,t.title,t.due_at,t.assignee_user_id,t.creator_user_id,t.state,(SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>? ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1) delegate_user_id FROM staff_tasks t WHERE t.id=? AND t.company_id=?";
const READ_WORK_TASK_ALERT_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORK_TASK_ALERT_SOURCE,
    sql: SQL_WORK_TASK_ALERT_SOURCE,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the TypeScript `work-task-purchases` completed task
/// image read. The owner plans the exact composed literal; the caller executes
/// it on its open unit with the same `[id, company_id]` bind and takes the
/// `image` column exactly as the retired `.first('image')` did. The plan joins
/// owner-local task/routine tables with the owner-planned approval image.
pub const RD_WORK_TASK_IMAGE: &str = "operations_rd_work_task_image";
const SQL_WORK_TASK_IMAGE: &str = "SELECT jsonb_build_object('task',to_jsonb(t)-'updated_at','template',(SELECT to_jsonb(template) FROM routine_templates template WHERE template.id=t.template_id AND template.company_id=t.company_id),'schedule',(SELECT to_jsonb(schedule) FROM routine_schedules schedule WHERE schedule.id=t.schedule_id AND schedule.company_id=t.company_id),'delegations',(SELECT jsonb_agg(to_jsonb(delegation) ORDER BY delegation.id) FROM staff_task_delegations delegation WHERE delegation.task_id=t.id AND delegation.company_id=t.company_id),'approvals',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(a),'steps',(SELECT jsonb_agg(to_jsonb(step) ORDER BY step.id) FROM (SELECT * FROM approval_steps)step WHERE step.instance_id=a.id),'decisions',(SELECT jsonb_agg(to_jsonb(decision) ORDER BY decision.id) FROM (SELECT * FROM approval_decisions)decision WHERE decision.instance_id=a.id)) ORDER BY a.id) FROM (SELECT * FROM approval_instances WHERE record_type='task')a WHERE a.record_id=t.id AND a.company_id=t.company_id))::text image FROM staff_tasks t WHERE t.id=? AND t.company_id=?";
const READ_WORK_TASK_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORK_TASK_IMAGE,
    sql: SQL_WORK_TASK_IMAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `work-task-alert-purchases` queued task
/// image read. The owner plans the exact composed literal; the caller executes
/// it on its open unit with the same `[id, company_id]` bind and takes the
/// `image` column exactly as the retired `.first('image')` did. It shares the
/// owner-local child projections with the completed image but keeps the extra
/// approval alias/separator bytes of the queued reader.
pub const RD_WORK_TASK_ALERT_IMAGE: &str = "operations_rd_work_task_alert_image";
const SQL_WORK_TASK_ALERT_IMAGE: &str = "SELECT jsonb_build_object('task',to_jsonb(t),'template',(SELECT to_jsonb(template) FROM routine_templates template WHERE template.id=t.template_id AND template.company_id=t.company_id),'schedule',(SELECT to_jsonb(schedule) FROM routine_schedules schedule WHERE schedule.id=t.schedule_id AND schedule.company_id=t.company_id),'delegations',(SELECT jsonb_agg(to_jsonb(delegation) ORDER BY delegation.id) FROM staff_task_delegations delegation WHERE delegation.task_id=t.id AND delegation.company_id=t.company_id),'approval',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(instance),'steps',(SELECT jsonb_agg(to_jsonb(step) ORDER BY step.id) FROM (SELECT * FROM approval_steps) step WHERE step.instance_id=instance.id),'decisions',(SELECT jsonb_agg(to_jsonb(decision) ORDER BY decision.id) FROM (SELECT * FROM approval_decisions) decision WHERE decision.instance_id=instance.id)) ORDER BY instance.id) FROM (SELECT * FROM approval_instances WHERE record_type='task') instance WHERE instance.record_id=t.id AND instance.company_id=t.company_id))::text image FROM staff_tasks t WHERE t.id=? AND t.company_id=?";
const READ_WORK_TASK_ALERT_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORK_TASK_ALERT_IMAGE,
    sql: SQL_WORK_TASK_ALERT_IMAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `handover` recovery publication probe.
/// The owner plans the exact `UNION ALL` literal; the caller executes it on its
/// open purchase unit with the same `[key, key-publish, post-draft-key]` bind.
pub const RD_HANDOVER_RECOVERY_RECEIPT: &str = "operations_rd_handover_recovery_receipt";
const SQL_HANDOVER_RECOVERY_RECEIPT: &str =
    "SELECT 1 FROM command_receipts WHERE command_id IN(?,?) UNION ALL SELECT 1 FROM social_post_drafts WHERE id=?";
const READ_HANDOVER_RECOVERY_RECEIPT: NativeReadStatement = NativeReadStatement {
    kind: RD_HANDOVER_RECOVERY_RECEIPT,
    sql: SQL_HANDOVER_RECOVERY_RECEIPT,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the TypeScript `workflow-document-sources` staff-task
/// detail read. The owner plans the fixed literal; the caller executes it on
/// its open unit with the same `[company_id, id]` bind and takes the first row.
pub const RD_WORKFLOW_DOCUMENT_DETAIL: &str = "operations_rd_workflow_document_detail";
const SQL_WORKFLOW_DOCUMENT_DETAIL: &str =
    "SELECT * FROM staff_tasks WHERE company_id=? AND id=?";
const READ_WORKFLOW_DOCUMENT_DETAIL: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFLOW_DOCUMENT_DETAIL,
    sql: SQL_WORKFLOW_DOCUMENT_DETAIL,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `workflow-document-sources` staff-task
/// page read. The owner plans the fixed literal; the caller executes it on its
/// open unit with the same `[company_id, after]` bind.
pub const RD_WORKFLOW_DOCUMENT_PAGE: &str = "operations_rd_workflow_document_page";
const SQL_WORKFLOW_DOCUMENT_PAGE: &str =
    "SELECT * FROM staff_tasks WHERE company_id=? AND id>? ORDER BY id LIMIT 100";
const READ_WORKFLOW_DOCUMENT_PAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFLOW_DOCUMENT_PAGE,
    sql: SQL_WORKFLOW_DOCUMENT_PAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `work-task-purchases` replay receipt
/// lookup. The owner plans the exact literal; the caller executes it on its
/// open purchase unit with the same `[key, actor_id, company_id]` bind and
/// reads the `operation` column exactly as the retired `.first()` did.
pub const RD_WORK_TASK_REPLAY_RECEIPT: &str = "operations_rd_work_task_replay_receipt";
const SQL_WORK_TASK_REPLAY_RECEIPT: &str =
    "SELECT operation FROM command_receipts WHERE command_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const READ_WORK_TASK_REPLAY_RECEIPT: NativeReadStatement = NativeReadStatement {
    kind: RD_WORK_TASK_REPLAY_RECEIPT,
    sql: SQL_WORK_TASK_REPLAY_RECEIPT,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the TypeScript `attachment-migration-owner` staff_task
/// scope read. The owner plans the exact literal; the caller executes it on its
/// open unit with the same `[id]` bind and reads the company/branch/department/
/// version columns exactly as the retired `.first()` did.
pub const RD_ATTACHMENT_OWNER_SCOPE: &str = "operations_rd_attachment_owner_scope";
const SQL_ATTACHMENT_OWNER_SCOPE: &str =
    "SELECT company_id,branch_id,department_id,version FROM staff_tasks WHERE id=?";
const READ_ATTACHMENT_OWNER_SCOPE: NativeReadStatement = NativeReadStatement {
    kind: RD_ATTACHMENT_OWNER_SCOPE,
    sql: SQL_ATTACHMENT_OWNER_SCOPE,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript task-detail attachment list read. The
/// owner plans the exact composed literal (including the Files owner's closed
/// attachments projection); the caller executes it on its open unit with the
/// unchanged `[owner_id]` bind and consumes the same `.results` shape.
pub const RD_TASK_DETAIL_ATTACHMENTS: &str = "operations_rd_task_detail_attachments";
const SQL_TASK_DETAIL_ATTACHMENTS: &str =
    "SELECT id,original_name,bytes,media_type FROM (SELECT \"id\",\"upload_id\",\"owner_type\",\"owner_id\",\"purpose\",\"object_key\",\"revision\",\"original_name\",\"media_type\",\"bytes\",\"checksum_sha256\",\"created_by\",\"legal_hold\",\"created_at\",\"revoked_at\",\"company_id\",\"detected_media_type\",\"source_state\",\"scanned_at\",\"scanner_definition_at\",\"preview_object_key\",\"preview_media_type\",\"preview_checksum_sha256\",\"preview_bytes\",\"destroyed_at\",\"legacy_sanitized_only\" FROM attachments) attachments WHERE owner_type='staff_task' AND owner_id=? AND revoked_at IS NULL ORDER BY created_at";
const READ_TASK_DETAIL_ATTACHMENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_DETAIL_ATTACHMENTS,
    sql: SQL_TASK_DETAIL_ATTACHMENTS,
    bind_count: 1,
    scope: "holding",
};


/// Native successors of the TypeScript task-attachment purchase witness read.
/// The owner plans the exact composed literal; the caller executes it on its
/// open unit with the unchanged `[id, company_id]` bind. The two variants differ
/// only in the owned-action projection reduction.
pub const RD_TASK_ATTACHMENT_PURCHASE_WITNESS: &str = "operations_rd_task_attachment_purchase_witness";
const SQL_TASK_ATTACHMENT_PURCHASE_WITNESS: &str = "SELECT t.id,t.company_id,t.branch_id,t.department_id,t.project_id,t.state,t.creator_user_id,t.assignee_user_id,t.template_id,social.work_social,\n jsonb_build_object('task',to_jsonb(t)-'version'-'updated_at',\n 'template',(SELECT to_jsonb(template) FROM routine_templates template WHERE template.id=t.template_id AND template.company_id=t.company_id),\n 'schedule',(SELECT to_jsonb(schedule) FROM routine_schedules schedule WHERE schedule.id=t.schedule_id AND schedule.company_id=t.company_id),\n 'delegations',(SELECT jsonb_agg(to_jsonb(delegation) ORDER BY delegation.id) FROM staff_task_delegations delegation WHERE delegation.task_id=t.id AND delegation.company_id=t.company_id),\n 'social',social.image)::text witness\n FROM staff_tasks t LEFT JOIN (SELECT t.id,t.company_id,EXISTS(SELECT 1 FROM social_task_origins origin JOIN social_posts post ON post.id=origin.post_id AND post.company_id=t.company_id WHERE origin.task_id=t.id AND post.kind<>'system' AND NOT (post.purpose='handover' AND post.audience_kind='participants' AND EXISTS(SELECT 1 FROM command_receipts operational_receipt WHERE operational_receipt.operation='work.handover.publish' AND operational_receipt.record_id=post.id AND operational_receipt.actor_id=post.author_id AND operational_receipt.authority_json::jsonb->>'companyId'=post.company_id AND operational_receipt.result_json::jsonb->>'id'=post.id AND operational_receipt.result_json::jsonb->'sourceBindings'=(SELECT COALESCE(jsonb_agg(jsonb_build_object('kind',source.source_kind,'id',source.source_id) ORDER BY source.ordinal),'[]'::jsonb) FROM social_post_sources source WHERE source.post_id=post.id))) AND (NOT EXISTS(SELECT 1 FROM social_post_sources native_source WHERE native_source.post_id=post.id) OR EXISTS(SELECT 1 FROM social_post_sources native_source WHERE native_source.post_id=post.id AND NOT (EXISTS(SELECT 1 FROM (SELECT 'staff_project'::text source_kind,p.id source_id,p.company_id,p.id project_id,p.owner_user_id,jsonb_build_object('project',to_jsonb(p),'members',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.user_id) FROM staff_project_members m WHERE m.project_id=p.id))::text source_image\n FROM staff_projects p UNION ALL SELECT 'staff_task',t.id,t.company_id,p.id,p.owner_user_id,jsonb_build_object('task',to_jsonb(t),'project',to_jsonb(p),'members',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.user_id) FROM staff_project_members m WHERE m.project_id=p.id))::text\n FROM (SELECT * FROM staff_tasks) t JOIN staff_projects p ON p.id=t.project_id AND p.company_id=t.company_id) included_project WHERE included_project.source_kind=native_source.source_kind AND included_project.source_id=native_source.source_id AND included_project.company_id=post.company_id) OR native_source.source_kind='pms_record' AND EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,\n    p.company_id,p.branch_id,p.name property_name,p.business_date\n  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id\n  UNION ALL\n  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,\n    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date\n  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id\n  UNION ALL\n  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,\n    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date\n  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) included_pms WHERE included_pms.id=native_source.source_id AND included_pms.company_id=post.company_id))))) work_social,\n jsonb_build_object('origins',(SELECT jsonb_agg(to_jsonb(origin) ORDER BY origin.post_id) FROM social_task_origins origin WHERE origin.task_id=t.id),\n 'posts',(SELECT jsonb_agg(to_jsonb(post) ORDER BY post.id) FROM social_posts post WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),\n 'comments',(SELECT jsonb_agg(to_jsonb(comment) ORDER BY comment.id) FROM social_comments comment JOIN social_posts post ON post.id=comment.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),\n 'sources',(SELECT jsonb_agg(to_jsonb(source) ORDER BY source.post_id,source.ordinal) FROM social_post_sources source JOIN social_posts post ON post.id=source.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),\n 'revisions',(SELECT jsonb_agg(to_jsonb(revision) ORDER BY revision.id) FROM social_post_revisions revision JOIN social_posts post ON post.id=revision.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id))) image\n FROM (SELECT * FROM staff_tasks) t) social ON social.id=t.id AND social.company_id=t.company_id WHERE t.id=? AND t.company_id=?";
const READ_TASK_ATTACHMENT_PURCHASE_WITNESS: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_ATTACHMENT_PURCHASE_WITNESS,
    sql: SQL_TASK_ATTACHMENT_PURCHASE_WITNESS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED: &str = "operations_rd_task_attachment_purchase_witness_owned";
const SQL_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED: &str = "SELECT t.id,t.company_id,t.branch_id,t.department_id,t.project_id,t.state,t.creator_user_id,t.assignee_user_id,t.template_id,social.work_social,\n jsonb_build_object('task',to_jsonb(t)-'version'-'updated_at'-'state'-'completion_note'-'blocked_reason',\n 'template',(SELECT to_jsonb(template) FROM routine_templates template WHERE template.id=t.template_id AND template.company_id=t.company_id),\n 'schedule',(SELECT to_jsonb(schedule) FROM routine_schedules schedule WHERE schedule.id=t.schedule_id AND schedule.company_id=t.company_id),\n 'delegations',(SELECT jsonb_agg(to_jsonb(delegation) ORDER BY delegation.id) FROM staff_task_delegations delegation WHERE delegation.task_id=t.id AND delegation.company_id=t.company_id),\n 'social',social.image)::text witness\n FROM staff_tasks t LEFT JOIN (SELECT t.id,t.company_id,EXISTS(SELECT 1 FROM social_task_origins origin JOIN social_posts post ON post.id=origin.post_id AND post.company_id=t.company_id WHERE origin.task_id=t.id AND post.kind<>'system' AND NOT (post.purpose='handover' AND post.audience_kind='participants' AND EXISTS(SELECT 1 FROM command_receipts operational_receipt WHERE operational_receipt.operation='work.handover.publish' AND operational_receipt.record_id=post.id AND operational_receipt.actor_id=post.author_id AND operational_receipt.authority_json::jsonb->>'companyId'=post.company_id AND operational_receipt.result_json::jsonb->>'id'=post.id AND operational_receipt.result_json::jsonb->'sourceBindings'=(SELECT COALESCE(jsonb_agg(jsonb_build_object('kind',source.source_kind,'id',source.source_id) ORDER BY source.ordinal),'[]'::jsonb) FROM social_post_sources source WHERE source.post_id=post.id))) AND (NOT EXISTS(SELECT 1 FROM social_post_sources native_source WHERE native_source.post_id=post.id) OR EXISTS(SELECT 1 FROM social_post_sources native_source WHERE native_source.post_id=post.id AND NOT (EXISTS(SELECT 1 FROM (SELECT 'staff_project'::text source_kind,p.id source_id,p.company_id,p.id project_id,p.owner_user_id,jsonb_build_object('project',to_jsonb(p),'members',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.user_id) FROM staff_project_members m WHERE m.project_id=p.id))::text source_image\n FROM staff_projects p UNION ALL SELECT 'staff_task',t.id,t.company_id,p.id,p.owner_user_id,jsonb_build_object('task',to_jsonb(t),'project',to_jsonb(p),'members',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.user_id) FROM staff_project_members m WHERE m.project_id=p.id))::text\n FROM (SELECT * FROM staff_tasks) t JOIN staff_projects p ON p.id=t.project_id AND p.company_id=t.company_id) included_project WHERE included_project.source_kind=native_source.source_kind AND included_project.source_id=native_source.source_id AND included_project.company_id=post.company_id) OR native_source.source_kind='pms_record' AND EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,\n    p.company_id,p.branch_id,p.name property_name,p.business_date\n  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id\n  UNION ALL\n  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,\n    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date\n  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id\n  UNION ALL\n  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,\n    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date\n  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) included_pms WHERE included_pms.id=native_source.source_id AND included_pms.company_id=post.company_id))))) work_social,\n jsonb_build_object('origins',(SELECT jsonb_agg(to_jsonb(origin) ORDER BY origin.post_id) FROM social_task_origins origin WHERE origin.task_id=t.id),\n 'posts',(SELECT jsonb_agg(to_jsonb(post) ORDER BY post.id) FROM social_posts post WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),\n 'comments',(SELECT jsonb_agg(to_jsonb(comment) ORDER BY comment.id) FROM social_comments comment JOIN social_posts post ON post.id=comment.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),\n 'sources',(SELECT jsonb_agg(to_jsonb(source) ORDER BY source.post_id,source.ordinal) FROM social_post_sources source JOIN social_posts post ON post.id=source.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),\n 'revisions',(SELECT jsonb_agg(to_jsonb(revision) ORDER BY revision.id) FROM social_post_revisions revision JOIN social_posts post ON post.id=revision.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id))) image\n FROM (SELECT * FROM staff_tasks) t) social ON social.id=t.id AND social.company_id=t.company_id WHERE t.id=? AND t.company_id=?";
const READ_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED,
    sql: SQL_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `work-package-obligations` package
/// obligation facts read. The owner plans the exact composed literal (the ten
/// obligation arms, materialized task/template/schedule sources and the
/// owner-planned receipt/project/social predicates); the caller executes it on
/// its already-open unit with the unchanged
/// `[company_id, package_id, now_ms, now_ms]` bind.
pub const RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS: &str =
    "operations_rd_work_operations_package_obligations";
const SQL_WORK_OPERATIONS_PACKAGE_OBLIGATIONS: &str =
    "WITH scope AS(SELECT ?::text company_id,?::text package_id,?::bigint now_ms,to_char(to_timestamp(?::bigint/1000.0) AT TIME ZONE 'UTC','YYYY-MM-DD') today),\n tasks AS MATERIALIZED(SELECT t.* FROM (SELECT * FROM staff_tasks)t CROSS JOIN scope WHERE t.company_id=scope.company_id AND t.project_id IS NULL\n AND (scope.package_id='work' OR scope.package_id='work-routines' AND t.template_id IS NOT NULL OR scope.package_id='work-social' AND EXISTS(SELECT 1 FROM (SELECT * FROM social_task_origins) o WHERE o.task_id=t.id))),\n templates AS MATERIALIZED(SELECT t.* FROM (SELECT * FROM routine_templates) t CROSS JOIN scope WHERE t.company_id=scope.company_id AND t.project_id IS NULL AND scope.package_id IN ('work','work-routines')),\n schedules AS MATERIALIZED(SELECT s.* FROM (SELECT * FROM routine_schedules)s CROSS JOIN scope LEFT JOIN (SELECT * FROM routine_templates)t ON t.id=s.template_id AND t.company_id=s.company_id WHERE s.company_id=scope.company_id AND (t.id IS NULL OR t.project_id IS NULL) AND scope.package_id IN ('work','work-routines')),\n facts AS(\n SELECT 'task' kind,t.id,t.version,t.state,to_jsonb(t) image,t.state NOT IN ('completed','cancelled') OR NOT EXISTS(SELECT 1 FROM command_receipts receipt WHERE receipt.record_id=t.id AND receipt.operation IN ('task.complete','task.approve','task.cancel') AND receipt.authority_json::jsonb->>'companyId'=t.company_id AND receipt.result_json::jsonb->>'id'=t.id AND receipt.result_json::jsonb->>'state'=t.state AND (receipt.result_json::jsonb->>'version')::bigint<=t.version) OR t.template_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM (SELECT * FROM routine_templates)template WHERE template.id=t.template_id AND template.company_id=t.company_id AND template.project_id IS NULL AND template.version>=t.template_version) pending FROM tasks t\n UNION ALL SELECT 'template',t.id,t.version,CASE WHEN t.published=1 THEN 'published' ELSE 'draft' END,to_jsonb(t),t.published=1 FROM templates t\n UNION ALL SELECT 'schedule',s.id,s.version,s.state,to_jsonb(s),s.state<>'ended' OR s.next_occurrence_at IS NOT NULL OR NOT EXISTS(SELECT 1 FROM templates t WHERE t.id=s.template_id) OR NOT (EXISTS(SELECT 1 FROM command_receipts receipt WHERE receipt.operation='routine.schedule.end' AND receipt.record_id=s.id AND receipt.authority_json::jsonb->>'companyId'=s.company_id AND receipt.result_json::jsonb->>'state'='ended' AND (receipt.result_json::jsonb->>'version')::bigint<=s.version) OR s.end_date<scope.today AND EXISTS(SELECT 1 FROM tasks t JOIN (SELECT * FROM outbox_events WHERE event_type='task.generated' AND aggregate_type='staff_task') journal ON journal.aggregate_id=t.id WHERE t.schedule_id=s.id AND t.occurrence_at=s.last_generated_at)) FROM schedules s CROSS JOIN scope\n UNION ALL SELECT 'delegation',d.id,d.version,d.status,to_jsonb(d),d.status='active' AND d.expires_at>scope.now_ms FROM (SELECT * FROM staff_task_delegations)d JOIN tasks t ON t.id=d.task_id AND t.company_id=d.company_id CROSS JOIN scope\n UNION ALL SELECT 'approval',a.id,a.version,a.state,to_jsonb(a),a.state IN ('pending','blocked') FROM (SELECT * FROM approval_instances WHERE record_type='task') a JOIN tasks t ON t.id=a.record_id AND t.company_id=a.company_id\n UNION ALL SELECT 'orphan-task-approval',a.id,a.version,a.state,to_jsonb(a),true FROM (SELECT * FROM approval_instances WHERE record_type='task')a CROSS JOIN scope WHERE scope.package_id='work' AND a.company_id=scope.company_id AND a.state IN ('pending','blocked') AND NOT EXISTS(SELECT 1 FROM (SELECT * FROM staff_tasks)t WHERE t.id=a.record_id AND t.company_id=a.company_id)\n UNION ALL SELECT 'approval-step',s.id,1,s.state,to_jsonb(s),s.state='pending' AND a.state IN ('pending','blocked') FROM (SELECT * FROM approval_steps)s JOIN (SELECT * FROM approval_instances WHERE record_type='task')a ON a.id=s.instance_id JOIN tasks t ON t.id=a.record_id AND t.company_id=a.company_id\n UNION ALL SELECT 'approval-decision',d.id,d.reviewed_version,d.action,to_jsonb(d),false FROM (SELECT * FROM approval_decisions)d JOIN (SELECT * FROM approval_instances WHERE record_type='task')a ON a.id=d.instance_id JOIN tasks t ON t.id=a.record_id AND t.company_id=a.company_id\n UNION ALL SELECT 'pause',p.id,1,CASE WHEN p.ended_at IS NULL THEN 'open' ELSE 'ended' END,to_jsonb(p),p.ended_at IS NULL AND s.state='ended' FROM (SELECT * FROM routine_schedule_pauses)p JOIN schedules s ON s.id=p.schedule_id\n UNION ALL SELECT 'exception',e.id,e.version,e.status,to_jsonb(e),e.status NOT IN ('closed','cancelled') OR NOT EXISTS(SELECT 1 FROM (SELECT * FROM operations_exception_events)event WHERE event.exception_id=e.id AND event.status=e.status AND event.version<=e.version) FROM (SELECT * FROM operations_exceptions)e CROSS JOIN scope LEFT JOIN (SELECT * FROM staff_tasks)t ON t.id=e.source_id AND t.company_id=e.company_id WHERE e.company_id=scope.company_id AND scope.package_id='work' AND e.source_kind='staff_task' AND (t.id IS NULL OR t.project_id IS NULL)\n ) SELECT kind,id,version,state,image,COALESCE(pending,true) pending FROM facts ORDER BY kind,id";
const READ_WORK_OPERATIONS_PACKAGE_OBLIGATIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS,
    sql: SQL_WORK_OPERATIONS_PACKAGE_OBLIGATIONS,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the synchronous Operations owner-version guards. The
/// owner plans the exact fixed `EXISTS(...)` byte; a retained synchronous
/// assertion port receives a lazy descriptor and executes the plan on the
/// caller's open unit when the command effect runs.
pub const RD_GUARD_STAFF_TASK_VERSION: &str = "operations_rd_guard_staff_task_version";
const SQL_GUARD_STAFF_TASK_VERSION: &str = "EXISTS(SELECT 1 FROM staff_tasks WHERE id=? AND company_id=? AND version=?)";
const READ_GUARD_STAFF_TASK_VERSION: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_STAFF_TASK_VERSION,
    sql: SQL_GUARD_STAFF_TASK_VERSION,
    bind_count: 3,
    scope: "holding",
};

pub const RD_GUARD_POLICY_VERSION: &str = "operations_rd_guard_policy_version";
const SQL_GUARD_POLICY_VERSION: &str = "EXISTS(SELECT 1 FROM operations_queue_policies WHERE id=? AND company_id=? AND version=? AND status=?)";
const READ_GUARD_POLICY_VERSION: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_POLICY_VERSION,
    sql: SQL_GUARD_POLICY_VERSION,
    bind_count: 4,
    scope: "holding",
};

pub const RD_GUARD_POLICY_VERSION_DRAFT: &str = "operations_rd_guard_policy_version_draft";
const SQL_GUARD_POLICY_VERSION_DRAFT: &str = "EXISTS(SELECT 1 FROM operations_queue_policies WHERE id=? AND company_id=? AND version=? AND status=? AND NOT iam_same_person(created_by,?,company_id))";
const READ_GUARD_POLICY_VERSION_DRAFT: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_POLICY_VERSION_DRAFT,
    sql: SQL_GUARD_POLICY_VERSION_DRAFT,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the TypeScript `staff-policy` active-staff page read. The owner plans the exact composed literal; the caller executes it on its open unit with the unchanged `[company_id, now, now, department_id, department_id, level_id, level_id, level_id]` bind.
pub const RD_STAFF_PEOPLE: &str = "operations_rd_staff_people";
const SQL_STAFF_PEOPLE: &str = r#"SELECT p.id person_id,p.user_id,p.legal_name,e.id engagement_id,e.version engagement_version,
  e.company_id,e.branch_id,e.department_id,e.worker_type,e.start_date,e.end_date,e.manager_person_id,e.level_id,l.name level_name,l.rank level_rank,l.level_number,e.position_id,pos.is_ceo,pos.roster_required,e.self_service_top_level
  FROM (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) p JOIN (SELECT "id","person_id","company_id","branch_id","department_id","worker_type","employment_type","status","start_date","end_date","manager_person_id","job_title","currency","version","created_by","created_at","updated_at","pay_group_id","level_id","position_id","self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id
  LEFT JOIN (SELECT "id","company_id","code","name","rank","active","version","created_at","updated_at","level_number" FROM staff_levels) l ON l.id=e.level_id AND l.company_id=e.company_id
  LEFT JOIN (SELECT "id","company_id","branch_id","department_id","title","level_id","reports_to_position_id","is_ceo","active","version","created_by","created_at","updated_at","requirements","roster_required" FROM organization_positions) pos ON pos.id=e.position_id AND pos.company_id=e.company_id AND pos.active=1
  WHERE p.company_id=? AND p.status='active' AND p.merged_into_id IS NULL AND p.user_id IS NOT NULL
  AND e.status='active' AND e.start_date<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.end_date IS NULL OR e.end_date>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))
  AND EXISTS(SELECT 1 FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a WHERE a.user_id=p.user_id AND a.company_id=p.company_id
    AND a.revoked_at IS NULL AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(a.user_id,a.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND a.valid_from<=? AND a.valid_until>?) AND (?::text IS NULL OR e.department_id=?) AND (?::text IS NULL OR (?='unset' AND e.level_id IS NULL) OR e.level_id=?) ORDER BY p.legal_name,e.start_date DESC,e.id"#;
const READ_STAFF_PEOPLE: NativeReadStatement = NativeReadStatement {
    kind: RD_STAFF_PEOPLE,
    sql: SQL_STAFF_PEOPLE,
    bind_count: 8,
    scope: "holding",
};

/// Native successor of the TypeScript `staff-policy` roster read. The owner plans the exact composed literal; the caller executes it on its open unit with the unchanged `[company_id, first_date, last_date, now, now, department_id]` bind.
pub const RD_ROSTER_STAFF_PEOPLE: &str = "operations_rd_roster_staff_people";
const SQL_ROSTER_STAFF_PEOPLE: &str = r#"SELECT p.id person_id,p.user_id,p.legal_name,e.id engagement_id,e.version engagement_version,
  e.company_id,e.branch_id,e.department_id,e.worker_type,e.start_date,e.end_date,e.manager_person_id,e.level_id,l.name level_name,l.rank level_rank,l.level_number,e.position_id,pos.is_ceo,pos.roster_required,e.self_service_top_level
  FROM (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) p JOIN (SELECT "id","person_id","company_id","branch_id","department_id","worker_type","employment_type","status","start_date","end_date","manager_person_id","job_title","currency","version","created_by","created_at","updated_at","pay_group_id","level_id","position_id","self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id
  LEFT JOIN (SELECT "id","company_id","code","name","rank","active","version","created_at","updated_at","level_number" FROM staff_levels) l ON l.id=e.level_id AND l.company_id=e.company_id
  LEFT JOIN (SELECT "id","company_id","branch_id","department_id","title","level_id","reports_to_position_id","is_ceo","active","version","created_by","created_at","updated_at","requirements","roster_required" FROM organization_positions) pos ON pos.id=e.position_id AND pos.company_id=e.company_id AND pos.active=1
  WHERE p.company_id=? AND p.status='active' AND p.merged_into_id IS NULL AND p.user_id IS NOT NULL
  AND e.status='active' AND e.start_date::date<=?::date AND (e.end_date IS NULL OR e.end_date::date>=?::date)
  AND EXISTS(SELECT 1 FROM (SELECT "id","user_id","role","modules_json","company_id","branch_id","valid_from","valid_until","revoked_at","version","scope_kind","scope_node_id","parent_id","source","source_id" FROM assignments) a WHERE a.user_id=p.user_id AND a.company_id=p.company_id
    AND a.revoked_at IS NULL AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(a.user_id,a.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND a.valid_from<=? AND a.valid_until>?) AND e.department_id=? ORDER BY p.legal_name,e.start_date DESC,e.id"#;
const READ_ROSTER_STAFF_PEOPLE: NativeReadStatement = NativeReadStatement {
    kind: RD_ROSTER_STAFF_PEOPLE,
    sql: SQL_ROSTER_STAFF_PEOPLE,
    bind_count: 6,
    scope: "holding",
};

/// Native successor of the TypeScript `project-structure-sources` graph-task read. The owner plans the exact composed literal including the closed Project task-binding join; the caller executes it on its open unit with the unchanged `[project_id, company_id]` bind.
pub const RD_PROJECT_STRUCTURE_TASKS: &str = "operations_rd_project_structure_tasks";
const SQL_PROJECT_STRUCTURE_TASKS: &str = r#"SELECT t.id,t.title,t.state,t.version,t.assignee_user_id,b.milestone_id,b.version binding_version
  FROM staff_tasks t LEFT JOIN staff_project_task_packages b ON b.task_id=t.id WHERE t.project_id=? AND t.company_id=? ORDER BY t.id LIMIT 1001"#;
const READ_PROJECT_STRUCTURE_TASKS: NativeReadStatement = NativeReadStatement {
    kind: RD_PROJECT_STRUCTURE_TASKS,
    sql: SQL_PROJECT_STRUCTURE_TASKS,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `handover` publish-recipient access read. The owner plans the exact composed literal including the closed task-participant predicate; the caller executes it on its open unit with the unchanged `[recipient_id, task_id, company_id]` bind.
pub const RD_PUBLISH_HANDOVER_ACCESSIBLE: &str = "operations_rd_publish_handover_accessible";
const SQL_PUBLISH_HANDOVER_ACCESSIBLE: &str = r#"SELECT 1 FROM staff_tasks ht CROSS JOIN (SELECT ?::text user_id) recipient
        WHERE ht.id=? AND ht.company_id=? AND (iam_same_person(ht.creator_user_id,recipient.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,recipient.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,recipient.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,recipient.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=recipient.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=recipient.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=recipient.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,recipient.user_id,ai.company_id))))"#;
const READ_PUBLISH_HANDOVER_ACCESSIBLE: NativeReadStatement = NativeReadStatement {
    kind: RD_PUBLISH_HANDOVER_ACCESSIBLE,
    sql: SQL_PUBLISH_HANDOVER_ACCESSIBLE,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the TypeScript `task-attachment-read` private task image read. The owner plans the exact composed literal including the closed Project and Social source projections; the caller executes it on its open unit with the unchanged `[task_id, company_id]` bind.
pub const RD_TASK_ATTACHMENT_IMAGE: &str = "operations_rd_task_attachment_image";
const SQL_TASK_ATTACHMENT_IMAGE: &str = r#"SELECT jsonb_build_object('task',to_jsonb(t),'project',project.image,
 'template',(SELECT to_jsonb(template) FROM routine_templates template WHERE template.id=t.template_id AND template.company_id=t.company_id),
 'schedule',(SELECT to_jsonb(schedule) FROM routine_schedules schedule WHERE schedule.id=t.schedule_id AND schedule.company_id=t.company_id),
 'delegations',(SELECT jsonb_agg(to_jsonb(delegation) ORDER BY delegation.id) FROM staff_task_delegations delegation WHERE delegation.task_id=t.id AND delegation.company_id=t.company_id),
 'social',social.image,'native_social',social.work_social)::text image
 FROM staff_tasks t LEFT JOIN (SELECT task.id task_id,task.company_id,
 jsonb_build_object('project',to_jsonb(project),'members',(SELECT jsonb_agg(to_jsonb(member) ORDER BY member.user_id) FROM staff_project_members member WHERE member.project_id=project.id)) image
 FROM (SELECT * FROM staff_tasks) task JOIN staff_projects project ON project.id=task.project_id AND project.company_id=task.company_id) project ON project.task_id=t.id AND project.company_id=t.company_id
 LEFT JOIN (SELECT t.id,t.company_id,EXISTS(SELECT 1 FROM social_task_origins origin JOIN social_posts post ON post.id=origin.post_id AND post.company_id=t.company_id WHERE origin.task_id=t.id AND post.kind<>'system' AND NOT (post.purpose='handover' AND post.audience_kind='participants' AND EXISTS(SELECT 1 FROM command_receipts operational_receipt WHERE operational_receipt.operation='work.handover.publish' AND operational_receipt.record_id=post.id AND operational_receipt.actor_id=post.author_id AND operational_receipt.authority_json::jsonb->>'companyId'=post.company_id AND operational_receipt.result_json::jsonb->>'id'=post.id AND operational_receipt.result_json::jsonb->'sourceBindings'=(SELECT COALESCE(jsonb_agg(jsonb_build_object('kind',source.source_kind,'id',source.source_id) ORDER BY source.ordinal),'[]'::jsonb) FROM social_post_sources source WHERE source.post_id=post.id))) AND (NOT EXISTS(SELECT 1 FROM social_post_sources native_source WHERE native_source.post_id=post.id) OR EXISTS(SELECT 1 FROM social_post_sources native_source WHERE native_source.post_id=post.id AND NOT (EXISTS(SELECT 1 FROM (SELECT 'staff_project'::text source_kind,p.id source_id,p.company_id,p.id project_id,p.owner_user_id,jsonb_build_object('project',to_jsonb(p),'members',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.user_id) FROM staff_project_members m WHERE m.project_id=p.id))::text source_image
 FROM staff_projects p UNION ALL SELECT 'staff_task',t.id,t.company_id,p.id,p.owner_user_id,jsonb_build_object('task',to_jsonb(t),'project',to_jsonb(p),'members',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.user_id) FROM staff_project_members m WHERE m.project_id=p.id))::text
 FROM (SELECT * FROM staff_tasks) t JOIN staff_projects p ON p.id=t.project_id AND p.company_id=t.company_id) included_project WHERE included_project.source_kind=native_source.source_kind AND included_project.source_id=native_source.source_id AND included_project.company_id=post.company_id) OR native_source.source_kind='pms_record' AND EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) included_pms WHERE included_pms.id=native_source.source_id AND included_pms.company_id=post.company_id))))) work_social,
 jsonb_build_object('origins',(SELECT jsonb_agg(to_jsonb(origin) ORDER BY origin.post_id) FROM social_task_origins origin WHERE origin.task_id=t.id),
 'posts',(SELECT jsonb_agg(to_jsonb(post) ORDER BY post.id) FROM social_posts post WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),
 'comments',(SELECT jsonb_agg(to_jsonb(comment) ORDER BY comment.id) FROM social_comments comment JOIN social_posts post ON post.id=comment.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),
 'sources',(SELECT jsonb_agg(to_jsonb(source) ORDER BY source.post_id,source.ordinal) FROM social_post_sources source JOIN social_posts post ON post.id=source.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id)),
 'revisions',(SELECT jsonb_agg(to_jsonb(revision) ORDER BY revision.id) FROM social_post_revisions revision JOIN social_posts post ON post.id=revision.post_id WHERE post.company_id=t.company_id AND EXISTS(SELECT 1 FROM social_task_origins origin WHERE origin.task_id=t.id AND origin.post_id=post.id))) image
 FROM (SELECT * FROM staff_tasks) t) social ON social.id=t.id AND social.company_id=t.company_id
 WHERE t.id=? AND t.company_id=?"#;
const READ_TASK_ATTACHMENT_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_TASK_ATTACHMENT_IMAGE,
    sql: SQL_TASK_ATTACHMENT_IMAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `work-task-purchases` routine-reference image read. The owner plans the exact two-child projection; the caller executes it on its open unit with the unchanged `[template_id, company_id, schedule_id, company_id]` bind.
pub const RD_WORK_TASK_REFERENCES_IMAGE: &str = "operations_rd_work_task_references_image";
const SQL_WORK_TASK_REFERENCES_IMAGE: &str = r#"SELECT jsonb_build_object('template',(SELECT to_jsonb(t) FROM routine_templates t WHERE t.id=? AND t.company_id=?),'schedule',(SELECT to_jsonb(s) FROM routine_schedules s WHERE s.id=? AND s.company_id=?))::text image"#;
const READ_WORK_TASK_REFERENCES_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORK_TASK_REFERENCES_IMAGE,
    sql: SQL_WORK_TASK_REFERENCES_IMAGE,
    bind_count: 4,
    scope: "holding",
};

/// Native successors of the closed current-workforce scope witnesses and
/// task-version guards. Each variant keeps the exact retired bytes; the
/// caller selects by its closed authority/HR/state shape and never sends SQL.
/// Native successor of the TypeScript `staff-task-read` source-version assertion. The owner plans the exact fully composed task projection and participant predicate; the retained synchronous guard port hands the plan to the assertion writer and runs it on the caller open unit with the unchanged `[id, version, company_id, user × 8]` bind.
pub const RD_GUARD_TASK_SOURCE_READ: &str = "operations_rd_guard_task_source_read";
const SQL_GUARD_TASK_SOURCE_READ: &str = r#"EXISTS(SELECT t.*,o.post_id source_post_id,p.title project_title,p.owner_user_id project_owner_id,COALESCE(a.legal_name,t.assignee_user_id) assignee_name,COALESCE(c.legal_name,t.creator_user_id) creator_name,d.id active_delegation_id,d.delegate_user_id active_delegate_user_id,COALESCE(da.legal_name,d.delegate_user_id) active_delegate_name,d.expires_at active_delegate_expires_at,d.reason active_delegate_reason,d.version active_delegate_version FROM staff_tasks t LEFT JOIN (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o ON o.task_id=t.id LEFT JOIN staff_projects p ON p.id=t.project_id AND p.company_id=t.company_id LEFT JOIN LATERAL (SELECT sd.id,sd.delegate_user_id,sd.expires_at,sd.reason,sd.version FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id AND sd.status='active' AND sd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND sd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1) d ON TRUE LEFT JOIN (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) a ON a.user_id=t.assignee_user_id AND a.company_id=t.company_id AND a.merged_into_id IS NULL LEFT JOIN (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) c ON c.user_id=t.creator_user_id AND c.company_id=t.company_id AND c.merged_into_id IS NULL LEFT JOIN (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) da ON da.user_id=d.delegate_user_id AND da.company_id=t.company_id AND da.merged_into_id IS NULL WHERE t.id=? AND t.version=? AND t.company_id=? AND (iam_same_person(t.creator_user_id,?,t.company_id) OR iam_same_person(t.assignee_user_id,?,t.company_id) OR iam_same_person(d.delegate_user_id,?,t.company_id) OR iam_same_person(p.owner_user_id,?,t.company_id) OR EXISTS(SELECT 1 FROM staff_project_members pm WHERE pm.project_id=t.project_id AND pm.user_id=?) OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?) OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?) OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))))"#;
const READ_GUARD_TASK_SOURCE_READ: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_TASK_SOURCE_READ,
    sql: SQL_GUARD_TASK_SOURCE_READ,
    bind_count: 11,
    scope: "holding",
};

/// Closed draft-state variant of the TypeScript `staff-tasks` version guard.
pub const RD_GUARD_TASK_VERSION_STATES_DRAFT: &str = "operations_rd_guard_task_version_states_draft";
const SQL_GUARD_TASK_VERSION_STATES_DRAFT: &str = r#"EXISTS(SELECT 1 FROM staff_tasks WHERE id=? AND version=? AND state IN (?))"#;
const READ_GUARD_TASK_VERSION_STATES_DRAFT: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_TASK_VERSION_STATES_DRAFT,
    sql: SQL_GUARD_TASK_VERSION_STATES_DRAFT,
    bind_count: 3,
    scope: "holding",
};

/// Closed revision-state variant of the TypeScript `staff-tasks` version guard (six allowed states).
pub const RD_GUARD_TASK_VERSION_STATES_REVISION: &str = "operations_rd_guard_task_version_states_revision";
const SQL_GUARD_TASK_VERSION_STATES_REVISION: &str = r#"EXISTS(SELECT 1 FROM staff_tasks WHERE id=? AND version=? AND state IN (?,?,?,?,?,?))"#;
const READ_GUARD_TASK_VERSION_STATES_REVISION: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_TASK_VERSION_STATES_REVISION,
    sql: SQL_GUARD_TASK_VERSION_STATES_REVISION,
    bind_count: 8,
    scope: "holding",
};

/// Closed current-workforce actor-scope witness without authority or HR appointment.
pub const RD_WORKFORCE_ACTOR_SCOPE_BASE: &str = "operations_rd_workforce_actor_scope_base";
const SQL_WORKFORCE_ACTOR_SCOPE_BASE: &str = r#"SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)"#;
const READ_WORKFORCE_ACTOR_SCOPE_BASE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_BASE,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_BASE,
    bind_count: 19,
    scope: "holding",
};

/// Closed current-workforce actor-scope witness with an active work context.
pub const RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY: &str = "operations_rd_workforce_actor_scope_authority";
const SQL_WORKFORCE_ACTOR_SCOPE_AUTHORITY: &str = r#"SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)"#;
const READ_WORKFORCE_ACTOR_SCOPE_AUTHORITY: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
    bind_count: 25,
    scope: "holding",
};

/// Closed current-workforce actor-scope witness with an HR appointment version.
pub const RD_WORKFORCE_ACTOR_SCOPE_HR: &str = "operations_rd_workforce_actor_scope_hr";
const SQL_WORKFORCE_ACTOR_SCOPE_HR: &str = r#"SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))"#;
const READ_WORKFORCE_ACTOR_SCOPE_HR: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_HR,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_HR,
    bind_count: 23,
    scope: "holding",
};

/// Closed current-workforce actor-scope witness with both an active work context and an HR appointment version.
pub const RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR: &str = "operations_rd_workforce_actor_scope_authority_hr";
const SQL_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR: &str = r#"SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))"#;
const READ_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
    bind_count: 29,
    scope: "holding",
};

/// Closed current-workforce assertion variants used by the Work task command
/// guard. They append the fixed Operations feature predicate to the same
/// enumerated authority/HR scope shapes and never accept caller SQL.
/// Base current-workforce witness with the Operations feature predicate.
pub const RD_GUARD_WORKFORCE_ACTOR_SCOPE_BASE: &str = "operations_rd_guard_workforce_actor_scope_base";
const SQL_GUARD_WORKFORCE_ACTOR_SCOPE_BASE: &str = r#"EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND TRUE)"#;
const READ_GUARD_WORKFORCE_ACTOR_SCOPE_BASE: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_WORKFORCE_ACTOR_SCOPE_BASE,
    sql: SQL_GUARD_WORKFORCE_ACTOR_SCOPE_BASE,
    bind_count: 19,
    scope: "holding",
};

/// Current-workforce witness with an active work context and the Operations feature predicate.
pub const RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY: &str = "operations_rd_guard_workforce_actor_scope_authority";
const SQL_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY: &str = r#"EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND TRUE)"#;
const READ_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
    sql: SQL_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
    bind_count: 25,
    scope: "holding",
};

/// Current-workforce witness with an HR appointment version and the Operations feature predicate.
pub const RD_GUARD_WORKFORCE_ACTOR_SCOPE_HR: &str = "operations_rd_guard_workforce_actor_scope_hr";
const SQL_GUARD_WORKFORCE_ACTOR_SCOPE_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND TRUE)"#;
const READ_GUARD_WORKFORCE_ACTOR_SCOPE_HR: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_WORKFORCE_ACTOR_SCOPE_HR,
    sql: SQL_GUARD_WORKFORCE_ACTOR_SCOPE_HR,
    bind_count: 23,
    scope: "holding",
};

/// Current-workforce witness with both authority and HR appointment and the Operations feature predicate.
pub const RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR: &str = "operations_rd_guard_workforce_actor_scope_authority_hr";
const SQL_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND TRUE)"#;
const READ_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR: NativeReadStatement = NativeReadStatement {
    kind: RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
    sql: SQL_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
    bind_count: 29,
    scope: "holding",
};

/// Base current-workforce witness with the fixed Operations feature predicate.
pub const RD_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE: &str = "operations_rd_workforce_actor_scope_feature_base";
const SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE: &str = r#"SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND TRUE"#;
const READ_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE,
    bind_count: 19,
    scope: "holding",
};

/// Current-workforce witness with an active work context and the fixed Operations feature predicate.
pub const RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY: &str = "operations_rd_workforce_actor_scope_feature_authority";
const SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY: &str = r#"SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND TRUE"#;
const READ_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY,
    bind_count: 25,
    scope: "holding",
};

/// Current-workforce witness with an HR appointment version and the fixed Operations feature predicate.
pub const RD_WORKFORCE_ACTOR_SCOPE_FEATURE_HR: &str = "operations_rd_workforce_actor_scope_feature_hr";
const SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_HR: &str = r#"SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND TRUE"#;
const READ_WORKFORCE_ACTOR_SCOPE_FEATURE_HR: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_FEATURE_HR,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_HR,
    bind_count: 23,
    scope: "holding",
};

/// Current-workforce witness with both authority and HR appointment and the fixed Operations feature predicate.
pub const RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR: &str = "operations_rd_workforce_actor_scope_feature_authority_hr";
const SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR: &str = r#"SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND TRUE"#;
const READ_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR,
    sql: SQL_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR,
    bind_count: 29,
    scope: "holding",
};


/// Native successors of the TypeScript executive-metric-projection reads
/// (operations `executive-metric-projections.ts`). Each kind plans the exact
/// statement rendered for its metric/breakdown/visibility shape when the
/// purchase/routine scope fragment is the literal `TRUE`; the retained
/// TypeScript builder serves every other shape (enforced purchase scopes
/// and the time-varying age-band label). Binds are the caller's unchanged
/// positional values.
pub const RD_EXEC_METRIC_MY_TASKS: &str = "operations_rd_exec_metric_my_tasks";
const SQL_EXEC_METRIC_MY_TASKS: &str = "SELECT t.state label,count(*)::text value FROM staff_tasks t WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?) AND t.assignee_user_id=? AND t.state NOT IN ('draft','completed','cancelled') AND t.due_at>=? AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1";
const READ_EXEC_METRIC_MY_TASKS: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_MY_TASKS, sql: SQL_EXEC_METRIC_MY_TASKS, bind_count: 8, scope: "holding" };

pub const RD_EXEC_METRIC_ROUTINES: &str = "operations_rd_exec_metric_routines";
const SQL_EXEC_METRIC_ROUTINES: &str = "SELECT 'Published' label,count(*)::text value FROM routine_templates t WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?) AND t.assignee_user_id=? AND t.published=1 AND TRUE";
const READ_EXEC_METRIC_ROUTINES: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_ROUTINES, sql: SQL_EXEC_METRIC_ROUTINES, bind_count: 6, scope: "holding" };

pub const RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE: &str = "operations_rd_exec_metric_exception_resolution_time_month_bscope";
const SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE: &str = r#"WITH visible_tasks AS (
          SELECT t.* FROM staff_tasks t WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state='completed' AND t.due_at<t.updated_at
        AND t.updated_at>=? AND t.updated_at<? AND TRUE
        ), grouped AS (
          SELECT to_char(to_timestamp(t.updated_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') label,
            ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (t.updated_at-t.due_at)::double precision))::bigint::text value
          FROM visible_tasks t GROUP BY 1
        ), overall AS (
          SELECT count(*)::text count_value,
            COALESCE(ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (updated_at-due_at)::double precision))::bigint,0)::text total
          FROM visible_tasks
        )
        SELECT grouped.label,grouped.value,overall.total,overall.count_value FROM overall LEFT JOIN grouped ON TRUE ORDER BY grouped.label"#;
const READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE, sql: SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE: &str = "operations_rd_exec_metric_exception_resolution_time_month_dscope";
const SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE: &str = r#"WITH visible_tasks AS (
          SELECT t.* FROM staff_tasks t WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state='completed' AND t.due_at<t.updated_at
        AND t.updated_at>=? AND t.updated_at<? AND TRUE
        ), grouped AS (
          SELECT to_char(to_timestamp(t.updated_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') label,
            ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (t.updated_at-t.due_at)::double precision))::bigint::text value
          FROM visible_tasks t GROUP BY 1
        ), overall AS (
          SELECT count(*)::text count_value,
            COALESCE(ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (updated_at-due_at)::double precision))::bigint,0)::text total
          FROM visible_tasks
        )
        SELECT grouped.label,grouped.value,overall.total,overall.count_value FROM overall LEFT JOIN grouped ON TRUE ORDER BY grouped.label"#;
const READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE, sql: SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE: &str = "operations_rd_exec_metric_exception_resolution_time_default_bscope";
const SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE: &str = r#"WITH visible_tasks AS (
          SELECT t.* FROM staff_tasks t WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state='completed' AND t.due_at<t.updated_at
        AND t.updated_at>=? AND t.updated_at<? AND TRUE
        ), grouped AS (
          SELECT 'Median overdue time to completion' label,
            ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (t.updated_at-t.due_at)::double precision))::bigint::text value
          FROM visible_tasks t GROUP BY 1
        ), overall AS (
          SELECT count(*)::text count_value,
            COALESCE(ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (updated_at-due_at)::double precision))::bigint,0)::text total
          FROM visible_tasks
        )
        SELECT grouped.label,grouped.value,overall.total,overall.count_value FROM overall LEFT JOIN grouped ON TRUE ORDER BY grouped.label"#;
const READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE, sql: SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE: &str = "operations_rd_exec_metric_exception_resolution_time_default_dscope";
const SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE: &str = r#"WITH visible_tasks AS (
          SELECT t.* FROM staff_tasks t WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state='completed' AND t.due_at<t.updated_at
        AND t.updated_at>=? AND t.updated_at<? AND TRUE
        ), grouped AS (
          SELECT 'Median overdue time to completion' label,
            ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (t.updated_at-t.due_at)::double precision))::bigint::text value
          FROM visible_tasks t GROUP BY 1
        ), overall AS (
          SELECT count(*)::text count_value,
            COALESCE(ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (updated_at-due_at)::double precision))::bigint,0)::text total
          FROM visible_tasks
        )
        SELECT grouped.label,grouped.value,overall.total,overall.count_value FROM overall LEFT JOIN grouped ON TRUE ORDER BY grouped.label"#;
const READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE, sql: SQL_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_status_bscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE: &str = r#"SELECT t.state label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_status_dscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE: &str = r#"SELECT t.state label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_branch_bscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.branch_id AND n.company_id=t.company_id),'Company-wide') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_branch_dscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.branch_id AND n.company_id=t.company_id),'Company-wide') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_department_bscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.department_id AND n.company_id=t.company_id),'No department') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_department_dscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.department_id AND n.company_id=t.company_id),'No department') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_default_bscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE: &str = r#"SELECT 'Overdue operational tasks' label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE: &str = "operations_rd_exec_metric_open_operations_exceptions_default_dscope";
const SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE: &str = r#"SELECT 'Overdue operational tasks' label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE, sql: SQL_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE, bind_count: 23, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE: &str = "operations_rd_exec_metric_operations_escalations_status_bscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE: &str = r#"SELECT t.state label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE: &str = "operations_rd_exec_metric_operations_escalations_status_dscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE: &str = r#"SELECT t.state label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE: &str = "operations_rd_exec_metric_operations_escalations_branch_bscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.branch_id AND n.company_id=t.company_id),'Company-wide') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE: &str = "operations_rd_exec_metric_operations_escalations_branch_dscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.branch_id AND n.company_id=t.company_id),'Company-wide') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE: &str = "operations_rd_exec_metric_operations_escalations_department_bscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.department_id AND n.company_id=t.company_id),'No department') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE: &str = "operations_rd_exec_metric_operations_escalations_department_dscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE: &str = r#"SELECT COALESCE((SELECT n.display_name FROM (SELECT "id","kind","slug","display_name","parent_id","company_id","branch_id","status","hierarchy_revision" FROM organization_nodes) n WHERE n.id=t.department_id AND n.company_id=t.company_id),'No department') label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE: &str = "operations_rd_exec_metric_operations_escalations_default_bscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE: &str = r#"SELECT 'Overdue escalations sent to current reader' label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.branch_id IS NULL OR ?::text IS NULL OR p.branch_id=?))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE, bind_count: 24, scope: "holding" };

pub const RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE: &str = "operations_rd_exec_metric_operations_escalations_default_dscope";
const SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE: &str = r#"SELECT 'Overdue escalations sent to current reader' label,count(*)::text value FROM staff_tasks t
        WHERE t.company_id=? AND (?::text IS NULL OR t.branch_id=?) AND (?::text IS NULL OR t.department_id=?)
      AND (
    iam_same_person(t.creator_user_id,?,t.company_id)
    OR iam_same_person(t.assignee_user_id,?,t.company_id)
    OR iam_same_person((SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id
      AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>?
      ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1,?,t.company_id)
    OR EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) sp WHERE sp.id=t.project_id AND sp.company_id=t.company_id
      AND iam_same_person(sp.owner_user_id,?,t.company_id))
    OR EXISTS(SELECT 1 FROM (SELECT "project_id","user_id","added_by","created_at" FROM staff_project_members) pm WHERE pm.project_id=t.project_id AND pm.user_id=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.start_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM erpx_json_each(t.completion_approvers_json) WHERE value=?)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=t.id AND ai.company_id=t.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,?,ai.company_id)))
  )
      AND (NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ox WHERE ox.task_id=t.id)
        OR EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) o JOIN (SELECT "id","kind","author_id","author_name","company_id","branch_id","body","linked_module","linked_record_id","linked_record_label","state","version","last_command_id","created_at","updated_at","department_id","mentions_json","content_json","audience_kind","purpose","edited_at","retracted_at","audience_id","rich_content_json" FROM social_posts) p ON p.id=o.post_id
          WHERE o.task_id=t.id AND p.company_id=? AND p.state='published' AND EXISTS(SELECT 1 FROM assignments a WHERE a.user_id=? AND a.company_id=p.company_id AND a.revoked_at IS NULL AND a.valid_from<=? AND a.valid_until>? AND (
    (p.branch_id IS NULL AND p.department_id IS NULL)
    OR (p.department_id IS NOT NULL AND a.scope_kind='department' AND a.scope_node_id=p.department_id)
    OR (p.department_id IS NULL AND p.branch_id IS NOT NULL AND (
      a.scope_kind='holding'
      OR (a.scope_kind='branch' AND a.scope_node_id=p.branch_id)
      OR (a.scope_kind='department' AND EXISTS(SELECT 1 FROM organization_nodes n WHERE n.id=a.scope_node_id AND n.company_id=a.company_id AND n.branch_id=p.branch_id))
    ))
  ) AND (
    p.audience_kind IS NULL OR p.audience_kind IN ('company','branch','department')
    OR (p.audience_kind='participants' AND EXISTS(
      SELECT 1 FROM social_post_participants sp WHERE sp.post_id=p.id AND sp.user_id=a.user_id))
    OR (p.audience_kind='team' AND EXISTS(
      SELECT 1 FROM messaging_teams mt JOIN messaging_team_members mm ON mm.team_id=mt.id
      WHERE mt.id=p.audience_id AND mt.company_id=p.company_id
      AND NOT mt.organization_managed AND mm.user_id=a.user_id))
    OR (p.audience_kind='project' AND EXISTS(
      SELECT 1 FROM staff_projects pr WHERE pr.id=p.audience_id AND pr.company_id=p.company_id
      AND (pr.owner_user_id=a.user_id OR EXISTS(
        SELECT 1 FROM staff_project_members pm WHERE pm.project_id=pr.id AND pm.user_id=a.user_id))))
  ) AND (NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record') OR a.id=?::text)
  AND (p.purpose<>'handover' OR NOT EXISTS(
    SELECT 1 FROM (SELECT "post_id","ordinal","source_kind","source_id" FROM social_post_sources) hs WHERE hs.post_id=p.id AND (
      (hs.source_kind='staff_task' AND NOT EXISTS(
        SELECT 1 FROM staff_tasks ht WHERE ht.id=hs.source_id AND ht.company_id=p.company_id
          AND NOT EXISTS(SELECT 1 FROM (SELECT "post_id","task_id","source_version","source_hash","ai_draft_id","created_by","created_at" FROM social_task_origins) ho WHERE ho.task_id=ht.id)
          AND (iam_same_person(ht.creator_user_id,a.user_id,ht.company_id)
    OR iam_same_person(ht.assignee_user_id,a.user_id,ht.company_id)
    OR EXISTS(SELECT 1 FROM staff_task_delegations hd WHERE hd.task_id=ht.id
      AND hd.company_id=ht.company_id AND hd.status='active'
      AND hd.starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND hd.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(hd.delegate_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=ht.project_id
      AND hp.company_id=ht.company_id AND iam_same_person(hp.owner_user_id,a.user_id,ht.company_id))
    OR EXISTS(SELECT 1 FROM staff_projects hpm JOIN staff_project_members hm ON hm.project_id=hpm.id
      WHERE hpm.id=ht.project_id AND hpm.company_id=ht.company_id AND hm.user_id=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.start_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM erpx_json_each(ht.completion_approvers_json) WHERE value=a.user_id)
    OR EXISTS(SELECT 1 FROM approval_instances ai JOIN approval_steps ast ON ast.instance_id=ai.id WHERE ai.record_type='task' AND ai.record_id=ht.id AND ai.company_id=ht.company_id AND EXISTS(SELECT 1 FROM (SELECT ast.approver_user_id user_id UNION SELECT value FROM erpx_json_each(COALESCE(ast.approver_pool_json,'[]'))) participant WHERE iam_same_person(participant.user_id,a.user_id,ai.company_id))))))
      OR (hs.source_kind='staff_project' AND NOT EXISTS(SELECT 1 FROM staff_projects hp WHERE hp.id=hs.source_id AND hp.company_id=p.company_id
          AND (iam_same_person(hp.owner_user_id,a.user_id,hp.company_id)
            OR EXISTS(SELECT 1 FROM staff_project_members hm WHERE hm.project_id=hp.id AND hm.user_id=a.user_id))))
    ))) AND NOT EXISTS(SELECT 1 FROM social_post_sources ps WHERE ps.post_id=p.id AND ps.source_kind='pms_record'
    AND NOT EXISTS(SELECT 1 FROM (SELECT r.id,r.property_id,r.kind,r.data_json::jsonb data,r.version,r.updated_at,
    p.company_id,p.branch_id,p.name property_name,p.business_date
  FROM pms_records r JOIN pms_properties p ON p.id=r.property_id
  UNION ALL
  SELECT t.id,t.property_id,'transfer',jsonb_build_object('state',t.state,'recordedBy',t.recorded_by,
    'guestAccountId',t.guest_account_id),t.version,t.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_transfer_requests t JOIN pms_properties p ON p.id=t.property_id AND p.company_id=t.company_id
  UNION ALL
  SELECT c.id,c.property_id,'correction',jsonb_build_object('state',c.status,'requestedBy',c.requested_by,
    'guestAccountId',c.guest_account_id),c.version,c.updated_at,p.company_id,p.branch_id,p.name,p.business_date
  FROM pms_charge_corrections c JOIN pms_properties p ON p.id=c.property_id AND p.company_id=c.company_id) pr WHERE pr.id=ps.source_id
      AND pr.company_id=p.company_id AND EXISTS(SELECT 1 FROM assignments pa WHERE pa.user_id=a.user_id AND pa.company_id=pr.company_id
    AND pa.id=a.id
    AND pa.revoked_at IS NULL AND iam_assignment_active(pa.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(pa.user_id,pa.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND pa.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND pa.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint
    AND (pa.scope_kind='holding' OR (pa.scope_kind='branch' AND pa.scope_node_id=pr.branch_id))
    AND EXISTS(SELECT 1 FROM organization_nodes pn WHERE pn.id=pr.branch_id AND pn.company_id=pr.company_id AND pn.status='active')
    AND (iam_role_allows(pa.role,pa.company_id,'pms.read') OR (iam_role_allows(pa.role,pa.company_id,'finance.read') AND pr.kind IN ('guest_account','transfer'))) AND (
      (pr.kind IN ('room','task','block') AND (iam_role_allows(pa.role,pa.company_id,'pms.housekeeping') OR iam_role_allows(pa.role,pa.company_id,'pms.inspect') OR iam_role_allows(pa.role,pa.company_id,'pms.maintenance')))
      OR (pr.kind IN ('stay','reservation') AND (iam_role_allows(pa.role,pa.company_id,'pms.frontdesk') OR iam_role_allows(pa.role,pa.company_id,'pms.reservations') OR iam_role_allows(pa.role,pa.company_id,'pms.cashier')))
      OR (pr.kind='guest_account' AND (iam_role_allows(pa.role,pa.company_id,'pms.cashier') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
      OR (pr.kind IN ('refund','correction') AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'requestedBy'=pa.user_id)))
      OR (pr.kind='transfer' AND (iam_role_allows(pa.role,pa.company_id,'finance.approve') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'recordedBy'=pa.user_id)))
      OR (pr.kind='shift' AND (iam_role_allows(pa.role,pa.company_id,'pms.approve') OR iam_role_allows(pa.role,pa.company_id,'pms.audit') OR (iam_role_allows(pa.role,pa.company_id,'pms.cashier') AND pr.data->>'userId'=pa.user_id)))
      OR (pr.kind='night' AND (iam_role_allows(pa.role,pa.company_id,'pms.audit') OR iam_role_allows(pa.role,pa.company_id,'pms.reports')))
    ))))) AND (p.department_id=? OR (p.department_id IS NULL AND (p.branch_id IS NULL OR p.branch_id=?))))) AND t.state NOT IN ('completed','cancelled') AND t.due_at<? AND EXISTS(SELECT 1 FROM (SELECT "id","company_id","user_id","record_type","record_id","record_version","message","created_at","read_at" FROM staff_notifications) n
        WHERE n.company_id=t.company_id AND n.user_id=? AND n.record_type='staff_task_alert'
          AND n.record_id=t.id AND n.record_version=t.version
          AND n.id LIKE 'staff-task-alert-overdue-%') AND TRUE GROUP BY 1 ORDER BY 1"#;
const READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE: NativeReadStatement = NativeReadStatement { kind: RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE, sql: SQL_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE, bind_count: 24, scope: "holding" };

/// Native successor of the TypeScript `record-purchases` routine project-history
/// probe (`workMetricHistoryAccess`, both owners unenforced: literal TRUE scope). The owner plans the exact composed
/// literal; the caller executes it on its open unit with the unchanged
/// `[company_id, ...routineScope.args]` bind and takes `.first()` truthiness
/// exactly as the retired prepare did.
pub const RD_METRIC_ROUTINE_PROJECT_PROBE_TRUE: &str = "operations_rd_metric_routine_project_probe_true";
const SQL_METRIC_ROUTINE_PROJECT_PROBE_TRUE: &str = r#"SELECT 1 FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NOT NULL AND TRUE LIMIT 1"#;
const READ_METRIC_ROUTINE_PROJECT_PROBE_TRUE: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ROUTINE_PROJECT_PROBE_TRUE, sql: SQL_METRIC_ROUTINE_PROJECT_PROBE_TRUE, bind_count: 1, scope: "holding" };

/// Native successor of the TypeScript `record-purchases` routine project-history
/// probe (`workMetricHistoryAccess`, Work enforced only, authority actor). The owner plans the exact composed
/// literal; the caller executes it on its open unit with the unchanged
/// `[company_id, ...routineScope.args]` bind and takes `.first()` truthiness
/// exactly as the retired prepare did.
pub const RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH: &str = "operations_rd_metric_routine_project_probe_work_auth";
const SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH: &str = r#"SELECT 1 FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NOT NULL AND EXISTS(WITH routine_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM routine_source_clock CROSS JOIN (SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE t.company_id=workforce_actor_scope.company_id AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND TRUE AND (t.published=1 OR t.creator_user_id=? OR EXISTS(SELECT 1 FROM assignments routine_owner WHERE routine_owner.id=? AND routine_owner.company_id=t.company_id AND routine_owner.scope_kind='holding' AND iam_role_allows(routine_owner.role,routine_owner.company_id,'manage_erpx.access')))) AND CASE WHEN t.project_id IS NULL THEN ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work-routines' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='work' AND parent.package_version IN (1)))) ELSE EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) routine_project WHERE routine_project.id=t.project_id AND routine_project.company_id=t.company_id) END) LIMIT 1"#;
const READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH, sql: SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH, bind_count: 28, scope: "holding" };

/// Native successor of the TypeScript `record-purchases` routine project-history
/// probe (`workMetricHistoryAccess`, Work enforced only, authority+HR actor). The owner plans the exact composed
/// literal; the caller executes it on its open unit with the unchanged
/// `[company_id, ...routineScope.args]` bind and takes `.first()` truthiness
/// exactly as the retired prepare did.
pub const RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR: &str = "operations_rd_metric_routine_project_probe_work_auth_hr";
const SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR: &str = r#"SELECT 1 FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NOT NULL AND EXISTS(WITH routine_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM routine_source_clock CROSS JOIN (SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE t.company_id=workforce_actor_scope.company_id AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND TRUE AND (t.published=1 OR t.creator_user_id=? OR EXISTS(SELECT 1 FROM assignments routine_owner WHERE routine_owner.id=? AND routine_owner.company_id=t.company_id AND routine_owner.scope_kind='holding' AND iam_role_allows(routine_owner.role,routine_owner.company_id,'manage_erpx.access')))) AND CASE WHEN t.project_id IS NULL THEN ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work-routines' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='work' AND parent.package_version IN (1)))) ELSE EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) routine_project WHERE routine_project.id=t.project_id AND routine_project.company_id=t.company_id) END) LIMIT 1"#;
const READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR, sql: SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR, bind_count: 32, scope: "holding" };

/// Native successor of the TypeScript `record-purchases` routine project-history
/// probe (`workMetricHistoryAccess`, Projects enforced only, authority actor). The owner plans the exact composed
/// literal; the caller executes it on its open unit with the unchanged
/// `[company_id, ...routineScope.args]` bind and takes `.first()` truthiness
/// exactly as the retired prepare did.
pub const RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH: &str = "operations_rd_metric_routine_project_probe_project_auth";
const SQL_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH: &str = r#"SELECT 1 FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NOT NULL AND EXISTS(WITH routine_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM routine_source_clock CROSS JOIN (SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE t.company_id=workforce_actor_scope.company_id AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND TRUE AND (t.published=1 OR t.creator_user_id=? OR EXISTS(SELECT 1 FROM assignments routine_owner WHERE routine_owner.id=? AND routine_owner.company_id=t.company_id AND routine_owner.scope_kind='holding' AND iam_role_allows(routine_owner.role,routine_owner.company_id,'manage_erpx.access')))) AND CASE WHEN t.project_id IS NULL THEN TRUE ELSE EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) routine_project WHERE routine_project.id=t.project_id AND routine_project.company_id=t.company_id AND iam_role_allows(?,t.company_id,'records.read') AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1)))) END) LIMIT 1"#;
const READ_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH, sql: SQL_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH, bind_count: 29, scope: "holding" };

/// Native successor of the TypeScript `record-purchases` routine project-history
/// probe (`workMetricHistoryAccess`, Projects enforced only, authority+HR actor). The owner plans the exact composed
/// literal; the caller executes it on its open unit with the unchanged
/// `[company_id, ...routineScope.args]` bind and takes `.first()` truthiness
/// exactly as the retired prepare did.
pub const RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR: &str = "operations_rd_metric_routine_project_probe_project_auth_hr";
const SQL_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR: &str = r#"SELECT 1 FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NOT NULL AND EXISTS(WITH routine_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM routine_source_clock CROSS JOIN (SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE t.company_id=workforce_actor_scope.company_id AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND TRUE AND (t.published=1 OR t.creator_user_id=? OR EXISTS(SELECT 1 FROM assignments routine_owner WHERE routine_owner.id=? AND routine_owner.company_id=t.company_id AND routine_owner.scope_kind='holding' AND iam_role_allows(routine_owner.role,routine_owner.company_id,'manage_erpx.access')))) AND CASE WHEN t.project_id IS NULL THEN TRUE ELSE EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) routine_project WHERE routine_project.id=t.project_id AND routine_project.company_id=t.company_id AND iam_role_allows(?,t.company_id,'records.read') AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1)))) END) LIMIT 1"#;
const READ_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR, sql: SQL_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR, bind_count: 33, scope: "holding" };

/// Native successor of the TypeScript `record-purchases` routine project-history
/// probe (`workMetricHistoryAccess`, both enforced, authority actor). The owner plans the exact composed
/// literal; the caller executes it on its open unit with the unchanged
/// `[company_id, ...routineScope.args]` bind and takes `.first()` truthiness
/// exactly as the retired prepare did.
pub const RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH: &str = "operations_rd_metric_routine_project_probe_work_project_auth";
const SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH: &str = r#"SELECT 1 FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NOT NULL AND EXISTS(WITH routine_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM routine_source_clock CROSS JOIN (SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE t.company_id=workforce_actor_scope.company_id AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND TRUE AND (t.published=1 OR t.creator_user_id=? OR EXISTS(SELECT 1 FROM assignments routine_owner WHERE routine_owner.id=? AND routine_owner.company_id=t.company_id AND routine_owner.scope_kind='holding' AND iam_role_allows(routine_owner.role,routine_owner.company_id,'manage_erpx.access')))) AND CASE WHEN t.project_id IS NULL THEN ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work-routines' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='work' AND parent.package_version IN (1)))) ELSE EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) routine_project WHERE routine_project.id=t.project_id AND routine_project.company_id=t.company_id AND iam_role_allows(?,t.company_id,'records.read') AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1)))) END) LIMIT 1"#;
const READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH, sql: SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH, bind_count: 29, scope: "holding" };

/// Native successor of the TypeScript `record-purchases` routine project-history
/// probe (`workMetricHistoryAccess`, both enforced, authority+HR actor). The owner plans the exact composed
/// literal; the caller executes it on its open unit with the unchanged
/// `[company_id, ...routineScope.args]` bind and takes `.first()` truthiness
/// exactly as the retired prepare did.
pub const RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR: &str = "operations_rd_metric_routine_project_probe_work_project_auth_hr";
const SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR: &str = r#"SELECT 1 FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NOT NULL AND EXISTS(WITH routine_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM routine_source_clock CROSS JOIN (SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE t.company_id=workforce_actor_scope.company_id AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND TRUE AND (t.published=1 OR t.creator_user_id=? OR EXISTS(SELECT 1 FROM assignments routine_owner WHERE routine_owner.id=? AND routine_owner.company_id=t.company_id AND routine_owner.scope_kind='holding' AND iam_role_allows(routine_owner.role,routine_owner.company_id,'manage_erpx.access')))) AND CASE WHEN t.project_id IS NULL THEN ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='work-routines' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='work' AND parent.package_version IN (1)))) ELSE EXISTS(SELECT 1 FROM (SELECT "id","company_id","branch_id","department_id","title","description","owner_user_id","version","created_at","updated_at","lifecycle_status" FROM staff_projects) routine_project WHERE routine_project.id=t.project_id AND routine_project.company_id=t.company_id AND iam_role_allows(?,t.company_id,'records.read') AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=t.company_id AND starts_at<=routine_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=t.company_id AND retained_at<=routine_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='projects' AND purchase.package_version=1)))) END) LIMIT 1"#;
const READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR: NativeReadStatement = NativeReadStatement { kind: RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR, sql: SQL_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR, bind_count: 33, scope: "holding" };

const READS: &[NativeReadStatement] = &[
    READ_APP_UPLOAD_TASK_STATE,
    READ_FLOW_DEFINITIONS_DELEGATION,
    READ_BETA_MANAGEMENT_TASK_COMPANY,
    READ_BETA_MANAGEMENT_TASK_FILE_OWNER,
    READ_ROUTINE_TEMPLATE_SCHEDULES,
    READ_FIELD_EXCEPTION,
    READ_FIELD_POLICY,
    READ_LEGACY_ROUTINE_TEMPLATES,
    READ_OPERATIONS_QUEUE_POLICIES,
    READ_OPERATIONS_EXCEPTION_EVENTS,
    READ_RECORD_TASK_PROJECT,
    READ_WORK_TASK_SOURCE,
    READ_TASK_ATTACHMENT_ASSIGNEE,
    READ_WORK_TASK_ALERT_SOURCE,
    READ_WORK_TASK_IMAGE,
    READ_WORK_TASK_ALERT_IMAGE,
    READ_HANDOVER_RECOVERY_RECEIPT,
    READ_WORKFLOW_DOCUMENT_DETAIL,
    READ_WORKFLOW_DOCUMENT_PAGE,
    READ_WORK_TASK_REPLAY_RECEIPT,
    READ_ATTACHMENT_OWNER_SCOPE,
    READ_TASK_DETAIL_ATTACHMENTS,
    READ_TASK_ATTACHMENT_PURCHASE_WITNESS,
    READ_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED,
    READ_WORK_OPERATIONS_PACKAGE_OBLIGATIONS,
    READ_STAFF_PEOPLE,
    READ_ROSTER_STAFF_PEOPLE,
    READ_PROJECT_STRUCTURE_TASKS,
    READ_PUBLISH_HANDOVER_ACCESSIBLE,
    READ_TASK_ATTACHMENT_IMAGE,
    READ_WORK_TASK_REFERENCES_IMAGE,
    READ_GUARD_STAFF_TASK_VERSION,
    READ_GUARD_POLICY_VERSION,
    READ_GUARD_POLICY_VERSION_DRAFT,
    READ_GUARD_TASK_SOURCE_READ,
    READ_GUARD_TASK_VERSION_STATES_DRAFT,
    READ_GUARD_TASK_VERSION_STATES_REVISION,
    READ_WORKFORCE_ACTOR_SCOPE_BASE,
    READ_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
    READ_WORKFORCE_ACTOR_SCOPE_HR,
    READ_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
    READ_GUARD_WORKFORCE_ACTOR_SCOPE_BASE,
    READ_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
    READ_GUARD_WORKFORCE_ACTOR_SCOPE_HR,
    READ_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
    READ_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE,
    READ_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY,
    READ_WORKFORCE_ACTOR_SCOPE_FEATURE_HR,
    READ_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR,
    READ_EXEC_METRIC_MY_TASKS,
    READ_EXEC_METRIC_ROUTINES,
    READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE,
    READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE,
    READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE,
    READ_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE,
    READ_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE,
    READ_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE,
    READ_METRIC_ROUTINE_PROJECT_PROBE_TRUE,
    READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH,
    READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR,
    READ_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH,
    READ_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR,
    READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH,
    READ_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR,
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

    fn fnv(value: &str) -> u64 {
        value.bytes().fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        })
    }

    #[test]
    fn read_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_APP_UPLOAD_TASK_STATE).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_APP_UPLOAD_TASK_STATE));
        assert!(!is_read("operations_stmt_1"));
        assert!(read_statement("not_a_native_read").is_none());
    }

    #[test]
    fn the_task_projection_source_is_no_longer_a_plan_kind() {
        // The projection source is executed by the owner on its Holding pool
        // and returns typed rows. The plan facade must not serve it any more.
        assert!(read_statement("operations_rd_task_projection_source").is_none());
        assert!(!is_read("operations_rd_task_projection_source"));
    }

    #[test]
    fn app_upload_task_state_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_APP_UPLOAD_TASK_STATE).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_APP_UPLOAD_TASK_STATE));
    }

    #[test]
    fn app_upload_task_state_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_APP_UPLOAD_TASK_STATE).expect("read kind");
        assert_eq!(read.sql, "SELECT state FROM staff_tasks WHERE id=? AND company_id=?");
    }

    #[test]
    fn flow_definitions_delegation_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_FLOW_DEFINITIONS_DELEGATION).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(upper.contains("STAFF_TASK_DELEGATIONS"));
        assert!(upper.contains("DELEGATE_USER_ID"));
        assert!(is_read(RD_FLOW_DEFINITIONS_DELEGATION));
    }

    #[test]
    fn flow_definitions_delegation_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_FLOW_DEFINITIONS_DELEGATION).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT delegate_user_id FROM staff_task_delegations WHERE company_id=? AND task_id=? AND status='active' AND starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint ORDER BY created_at DESC,id DESC LIMIT 1"
        );
    }

    #[test]
    fn beta_management_task_company_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_BETA_MANAGEMENT_TASK_COMPANY).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BETA_MANAGEMENT_TASK_COMPANY));
    }

    #[test]
    fn beta_management_task_company_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_BETA_MANAGEMENT_TASK_COMPANY).expect("read kind");
        assert_eq!(read.sql, "SELECT company_id FROM staff_tasks WHERE id=?");
    }

    #[test]
    fn beta_management_task_file_owner_is_an_owner_planned_correlated_fragment() {
        let read = read_statement(RD_BETA_MANAGEMENT_TASK_FILE_OWNER).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("EXISTS("), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert!(upper.contains("STAFF_TASKS"));
        assert!(upper.contains("A.OWNER_ID"));
        assert_eq!(read.bind_count, 0);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BETA_MANAGEMENT_TASK_FILE_OWNER));
    }

    #[test]
    fn beta_management_task_file_owner_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_BETA_MANAGEMENT_TASK_FILE_OWNER).expect("read kind");
        assert_eq!(
            read.sql,
            "EXISTS(SELECT 1 FROM staff_tasks t WHERE t.id=a.owner_id AND t.company_id=?)"
        );
    }

    #[test]
    fn routine_template_schedules_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_ROUTINE_TEMPLATE_SCHEDULES).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_ROUTINE_TEMPLATE_SCHEDULES));
    }

    #[test]
    fn routine_template_schedules_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_ROUTINE_TEMPLATE_SCHEDULES).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT * FROM routine_schedules WHERE template_id=? AND company_id=? ORDER BY created_at"
        );
    }

    #[test]
    fn field_command_owner_plans_are_holding_scoped_and_ledger_free() {
        for kind in [RD_FIELD_EXCEPTION, RD_FIELD_POLICY] {
            let read = read_statement(kind).expect("read kind");
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT"), "{}", read.kind);
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("UPDATE"));
            assert!(!upper.contains("DELETE"));
            assert_eq!(read.bind_count, 2);
            assert_eq!(read.sql.matches('?').count(), 2);
            assert_eq!(read.scope, "holding");
            assert!(is_read(kind));
        }
    }

    #[test]
    fn field_command_owner_sql_matches_retired_typescript_literals() {
        let exception = read_statement(RD_FIELD_EXCEPTION).expect("read kind");
        assert_eq!(
            exception.sql,
            "SELECT source_kind FROM operations_exceptions WHERE id=? AND company_id=?"
        );
        let policy = read_statement(RD_FIELD_POLICY).expect("read kind");
        assert_eq!(
            policy.sql,
            "SELECT source_kinds_json FROM operations_queue_policies WHERE id=? AND company_id=?"
        );
    }

    #[test]
    fn legacy_routine_templates_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_LEGACY_ROUTINE_TEMPLATES).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 3);
        assert_eq!(read.sql.matches('?').count(), 3);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_LEGACY_ROUTINE_TEMPLATES));
    }

    #[test]
    fn legacy_routine_templates_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_LEGACY_ROUTINE_TEMPLATES).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT t.* FROM routine_templates t WHERE t.company_id=? AND t.project_id IS NULL AND (t.published=1 OR t.creator_user_id=? OR ?=1) ORDER BY t.id"
        );
    }

    #[test]
    fn operations_exceptions_plans_are_holding_scoped_and_ledger_free() {
        for kind in [RD_OPERATIONS_QUEUE_POLICIES, RD_OPERATIONS_EXCEPTION_EVENTS] {
            let read = read_statement(kind).expect("read kind");
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT"), "{}", read.kind);
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("UPDATE"));
            assert!(!upper.contains("DELETE"));
            assert_eq!(read.bind_count, 1);
            assert_eq!(read.sql.matches('?').count(), 1);
            assert_eq!(read.scope, "holding");
            assert!(is_read(kind));
        }
    }

    #[test]
    fn operations_exceptions_sql_matches_retired_typescript_literals() {
        let policies = read_statement(RD_OPERATIONS_QUEUE_POLICIES).expect("read kind");
        assert_eq!(
            policies.sql,
            "SELECT * FROM operations_queue_policies WHERE company_id=? AND NOT (jsonb_typeof(source_kinds_json::jsonb)='array' AND source_kinds_json::jsonb<>'[]'::jsonb AND source_kinds_json::jsonb <@ '\"field_service_order\"'::jsonb) ORDER BY area,revision DESC"
        );
        let events = read_statement(RD_OPERATIONS_EXCEPTION_EVENTS).expect("read kind");
        assert_eq!(
            events.sql,
            "SELECT * FROM operations_exception_events WHERE exception_id=? ORDER BY version"
        );
    }

    #[test]
    fn fixed_task_source_plans_are_holding_scoped_and_ledger_free() {
        for kind in [RD_RECORD_TASK_PROJECT, RD_WORK_TASK_SOURCE] {
            let read = read_statement(kind).expect("read kind");
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT"), "{}", read.kind);
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("UPDATE"));
            assert!(!upper.contains("DELETE"));
            assert_eq!(read.bind_count, 2);
            assert_eq!(read.sql.matches('?').count(), 2);
            assert_eq!(read.scope, "holding");
            assert!(is_read(kind));
        }
    }

    #[test]
    fn fixed_task_source_sql_matches_retired_typescript_literals() {
        let project = read_statement(RD_RECORD_TASK_PROJECT).expect("read kind");
        assert_eq!(
            project.sql,
            "SELECT project_id FROM staff_tasks WHERE id=? AND company_id=?"
        );
        let source = read_statement(RD_WORK_TASK_SOURCE).expect("read kind");
        assert_eq!(
            source.sql,
            "SELECT id,company_id,branch_id,department_id,creator_user_id,assignee_user_id,project_id,template_id,schedule_id,state,version FROM staff_tasks WHERE id=? AND company_id=?"
        );
    }

    #[test]
    fn task_attachment_assignee_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_TASK_ATTACHMENT_ASSIGNEE).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 3);
        assert_eq!(read.sql.matches('?').count(), 3);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_TASK_ATTACHMENT_ASSIGNEE));
    }

    #[test]
    fn task_attachment_assignee_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_TASK_ATTACHMENT_ASSIGNEE).expect("read kind");
        assert_eq!(read.sql, "SELECT iam_same_person(?,?,?) assigned");
    }

    #[test]
    fn work_task_alert_source_plan_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_WORK_TASK_ALERT_SOURCE).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT"), "{}", read.kind);
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 4);
        assert_eq!(read.sql.matches('?').count(), 4);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_WORK_TASK_ALERT_SOURCE));
    }

    #[test]
    fn work_task_alert_source_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_WORK_TASK_ALERT_SOURCE).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT t.id,t.company_id,t.project_id,t.template_id,t.version,t.title,t.due_at,t.assignee_user_id,t.creator_user_id,t.state,(SELECT sd.delegate_user_id FROM staff_task_delegations sd WHERE sd.task_id=t.id AND sd.company_id=t.company_id AND sd.status='active' AND sd.starts_at<=? AND sd.expires_at>? ORDER BY sd.created_at DESC,sd.id DESC LIMIT 1) delegate_user_id FROM staff_tasks t WHERE t.id=? AND t.company_id=?"
        );
    }

    #[test]
    fn work_task_image_plans_are_holding_scoped_and_ledger_free() {
        for kind in [RD_WORK_TASK_IMAGE, RD_WORK_TASK_ALERT_IMAGE] {
            let read = read_statement(kind).expect("read kind");
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT"), "{}", read.kind);
            assert!(!upper.contains("INSERT "));
            assert!(!upper.contains("UPDATE "));
            assert!(!upper.contains("DELETE "));
            assert_eq!(read.bind_count, 2);
            assert_eq!(read.sql.matches('?').count(), 2);
            assert_eq!(read.scope, "holding");
            assert!(is_read(kind));
        }
    }

    #[test]
    fn work_task_image_sql_matches_retired_typescript_literals() {
        let completed = read_statement(RD_WORK_TASK_IMAGE).expect("read kind");
        assert_eq!(
            completed.sql,
            "SELECT jsonb_build_object('task',to_jsonb(t)-'updated_at','template',(SELECT to_jsonb(template) FROM routine_templates template WHERE template.id=t.template_id AND template.company_id=t.company_id),'schedule',(SELECT to_jsonb(schedule) FROM routine_schedules schedule WHERE schedule.id=t.schedule_id AND schedule.company_id=t.company_id),'delegations',(SELECT jsonb_agg(to_jsonb(delegation) ORDER BY delegation.id) FROM staff_task_delegations delegation WHERE delegation.task_id=t.id AND delegation.company_id=t.company_id),'approvals',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(a),'steps',(SELECT jsonb_agg(to_jsonb(step) ORDER BY step.id) FROM (SELECT * FROM approval_steps)step WHERE step.instance_id=a.id),'decisions',(SELECT jsonb_agg(to_jsonb(decision) ORDER BY decision.id) FROM (SELECT * FROM approval_decisions)decision WHERE decision.instance_id=a.id)) ORDER BY a.id) FROM (SELECT * FROM approval_instances WHERE record_type='task')a WHERE a.record_id=t.id AND a.company_id=t.company_id))::text image FROM staff_tasks t WHERE t.id=? AND t.company_id=?"
        );
        let queued = read_statement(RD_WORK_TASK_ALERT_IMAGE).expect("read kind");
        assert_eq!(
            queued.sql,
            "SELECT jsonb_build_object('task',to_jsonb(t),'template',(SELECT to_jsonb(template) FROM routine_templates template WHERE template.id=t.template_id AND template.company_id=t.company_id),'schedule',(SELECT to_jsonb(schedule) FROM routine_schedules schedule WHERE schedule.id=t.schedule_id AND schedule.company_id=t.company_id),'delegations',(SELECT jsonb_agg(to_jsonb(delegation) ORDER BY delegation.id) FROM staff_task_delegations delegation WHERE delegation.task_id=t.id AND delegation.company_id=t.company_id),'approval',(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(instance),'steps',(SELECT jsonb_agg(to_jsonb(step) ORDER BY step.id) FROM (SELECT * FROM approval_steps) step WHERE step.instance_id=instance.id),'decisions',(SELECT jsonb_agg(to_jsonb(decision) ORDER BY decision.id) FROM (SELECT * FROM approval_decisions) decision WHERE decision.instance_id=instance.id)) ORDER BY instance.id) FROM (SELECT * FROM approval_instances WHERE record_type='task') instance WHERE instance.record_id=t.id AND instance.company_id=t.company_id))::text image FROM staff_tasks t WHERE t.id=? AND t.company_id=?"
        );
    }

    #[test]
    fn r51_plans_are_holding_scoped_and_ledger_free() {
        for (kind, binds) in [
            (RD_HANDOVER_RECOVERY_RECEIPT, 3),
            (RD_WORKFLOW_DOCUMENT_DETAIL, 2),
            (RD_WORKFLOW_DOCUMENT_PAGE, 2),
            (RD_WORK_TASK_REPLAY_RECEIPT, 3),
        ] {
            let read = read_statement(kind).expect("read kind");
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT"), "{}", read.kind);
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("UPDATE"));
            assert!(!upper.contains("DELETE"));
            assert_eq!(read.bind_count, binds, "{}", read.kind);
            assert_eq!(read.sql.matches('?').count(), binds, "{}", read.kind);
            assert_eq!(read.scope, "holding");
            assert!(is_read(kind));
        }
    }

    #[test]
    fn r51_sql_matches_retired_typescript_literals() {
        let receipt = read_statement(RD_HANDOVER_RECOVERY_RECEIPT).expect("read kind");
        assert_eq!(
            receipt.sql,
            "SELECT 1 FROM command_receipts WHERE command_id IN(?,?) UNION ALL SELECT 1 FROM social_post_drafts WHERE id=?"
        );
        assert_eq!(receipt.sql.matches("SELECT ").count(), 2);
        let detail = read_statement(RD_WORKFLOW_DOCUMENT_DETAIL).expect("read kind");
        assert_eq!(detail.sql, "SELECT * FROM staff_tasks WHERE company_id=? AND id=?");
        let page = read_statement(RD_WORKFLOW_DOCUMENT_PAGE).expect("read kind");
        assert_eq!(
            page.sql,
            "SELECT * FROM staff_tasks WHERE company_id=? AND id>? ORDER BY id LIMIT 100"
        );
        let replay = read_statement(RD_WORK_TASK_REPLAY_RECEIPT).expect("read kind");
        assert_eq!(
            replay.sql,
            "SELECT operation FROM command_receipts WHERE command_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?"
        );
    }

    #[test]
    fn r51_registry_grows_by_four_read_kinds() {
        // The projection source moved to the data-returning owner route, so the
        // plan registry no longer carries it.
        assert_eq!(READS.len(), 78);
        for kind in [
            RD_HANDOVER_RECOVERY_RECEIPT,
            RD_WORKFLOW_DOCUMENT_DETAIL,
            RD_WORKFLOW_DOCUMENT_PAGE,
            RD_WORK_TASK_REPLAY_RECEIPT,
        ] {
            assert_eq!(READS.iter().filter(|read| read.kind == kind).count(), 1);
        }
    }

    #[test]
    fn r62_attachment_owner_scope_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_ATTACHMENT_OWNER_SCOPE).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT company_id,branch_id,department_id,version FROM staff_tasks WHERE id=?"
        );
        assert_eq!(read.sql.matches("SELECT ").count(), 1);
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert_eq!(READS.iter().filter(|r| r.kind == RD_ATTACHMENT_OWNER_SCOPE).count(), 1);
        assert!(is_read(RD_ATTACHMENT_OWNER_SCOPE));
    }

    #[test]
    fn r11_task_detail_attachments_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_TASK_DETAIL_ATTACHMENTS).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT id,original_name,bytes,media_type FROM (SELECT \"id\",\"upload_id\",\"owner_type\",\"owner_id\",\"purpose\",\"object_key\",\"revision\",\"original_name\",\"media_type\",\"bytes\",\"checksum_sha256\",\"created_by\",\"legal_hold\",\"created_at\",\"revoked_at\",\"company_id\",\"detected_media_type\",\"source_state\",\"scanned_at\",\"scanner_definition_at\",\"preview_object_key\",\"preview_media_type\",\"preview_checksum_sha256\",\"preview_bytes\",\"destroyed_at\",\"legacy_sanitized_only\" FROM attachments) attachments WHERE owner_type='staff_task' AND owner_id=? AND revoked_at IS NULL ORDER BY created_at"
        );
        assert_eq!(read.sql.matches("SELECT ").count(), 2);
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert_eq!(READS.iter().filter(|r| r.kind == RD_TASK_DETAIL_ATTACHMENTS).count(), 1);
        assert!(is_read(RD_TASK_DETAIL_ATTACHMENTS));
    }

    #[test]
    fn r11b_task_attachment_purchase_witness_variants_are_owner_planned() {
        let ordinary = read_statement(RD_TASK_ATTACHMENT_PURCHASE_WITNESS).expect("read kind");
        let owned = read_statement(RD_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED).expect("read kind");
        for read in [ordinary, owned] {
            assert_eq!(read.bind_count, 2);
            assert_eq!(read.sql.matches('?').count(), 2);
            assert_eq!(read.sql.matches("SELECT ").count(), 30);
            assert_eq!(read.scope, "holding");
            assert!(read.sql.starts_with("SELECT t.id,t.company_id,t.branch_id,t.department_id,t.project_id,t.state,t.creator_user_id,t.assignee_user_id,t.template_id,social.work_social,\n jsonb_build_object('task',to_jsonb(t)-'version'-'updated_at"));
            assert!(read.sql.ends_with("WHERE t.id=? AND t.company_id=?"));
            assert!(is_read(read.kind));
        }
        assert!(ordinary.sql.contains("to_jsonb(t)-'version'-'updated_at',\n 'template'"));
        assert!(owned.sql.contains("to_jsonb(t)-'version'-'updated_at'-'state'-'completion_note'-'blocked_reason',\n 'template'"));
        assert_eq!(READS.iter().filter(|r| r.kind == RD_TASK_ATTACHMENT_PURCHASE_WITNESS).count(), 1);
        assert_eq!(READS.iter().filter(|r| r.kind == RD_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED).count(), 1);
    }
    #[test]
    fn r13_work_operations_package_obligations_is_holding_scoped_and_ledger_free() {
        let read = read_statement(RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS).expect("read kind");
        let upper = read.sql.to_ascii_uppercase();
        assert!(upper.starts_with("WITH SCOPE AS(SELECT "));
        assert!(!upper.contains("INSERT"));
        assert!(!upper.contains("UPDATE"));
        assert!(!upper.contains("DELETE"));
        assert_eq!(read.bind_count, 4);
        assert_eq!(read.sql.matches('?').count(), 4);
        assert_eq!(read.sql.matches("SELECT ").count(), 42);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS));
        assert_eq!(
            READS
                .iter()
                .filter(|r| r.kind == RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS)
                .count(),
            1
        );
    }

    #[test]
    fn r13_work_operations_package_obligations_sql_matches_retired_typescript_literal() {
        let read = read_statement(RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS).expect("read kind");
        assert!(read.sql.starts_with("WITH scope AS(SELECT ?::text company_id,?::text package_id,?::bigint now_ms,to_char(to_timestamp(?::bigint/1000.0) AT TIME ZONE 'UTC','YYYY-MM-DD') today),"));
        assert!(read.sql.ends_with(") SELECT kind,id,version,state,image,COALESCE(pending,true) pending FROM facts ORDER BY kind,id"));
        for arm in ["'task'", "'template'", "'schedule'", "'delegation'", "'approval'", "'orphan-task-approval'", "'approval-step'", "'approval-decision'", "'pause'", "'exception'"] {
            assert!(read.sql.contains(arm), "{arm}");
        }
        assert!(read.sql.contains("FROM (SELECT * FROM staff_tasks)t CROSS JOIN scope"));
        assert!(read.sql.contains("LOCK TABLE") == false);
    }


    #[test]
    fn read_guards_are_closed_exists_predicates() {
        for (kind, sql, binds) in [
            (
                RD_GUARD_STAFF_TASK_VERSION,
                "EXISTS(SELECT 1 FROM staff_tasks WHERE id=? AND company_id=? AND version=?)",
                3,
            ),
            (
                RD_GUARD_POLICY_VERSION,
                "EXISTS(SELECT 1 FROM operations_queue_policies WHERE id=? AND company_id=? AND version=? AND status=?)",
                4,
            ),
            (
                RD_GUARD_POLICY_VERSION_DRAFT,
                "EXISTS(SELECT 1 FROM operations_queue_policies WHERE id=? AND company_id=? AND version=? AND status=? AND NOT iam_same_person(created_by,?,company_id))",
                5,
            ),
        ] {
            let read = read_statement(kind).expect("guard kind");
            assert_eq!(read.sql, sql, "{kind}");
            assert_eq!(read.bind_count, binds, "{kind}");
            assert_eq!(read.sql.matches('?').count(), binds, "{kind}");
            assert_eq!(read.scope, "holding");
            assert!(read.sql.starts_with("EXISTS(SELECT 1 "), "{kind}");
            assert!(!read.sql.contains("LOCK TABLE"), "{kind}");
            assert_eq!(READS.iter().filter(|r| r.kind == kind).count(), 1);
        }
    }

    #[test]
    fn fixed_reads_keep_the_retired_typescript_bytes() {
        for (kind, hash, len, binds) in [
            (
                RD_STAFF_PEOPLE,
                0xaf54ad873dd4650d,
                2436,
                8,
            ),
            (
                RD_ROSTER_STAFF_PEOPLE,
                0xc7ba5dee898673bb,
                2249,
                6,
            ),
            (
                RD_PROJECT_STRUCTURE_TASKS,
                0x89df5afdb0936ec9,
                241,
                2,
            ),
            (
                RD_PUBLISH_HANDOVER_ACCESSIBLE,
                0x814a3f684ca4747e,
                1645,
                3,
            ),
            (
                RD_TASK_ATTACHMENT_IMAGE,
                0x17847f208d267258,
                5527,
                2,
            ),
            (
                RD_WORK_TASK_REFERENCES_IMAGE,
                0x8e4c4671bf834d75,
                216,
                4,
            ),
        ] {
            let read = read_statement(kind).expect("fixed read kind");
            assert_eq!(fnv(read.sql), hash, "{kind}");
            assert_eq!(read.sql.len(), len, "{kind}");
            assert_eq!(read.bind_count, binds, "{kind}");
            assert_eq!(read.sql.matches('?').count(), binds, "{kind}");
            assert_eq!(read.scope, "holding");
            assert!(!read.sql.contains("LOCK TABLE"), "{kind}");
            assert!(!read.sql.contains("INSERT INTO"), "{kind}");
            assert!(!read.sql.contains("DELETE FROM"), "{kind}");
            assert_eq!(READS.iter().filter(|r| r.kind == kind).count(), 1);
        }
    }



    #[test]
    fn closed_task_version_and_source_guards_keep_the_retired_bytes() {
        for (kind, hash, binds, len) in [
            (
                RD_GUARD_TASK_SOURCE_READ,
                0x31f2dd89798ee95c,
                11,
                2971,
            ),
            (
                RD_GUARD_TASK_VERSION_STATES_DRAFT,
                0x0,
                3,
                75,
            ),
            (
                RD_GUARD_TASK_VERSION_STATES_REVISION,
                0x0,
                8,
                85,
            ),
        ] {
            let read = read_statement(kind).expect("guard kind");
            assert_eq!(read.bind_count, binds, "{kind}");
            assert_eq!(read.sql.matches('?').count(), binds, "{kind}");
            assert_eq!(read.sql.len(), len, "{kind}");
            if kind == RD_GUARD_TASK_VERSION_STATES_DRAFT {
                assert_eq!(read.sql, "EXISTS(SELECT 1 FROM staff_tasks WHERE id=? AND version=? AND state IN (?))");
            } else if kind == RD_GUARD_TASK_VERSION_STATES_REVISION {
                assert_eq!(read.sql, "EXISTS(SELECT 1 FROM staff_tasks WHERE id=? AND version=? AND state IN (?,?,?,?,?,?))");
            } else {
                assert_eq!(fnv(read.sql), hash, "{kind}");
                assert!(read.sql.starts_with("EXISTS(SELECT t.*,o.post_id source_post_id"));
                assert!(read.sql.ends_with("iam_same_person(participant.user_id,?,ai.company_id)))))"));
            }
            assert_eq!(read.scope, "holding");
            assert_eq!(READS.iter().filter(|r| r.kind == kind).count(), 1);
        }
    }

    #[test]
    fn closed_workforce_scope_witnesses_keep_the_retired_bytes() {
        for (kind, hash, len, binds) in [
            (
                RD_WORKFORCE_ACTOR_SCOPE_BASE,
                0x30906e2b70cb0469,
                1154,
                19,
            ),
            (
                RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
                0xc500d5e389e76b58,
                1400,
                25,
            ),
            (
                RD_WORKFORCE_ACTOR_SCOPE_HR,
                0x0e8aa611f607fbba,
                2233,
                23,
            ),
            (
                RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
                0xd8e842046df620f1,
                2479,
                29,
            ),
            (
                RD_GUARD_WORKFORCE_ACTOR_SCOPE_BASE,
                0xe8371d6666fc2c49,
                1173,
                19,
            ),
            (
                RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
                0x8db468c50144e670,
                1419,
                25,
            ),
            (
                RD_GUARD_WORKFORCE_ACTOR_SCOPE_HR,
                0x8ecee25efa48819a,
                2252,
                23,
            ),
            (
                RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
                0x8d86b254273c8fc9,
                2498,
                29,
            ),
            (
                RD_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE,
                0xda675a079081408c,
                1165,
                19,
            ),
            (
                RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY,
                0xf5aa0becc8a57a57,
                1411,
                25,
            ),
            (
                RD_WORKFORCE_ACTOR_SCOPE_FEATURE_HR,
                0xcae3e0e111d29b6d,
                2244,
                23,
            ),
            (
                RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR,
                0xd836d092af2e4954,
                2490,
                29,
            ),
        ] {
            let read = read_statement(kind).expect("scope kind");
            assert_eq!(fnv(read.sql), hash, "{kind}");
            assert_eq!(read.sql.len(), len, "{kind}");
            assert_eq!(read.bind_count, binds, "{kind}");
            assert_eq!(read.sql.matches('?').count(), binds, "{kind}");
            assert_eq!(read.scope, "holding");
            assert!(
                read.sql.starts_with("SELECT 1 FROM(SELECT ?::text company_id")
                    || read.sql.starts_with("SELECT 1 FROM (SELECT ?::text company_id")
                    || read.sql.starts_with("EXISTS(SELECT 1 FROM (SELECT ?::text company_id"),
                "{kind}"
            );
            assert_eq!(READS.iter().filter(|r| r.kind == kind).count(), 1);
        }
    }



    /// Executive metric projections: the 22 census statements plan
    /// byte-identically (FNV-1a pinned) with the caller's binds intact.
    #[test]
    fn executive_metric_projection_reads_match_census_statements() {
        let expected: &[(&str, u64, usize)] = &[
            (RD_EXEC_METRIC_MY_TASKS, 0x19c3ef0dd6c16b1a, 8),
            (RD_EXEC_METRIC_ROUTINES, 0xe3963f58de76db63, 6),
            (RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE, 0x7ad5fe46053e0514, 24),
            (RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE, 0x660c528be382c54d, 24),
            (RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE, 0x8ab4a67dec5cd264, 24),
            (RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE, 0x4be2a0c0f6f01775, 24),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE, 0xb6c78910e77248df, 23),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE, 0x9c16c103eceb665a, 23),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE, 0x6c916fa7c298e3c9, 23),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE, 0xdae00d34b34bbbb8, 23),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE, 0xf13e1382decdcb73, 23),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE, 0xb460cd9a9801a93e, 23),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE, 0xd72faef7853d5de2, 23),
            (RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE, 0xd4d6c4fe8728036b, 23),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE, 0x9ab4a1bb974b8ee1, 24),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE, 0xe4714b337b6fec14, 24),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE, 0x862e8b12a3014b8b, 24),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE, 0xc48e006ab92604aa, 24),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE, 0xca16b7ed19e08955, 24),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE, 0xaaca0ad68889fe88, 24),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE, 0x2c5a381b01055f87, 24),
            (RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE, 0x29929a39d0bdcdf6, 24),
        ];
        assert_eq!(expected.len(), 22);
        for (kind, hash, binds) in expected {
            let read = read_statement(kind).expect("exec metric kind");
            assert_eq!(fnv(read.sql), *hash, "{kind}");
            assert_eq!(read.bind_count, *binds, "{kind}");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}");
            assert_eq!(read.scope, "holding", "{kind}");
            assert!(is_read(kind), "{kind}");
            assert_eq!(READS.iter().filter(|r| r.kind == *kind).count(), 1, "{kind}");
        }
    }

    /// record-purchases routine project-history probe: the 7 web-context census
    /// statements plan byte-identically (FNV-1a pinned) with binds intact.
    #[test]
    fn metric_routine_project_probe_reads_match_census_statements() {
        let expected: &[(&str, u64, usize, usize)] = &[
            (RD_METRIC_ROUTINE_PROJECT_PROBE_TRUE, 0x5e2536412d5f93d3, 100, 1),
            (RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH, 0xd5244dc9cdd6d617, 3928, 28),
            (RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR, 0x6e3a1c110379bb2c, 5007, 32),
            (RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH, 0x447fc159c1ba62f2, 3461, 29),
            (RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR, 0xf4dd7062d449b093, 4540, 33),
            (RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH, 0xcca8c0296e9cae7e, 5049, 29),
            (RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR, 0x796bc3c3b01051f3, 6128, 33),
        ];
        assert_eq!(expected.len(), 7);
        for (kind, hash, len, binds) in expected {
            let read = read_statement(kind).expect("routine probe kind");
            assert_eq!(fnv(read.sql), *hash, "{kind}");
            assert_eq!(read.sql.len(), *len, "{kind}");
            assert_eq!(read.bind_count, *binds, "{kind}");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}");
            assert_eq!(read.scope, "holding", "{kind}");
            assert!(is_read(kind), "{kind}");
            assert_eq!(READS.iter().filter(|r| r.kind == *kind).count(), 1, "{kind}");
        }
    }

}
