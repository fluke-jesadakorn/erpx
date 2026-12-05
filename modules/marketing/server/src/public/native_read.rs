//! Owner-local native read plans for the Marketing SELECT point-read tail
//! (`G4 / migrate.marketing.read-ports`).
//!
//! A plan carries the byte-exact SQL of a retained TypeScript point read, its
//! ordered binds and the authority facts inlined by that read. This is a
//! registry, not a consumer cutover: no route is mounted, no connection is
//! opened and no TypeScript reader is changed here. The caller runs a bound
//! plan on its own transaction, so the live TypeScript read stays authoritative
//! until G4 retires it. Candidate row locks, Files/Finance/Cross-owner purchase
//! witnesses and composition HTTP mounts are separate retained-authority
//! concerns and are deliberately not recreated.
use erpx_platform_shared_server::public::BusinessError;

/// Operation id a future native owner-read transport will advertise.
pub const OWNER_READ_OPERATION: &str = "marketing.owner-read.v1";

// marketing_assets point reads.
pub const RD_ASSET_POINT: &str = "marketing-asset-point";
pub const RD_ASSET_LIST: &str = "marketing-asset-list";
pub const RD_FORM_SOURCE: &str = "active-form-source";
pub const RD_FORM_PUBLIC: &str = "active-form-public";
pub const RD_FORM_CONTENT_EXISTS: &str = "form-content-exists";
pub const RD_FORM_CONTENT_ROW: &str = "form-content-row";
pub const RD_FORM_LOCK: &str = "form-asset-lock";
pub const RD_FORM_LOCK_VERSIONED: &str = "form-asset-lock-versioned";

// marketing_campaigns / marketing_campaign_costs fact reads.
pub const RD_CAMPAIGN_EXISTS: &str = "campaign-exists";
pub const RD_CAMPAIGN_WITNESS: &str = "campaign-witness";
pub const RD_CAMPAIGN_COST_WITNESS: &str = "campaign-cost-witness";

// sales-marketing settlement package-obligations cross-owner read.
pub const RD_PACKAGE_OBLIGATIONS: &str = "marketing-package-obligations";

// purchase-command prior-receipt point read on the shared command ledger.
pub const RD_COMMAND_RECEIPT_PRIOR: &str = "command-receipt-prior";

// Retired public-submission form row, workspace candidate head and attachment
// source-witness reads.
pub const RD_FORM_ASSET_ROW: &str = "form-asset-row";
pub const RD_CANDIDATE_POINT: &str = "marketing-candidate-point";
pub const RD_ATTACHMENT_SOURCE_ASSET: &str = "marketing-attachment-source-asset";
pub const RD_ATTACHMENT_SOURCE_CAMPAIGN: &str = "marketing-attachment-source-campaign";
pub const RD_SOURCE_EXISTS: &str = "marketing-source-exists";

// Retired public-form image snapshot reads.
pub const RD_FORM_IMAGE_FORM: &str = "public-form-image-form";
pub const RD_FORM_IMAGE_CONTENT: &str = "public-form-image-content";
pub const RD_FORM_IMAGE_RECEIPT: &str = "public-form-image-receipt";

// Retired attachment image, attachment fact and selected-module point reads.
pub const RD_ATTACHMENT_IMAGE_ASSET: &str = "marketing-attachment-image-asset";
pub const RD_ATTACHMENT_IMAGE_CAMPAIGN: &str = "marketing-attachment-image-campaign";
pub const RD_ATTACHMENT_FACT_ASSET: &str = "marketing-attachment-fact-asset";
pub const RD_ATTACHMENT_FACT_CAMPAIGN: &str = "marketing-attachment-fact-campaign";
pub const RD_MODULE_MEMBER_ALLOWED: &str = "marketing-module-member-allowed";

/// A bind position in a planned statement, in wire order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindField {
    AssetId,
    CompanyId,
    /// Active-form / form-content version; bound as a PG integer.
    Version,
    CampaignId,
    CommandId,
    Operation,
    RecordId,
    ActorId,
    /// Public form submission key for the receipt image snapshot.
    SubmissionKey,
    /// Work assignment id for the selected Marketing module probe.
    AssignmentId,
}

/// Scope facts a kind needs from its caller before its plan can be bound.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScopeRequirement {
    pub asset: bool,
    pub company: bool,
    pub version: bool,
    pub campaign: bool,
    pub command: bool,
    pub operation: bool,
    pub record: bool,
    pub actor: bool,
    pub submission: bool,
    pub assignment: bool,
}

/// One caller-unit read plan: exact SQL, ordered binds and the retained
/// authority facts that must survive a later cutover.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReadPlan {
    pub kind: &'static str,
    pub caller: &'static str,
    pub sql: &'static str,
    pub binds: &'static [BindField],
    pub scope: ScopeRequirement,
    /// Cross-owner fragments inlined verbatim by the TypeScript authority.
    /// These point reads are owner-local, so every plan has an empty set.
    pub cross_owner: &'static [&'static str],
    /// Source tables the retained TypeScript caller still reads.
    pub authority: &'static str,
}

// Verbatim statements emitted by the retained TypeScript helpers. Keeping them
// as literals lets a parity test check them against the live source and run
// both sides on one transaction.
const PLAN_ASSET_POINT: &str = "SELECT * FROM marketing_assets WHERE id=? AND company_id=?";
const PLAN_ASSET_LIST: &str =
    "SELECT * FROM marketing_assets WHERE company_id=? ORDER BY updated_at DESC";
const PLAN_FORM_SOURCE: &str = "SELECT configuration_json FROM marketing_assets WHERE id=? AND company_id=? AND version=? AND kind='form' AND status='active'";
const PLAN_FORM_PUBLIC: &str = "SELECT id,company_id,name,version,preview_json,configuration_json FROM marketing_assets WHERE id=? AND kind='form' AND status='active'";
const PLAN_FORM_CONTENT_EXISTS: &str = "SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND kind='content' AND status='active' AND version=?";
const PLAN_FORM_CONTENT_ROW: &str = "SELECT id,version,preview_json FROM marketing_assets WHERE id=? AND company_id=? AND kind='content' AND status='active' AND version=?";
// Lock heads owned by the native registry; the FOR SHARE tail stays in the
// caller so the row lock is acquired on the caller's own transaction.
const PLAN_FORM_LOCK: &str = "SELECT id FROM marketing_assets WHERE id=? AND company_id=?";
const PLAN_FORM_LOCK_VERSIONED: &str = "SELECT id FROM marketing_assets WHERE id=? AND company_id=? AND version=? AND status='active'";
const PLAN_CAMPAIGN_EXISTS: &str = "SELECT 1 FROM marketing_campaigns WHERE id=? AND company_id=?";
const PLAN_CAMPAIGN_WITNESS: &str = "SELECT campaign.id,campaign.company_id,NULL::text branch_id,NULL::text department_id,to_jsonb(campaign) witness FROM marketing_campaigns campaign";
const PLAN_CAMPAIGN_COST_WITNESS: &str = "SELECT cost.id,cost.company_id,NULL::text branch_id,NULL::text department_id,to_jsonb(cost) witness FROM marketing_campaign_costs cost JOIN marketing_campaigns campaign ON campaign.id=cost.campaign_id AND campaign.company_id=cost.company_id";
const PLAN_COMMAND_RECEIPT_PRIOR: &str = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const PLAN_FORM_ASSET_ROW: &str =
    "SELECT id,company_id,version,status,configuration_json FROM marketing_assets WHERE id=? AND company_id=? AND kind='form'";
// The trailing space is the unlocked tail bytes of the retained caller; the
// candidate handoff caller appends `FOR UPDATE` to this head on its own unit.
const PLAN_CANDIDATE_POINT: &str =
    "SELECT * FROM marketing_lead_candidates WHERE id=? AND company_id=? ";
const PLAN_ATTACHMENT_SOURCE_ASSET: &str = "SELECT (to_jsonb(source)-'version'-'updated_at')::text witness FROM marketing_assets source WHERE source.id=? AND source.company_id=?";
const PLAN_ATTACHMENT_SOURCE_CAMPAIGN: &str = "SELECT (to_jsonb(source)-'version'-'updated_at')::text witness FROM marketing_campaigns source WHERE source.id=? AND source.company_id=?";
const PLAN_SOURCE_EXISTS: &str = "SELECT 1 FROM (SELECT id FROM marketing_assets UNION ALL SELECT id FROM marketing_lead_candidates UNION ALL SELECT id FROM marketing_campaigns UNION ALL SELECT id FROM marketing_campaign_costs) actual WHERE id=?";
const PLAN_FORM_IMAGE_FORM: &str = "SELECT company_id,status,configuration_json,to_jsonb(form)::text image FROM marketing_assets form WHERE id=? AND kind='form'";
const PLAN_FORM_IMAGE_CONTENT: &str = "SELECT to_jsonb(content)::text image FROM marketing_assets content WHERE id=? AND company_id=? AND kind='content'";
const PLAN_FORM_IMAGE_RECEIPT: &str = concat!(
    "SELECT jsonb_build_array(to_jsonb(receipt),to_jsonb(candidate),to_jsonb(activated),to_jsonb(submission))::text image FROM marketing_public_receipts receipt\n",
    " JOIN marketing_lead_candidates candidate ON candidate.id=receipt.candidate_id AND candidate.company_id=? AND candidate.form_id=?\n",
    " JOIN marketing_asset_events activated ON activated.asset_id=candidate.form_id AND activated.version=candidate.form_version AND activated.action='activate' AND activated.status='active'\n",
    " JOIN marketing_engagement_events submission ON submission.candidate_id=candidate.id AND submission.version=1 AND submission.event_type='form_submit'\n",
    " WHERE receipt.key=?"
);
const PLAN_ATTACHMENT_IMAGE_ASSET: &str = "SELECT to_jsonb(source)::text image FROM marketing_assets source WHERE source.id=? AND source.company_id=?";
const PLAN_ATTACHMENT_IMAGE_CAMPAIGN: &str = "SELECT to_jsonb(source)::text image FROM marketing_campaigns source WHERE source.id=? AND source.company_id=?";
const PLAN_ATTACHMENT_FACT_ASSET: &str = "SELECT company_id,NULL::text branch_id,NULL::text department_id,version,kind FROM marketing_assets WHERE id=? AND company_id=?";
const PLAN_ATTACHMENT_FACT_CAMPAIGN: &str = "SELECT company_id,version FROM marketing_campaigns WHERE id=? AND company_id=?";
const PLAN_MODULE_MEMBER_ALLOWED: &str =
    "SELECT (jsonb_array_length(modules_json::jsonb)=0 OR modules_json::jsonb @> jsonb_build_array('marketing'::text)) allowed FROM assignments WHERE id=?";

// Verbatim cross-owner fragments from `crm-purchase-sources.ts` and
// `package-obligations.ts`. Macros (not named consts) let `concat!` compose the
// byte-exact statement the TypeScript authority executed before retirement.
macro_rules! crm_candidates {
    () => {
        concat!(
            "SELECT candidate.* FROM marketing_lead_candidates candidate\n JOIN marketing_assets form ON form.id=candidate.form_id AND form.company_id=candidate.company_id AND form.kind='form' AND form.version>=candidate.form_version\n JOIN marketing_asset_events captured ON captured.asset_id=form.id AND captured.version=candidate.form_version AND captured.action='activate' AND captured.status='active'\n JOIN marketing_engagement_events submission ON submission.candidate_id=candidate.id AND submission.version=1 AND submission.event_type='form_submit'\n WHERE length(trim(candidate.consent_evidence))>=3"
        )
    };
}
macro_rules! candidate_sources {
    () => {
        concat!(
            "SELECT c.*,valid.id IS NOT NULL AND EXISTS(SELECT 1 FROM marketing_assets form JOIN marketing_asset_events activated ON activated.asset_id=form.id AND activated.version=c.form_version AND activated.action='activate' AND activated.actor_id<>form.created_by JOIN command_receipts command ON activated.id='marketing-asset-event-'||command.command_id AND command.operation='marketing.asset.activate' AND command.record_id=form.id AND command.actor_id=activated.actor_id AND command.authority_json::jsonb->>'companyId'=c.company_id WHERE form.id=c.form_id AND form.company_id=c.company_id) source_valid FROM marketing_lead_candidates c LEFT JOIN (",
            crm_candidates!(),
            ") valid ON valid.id=c.id AND valid.company_id=c.company_id"
        )
    };
}
macro_rules! package_obligations {
    () => {
        concat!(
            "WITH scope AS(SELECT ?::text company_id)\n SELECT 'asset' kind,a.id,to_jsonb(a) fact,a.status IN ('draft','active') OR NOT EXISTS(SELECT 1 FROM marketing_asset_events event WHERE event.asset_id=a.id AND event.version<=a.version AND event.status=a.status AND event.action=CASE a.status WHEN 'retired' THEN 'retire' WHEN 'rejected' THEN 'reject' END AND event.actor_id=a.reviewed_by AND (a.status<>'rejected' OR event.actor_id<>a.created_by) AND EXISTS(SELECT 1 FROM command_receipts command WHERE event.id='marketing-asset-event-'||command.command_id AND command.record_id=a.id AND command.operation='marketing.asset.'||event.action AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=a.company_id AND command.result_json::jsonb->>'status'=a.status AND command.result_json::jsonb->>'version'=event.version::text)) pending FROM marketing_assets a,scope WHERE a.company_id=scope.company_id\n UNION ALL SELECT 'provider-callback-unresolved',a.id,to_jsonb(a),true FROM marketing_assets a,scope WHERE a.company_id=scope.company_id AND a.kind IN ('provider','domain') AND EXISTS(SELECT 1 FROM marketing_asset_events event WHERE event.asset_id=a.id AND event.action='activate')\n UNION ALL SELECT 'candidate',c.id,to_jsonb(c),NOT c.source_valid OR c.status<>'handed_off' FROM (",
            candidate_sources!(),
            ") c,scope WHERE c.company_id=scope.company_id\n UNION ALL SELECT 'campaign',c.id,to_jsonb(c),false FROM marketing_campaigns c,scope WHERE c.company_id=scope.company_id\n UNION ALL SELECT 'campaign-cost-source',c.id,to_jsonb(c),NOT EXISTS(SELECT 1 FROM marketing_campaigns campaign WHERE campaign.id=c.campaign_id AND campaign.company_id=c.company_id) FROM marketing_campaign_costs c,scope WHERE c.company_id=scope.company_id\n UNION ALL SELECT 'public-receipt',receipt.key,to_jsonb(receipt),NOT c.source_valid OR receipt.request_hash!~'^[a-f0-9]{64}$' OR receipt.created_at<>c.created_at FROM marketing_public_receipts receipt JOIN (",
            candidate_sources!(),
            ") c ON c.id=receipt.candidate_id CROSS JOIN scope WHERE c.company_id=scope.company_id ORDER BY kind,id"
        )
    };
}
const PLAN_PACKAGE_OBLIGATIONS: &str = package_obligations!();

const NO_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: false,
    company: false,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: false,
    assignment: false,
};
const COMPANY_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: false,
    company: true,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: false,
    assignment: false,
};
const ASSET_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: true,
    company: true,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: false,
    assignment: false,
};
const FORM_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: true,
    company: true,
    version: true,
    campaign: false,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: false,
    assignment: false,
};
const PUBLIC_FORM_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: true,
    company: false,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: false,
    assignment: false,
};
const CAMPAIGN_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: false,
    company: true,
    version: false,
    campaign: true,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: false,
    assignment: false,
};
const RECEIPT_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: false,
    company: true,
    version: false,
    campaign: false,
    command: true,
    operation: true,
    record: true,
    actor: true,
    submission: false,
    assignment: false,
};
const RECORD_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: false,
    company: true,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: true,
    actor: false,
    submission: false,
    assignment: false,
};
const RECORD_ONLY_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: false,
    company: false,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: true,
    actor: false,
    submission: false,
    assignment: false,
};
const ASSIGNMENT_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: false,
    company: false,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: false,
    assignment: true,
};
const FORM_IMAGE_RECEIPT_SCOPE: ScopeRequirement = ScopeRequirement {
    asset: true,
    company: true,
    version: false,
    campaign: false,
    command: false,
    operation: false,
    record: false,
    actor: false,
    submission: true,
    assignment: false,
};

const ASSET_TABLES: &str = "marketing_assets";
const CAMPAIGN_TABLES: &str = "marketing_campaigns,marketing_campaign_costs";
const PKG_TABLES: &str = "marketing_assets,marketing_asset_events,marketing_lead_candidates,marketing_engagement_events,marketing_campaigns,marketing_campaign_costs,marketing_touches,marketing_public_receipts,marketing_public_limits,command_receipts";
const PKG_CROSS: &[&str] = &["command_receipts", crm_candidates!()];

/// Exact live read of `marketingLocalPointReadSql('asset')`.
pub const ASSET_POINT_READ: ReadPlan = ReadPlan {
    kind: RD_ASSET_POINT,
    caller: "marketing.workspace.asset",
    sql: PLAN_ASSET_POINT,
    binds: &[BindField::AssetId, BindField::CompanyId],
    scope: ASSET_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact live read of the Marketing workspace asset list.
pub const ASSET_LIST_READ: ReadPlan = ReadPlan {
    kind: RD_ASSET_LIST,
    caller: "marketing.workspace.assets",
    sql: PLAN_ASSET_LIST,
    binds: &[BindField::CompanyId],
    scope: COMPANY_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact live read of `activeFormSql('source', true, true)`.
pub const FORM_SOURCE_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_SOURCE,
    caller: "marketing.workspace.sourceForm",
    sql: PLAN_FORM_SOURCE,
    binds: &[BindField::AssetId, BindField::CompanyId, BindField::Version],
    scope: FORM_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact live read of `activeFormSql('public')`.
pub const FORM_PUBLIC_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_PUBLIC,
    caller: "public-form.form",
    sql: PLAN_FORM_PUBLIC,
    binds: &[BindField::AssetId],
    scope: PUBLIC_FORM_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact live read of `marketingFormContentSql('1')`.
pub const FORM_CONTENT_EXISTS_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_CONTENT_EXISTS,
    caller: "public-form.content-predicate",
    sql: PLAN_FORM_CONTENT_EXISTS,
    binds: &[BindField::AssetId, BindField::CompanyId, BindField::Version],
    scope: FORM_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact live read of `marketingFormContentSql('id,version,preview_json')`.
pub const FORM_CONTENT_ROW_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_CONTENT_ROW,
    caller: "public-form.content",
    sql: PLAN_FORM_CONTENT_ROW,
    binds: &[BindField::AssetId, BindField::CompanyId, BindField::Version],
    scope: FORM_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact former select head of `formAssetLockSql(false)`; the caller appends the
/// FOR SHARE tail and executes the locked statement on its own transaction.
pub const FORM_LOCK_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_LOCK,
    caller: "public-form.content-lock",
    sql: PLAN_FORM_LOCK,
    binds: &[BindField::AssetId, BindField::CompanyId],
    scope: ASSET_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact former select head of `formAssetLockSql(true)`.
pub const FORM_LOCK_VERSIONED_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_LOCK_VERSIONED,
    caller: "public-submission.form-lock",
    sql: PLAN_FORM_LOCK_VERSIONED,
    binds: &[BindField::AssetId, BindField::CompanyId, BindField::Version],
    scope: FORM_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact former live read of `marketingCampaignExistsSql`; the TS wrapper was
/// retired in r56 and both callers now plan this statement on the owner port.
pub const CAMPAIGN_EXISTS_READ: ReadPlan = ReadPlan {
    kind: RD_CAMPAIGN_EXISTS,
    caller: "campaigns.assertion,public-submission.campaign",
    sql: PLAN_CAMPAIGN_EXISTS,
    binds: &[BindField::CampaignId, BindField::CompanyId],
    scope: CAMPAIGN_SCOPE,
    cross_owner: &[],
    authority: CAMPAIGN_TABLES,
};
/// Exact live read of `marketingPurchaseRowsSql('campaign')`.
pub const CAMPAIGN_WITNESS_READ: ReadPlan = ReadPlan {
    kind: RD_CAMPAIGN_WITNESS,
    caller: "marketing.purchase-witness.campaign",
    sql: PLAN_CAMPAIGN_WITNESS,
    binds: &[],
    scope: NO_SCOPE,
    cross_owner: &[],
    authority: CAMPAIGN_TABLES,
};
/// Exact live read of `marketingPurchaseRowsSql('campaign-cost')`.
pub const CAMPAIGN_COST_WITNESS_READ: ReadPlan = ReadPlan {
    kind: RD_CAMPAIGN_COST_WITNESS,
    caller: "marketing.purchase-witness.campaign-cost",
    sql: PLAN_CAMPAIGN_COST_WITNESS,
    binds: &[],
    scope: NO_SCOPE,
    cross_owner: &[],
    authority: CAMPAIGN_TABLES,
};
/// Exact former live read of `marketingPackageObligations`; the TypeScript
/// statement was retired but its LOCK TABLE and source assertion remain in the
/// caller. The plan inlines the command-receipt and CRM candidate fragments.
pub const PACKAGE_OBLIGATIONS_READ: ReadPlan = ReadPlan {
    kind: RD_PACKAGE_OBLIGATIONS,
    caller: "marketing.package-obligations",
    sql: PLAN_PACKAGE_OBLIGATIONS,
    binds: &[BindField::CompanyId],
    scope: COMPANY_SCOPE,
    cross_owner: PKG_CROSS,
    authority: PKG_TABLES,
};
/// Exact former live read of the purchase-command prior-receipt guard. The TS
/// inline statement was retired in r57; the owner now returns the byte-identical
/// statement and the caller executes it on its own locked transaction.
pub const COMMAND_RECEIPT_READ: ReadPlan = ReadPlan {
    kind: RD_COMMAND_RECEIPT_PRIOR,
    caller: "marketing.purchase.prior-receipt",
    sql: PLAN_COMMAND_RECEIPT_PRIOR,
    binds: &[
        BindField::CommandId,
        BindField::Operation,
        BindField::RecordId,
        BindField::ActorId,
        BindField::CompanyId,
    ],
    scope: RECEIPT_SCOPE,
    cross_owner: &[],
    authority: "command_receipts",
};
/// Exact former live read of `formAssetReadHead({kind:'form-row'})`; the
/// public-submission before/after witness now plans this statement on the owner
/// port and executes it on the caller's locked unit.
pub const FORM_ASSET_ROW_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_ASSET_ROW,
    caller: "marketing.purchase.public-submission-form",
    sql: PLAN_FORM_ASSET_ROW,
    binds: &[BindField::AssetId, BindField::CompanyId],
    scope: ASSET_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
/// Exact former live head of `marketingLocalPointReadSql('candidate',lock)`.
/// The handoff caller appends `FOR UPDATE` to this unlocked head so the row lock
/// stays on the caller's own transaction.
pub const CANDIDATE_POINT_READ: ReadPlan = ReadPlan {
    kind: RD_CANDIDATE_POINT,
    caller: "marketing.workspace.candidate",
    sql: PLAN_CANDIDATE_POINT,
    binds: &[BindField::RecordId, BindField::CompanyId],
    scope: RECORD_SCOPE,
    cross_owner: &[],
    authority: "marketing_lead_candidates",
};
/// Exact former live reads of the attachment source-witness projection. Both
/// admission and the staged before/after assertion share these statements.
pub const ATTACHMENT_SOURCE_ASSET_READ: ReadPlan = ReadPlan {
    kind: RD_ATTACHMENT_SOURCE_ASSET,
    caller: "marketing.attachment-purchase.source",
    sql: PLAN_ATTACHMENT_SOURCE_ASSET,
    binds: &[BindField::RecordId, BindField::CompanyId],
    scope: RECORD_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
pub const ATTACHMENT_SOURCE_CAMPAIGN_READ: ReadPlan = ReadPlan {
    kind: RD_ATTACHMENT_SOURCE_CAMPAIGN,
    caller: "marketing.attachment-purchase.source",
    sql: PLAN_ATTACHMENT_SOURCE_CAMPAIGN,
    binds: &[BindField::RecordId, BindField::CompanyId],
    scope: RECORD_SCOPE,
    cross_owner: &[],
    authority: "marketing_campaigns",
};
/// Exact former live read of the Marketing source-id existence probe. The
/// four owner tables stay in one fixed union; the caller keeps the 404 rule.
pub const SOURCE_EXISTS_READ: ReadPlan = ReadPlan {
    kind: RD_SOURCE_EXISTS,
    caller: "marketing.record-purchases.source-exists",
    sql: PLAN_SOURCE_EXISTS,
    binds: &[BindField::RecordId],
    scope: RECORD_ONLY_SCOPE,
    cross_owner: &[],
    authority: "marketing_assets,marketing_lead_candidates,marketing_campaigns,marketing_campaign_costs",
};
/// Exact former live reads of `publicFormImageSql`; the public reader plans
/// each snapshot on the owner port and still executes it inside its fresh
/// owned read transaction.
pub const FORM_IMAGE_FORM_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_IMAGE_FORM,
    caller: "public-form.image.form",
    sql: PLAN_FORM_IMAGE_FORM,
    binds: &[BindField::AssetId],
    scope: PUBLIC_FORM_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
pub const FORM_IMAGE_CONTENT_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_IMAGE_CONTENT,
    caller: "public-form.image.content",
    sql: PLAN_FORM_IMAGE_CONTENT,
    binds: &[BindField::AssetId, BindField::CompanyId],
    scope: ASSET_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
pub const FORM_IMAGE_RECEIPT_READ: ReadPlan = ReadPlan {
    kind: RD_FORM_IMAGE_RECEIPT,
    caller: "public-form.image.receipt",
    sql: PLAN_FORM_IMAGE_RECEIPT,
    binds: &[
        BindField::CompanyId,
        BindField::AssetId,
        BindField::SubmissionKey,
    ],
    scope: FORM_IMAGE_RECEIPT_SCOPE,
    cross_owner: &[],
    authority: "marketing_public_receipts,marketing_lead_candidates,marketing_asset_events,marketing_engagement_events",
};
/// Exact former live read of the attachment image snapshot. Both admitted
/// targets share one projection through distinct owner tables.
pub const ATTACHMENT_IMAGE_ASSET_READ: ReadPlan = ReadPlan {
    kind: RD_ATTACHMENT_IMAGE_ASSET,
    caller: "marketing.attachment-read.image",
    sql: PLAN_ATTACHMENT_IMAGE_ASSET,
    binds: &[BindField::RecordId, BindField::CompanyId],
    scope: RECORD_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
pub const ATTACHMENT_IMAGE_CAMPAIGN_READ: ReadPlan = ReadPlan {
    kind: RD_ATTACHMENT_IMAGE_CAMPAIGN,
    caller: "marketing.attachment-read.image",
    sql: PLAN_ATTACHMENT_IMAGE_CAMPAIGN,
    binds: &[BindField::RecordId, BindField::CompanyId],
    scope: RECORD_SCOPE,
    cross_owner: &[],
    authority: "marketing_campaigns",
};
/// Exact former live reads of `attachmentOwnerFactReadSql`. The attachment
/// operational and policy facts now plan these statements on the owner port.
pub const ATTACHMENT_FACT_ASSET_READ: ReadPlan = ReadPlan {
    kind: RD_ATTACHMENT_FACT_ASSET,
    caller: "marketing.attachment-facts.asset",
    sql: PLAN_ATTACHMENT_FACT_ASSET,
    binds: &[BindField::RecordId, BindField::CompanyId],
    scope: RECORD_SCOPE,
    cross_owner: &[],
    authority: ASSET_TABLES,
};
pub const ATTACHMENT_FACT_CAMPAIGN_READ: ReadPlan = ReadPlan {
    kind: RD_ATTACHMENT_FACT_CAMPAIGN,
    caller: "marketing.attachment-facts.campaign",
    sql: PLAN_ATTACHMENT_FACT_CAMPAIGN,
    binds: &[BindField::RecordId, BindField::CompanyId],
    scope: RECORD_SCOPE,
    cross_owner: &[],
    authority: "marketing_campaigns",
};
/// Exact former live read of `marketingModuleMemberSql("", "allowed")`; the
/// current-authority check plans this statement on the owner port.
pub const MODULE_MEMBER_ALLOWED_READ: ReadPlan = ReadPlan {
    kind: RD_MODULE_MEMBER_ALLOWED,
    caller: "marketing.purchase.module-member",
    sql: PLAN_MODULE_MEMBER_ALLOWED,
    binds: &[BindField::AssignmentId],
    scope: ASSIGNMENT_SCOPE,
    cross_owner: &[],
    authority: "assignments",
};

/// The closed registry, in stable wire order.
pub const PLANS: &[ReadPlan] = &[
    ASSET_POINT_READ,
    ASSET_LIST_READ,
    FORM_SOURCE_READ,
    FORM_PUBLIC_READ,
    FORM_CONTENT_EXISTS_READ,
    FORM_CONTENT_ROW_READ,
    FORM_LOCK_READ,
    FORM_LOCK_VERSIONED_READ,
    CAMPAIGN_EXISTS_READ,
    CAMPAIGN_WITNESS_READ,
    CAMPAIGN_COST_WITNESS_READ,
    PACKAGE_OBLIGATIONS_READ,
    COMMAND_RECEIPT_READ,
    FORM_ASSET_ROW_READ,
    CANDIDATE_POINT_READ,
    ATTACHMENT_SOURCE_ASSET_READ,
    ATTACHMENT_SOURCE_CAMPAIGN_READ,
    SOURCE_EXISTS_READ,
    FORM_IMAGE_FORM_READ,
    FORM_IMAGE_CONTENT_READ,
    FORM_IMAGE_RECEIPT_READ,
    ATTACHMENT_IMAGE_ASSET_READ,
    ATTACHMENT_IMAGE_CAMPAIGN_READ,
    ATTACHMENT_FACT_ASSET_READ,
    ATTACHMENT_FACT_CAMPAIGN_READ,
    MODULE_MEMBER_ALLOWED_READ,
];

pub fn plan(kind: &str) -> Option<&'static ReadPlan> {
    PLANS.iter().find(|entry| entry.kind == kind)
}

pub fn is_owner_read(kind: &str) -> bool {
    plan(kind).is_some()
}

pub fn kinds() -> impl Iterator<Item = &'static str> {
    PLANS.iter().map(|entry| entry.kind)
}

pub fn invalid() -> BusinessError {
    BusinessError::invalid(
        "MARKETING_READ_PLAN_INVALID",
        "Review the Marketing owner read plan.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_registry_of_twenty_six_caller_unit_reads() {
        assert_eq!(PLANS.len(), 26);
        assert_eq!(kinds().count(), 26);
        assert_eq!(
            kinds().collect::<std::collections::BTreeSet<_>>().len(),
            26,
            "read kinds must be unique"
        );
        for kind in kinds() {
            assert!(plan(kind).is_some(), "{kind}");
            assert!(is_owner_read(kind), "{kind}");
        }
        assert_eq!(plan("bogus.read"), None);
        assert!(!is_owner_read("campaign-write"));
    }

    #[test]
    fn plans_are_select_only_and_bind_counts_match() {
        for entry in PLANS {
            let sql = entry.sql;
            assert!(
                sql.starts_with("SELECT ") || sql.starts_with("WITH "),
                "{}",
                entry.kind
            );
            assert!(!sql.contains(';'), "{}", entry.kind);
            for banned in ["INSERT", "UPDATE ", "DELETE", "FOR UPDATE", "503"] {
                assert!(!sql.contains(banned), "{} contains {banned}", entry.kind);
            }
            assert_eq!(
                sql.matches('?').count(),
                entry.binds.len(),
                "{} bind count",
                entry.kind
            );
            assert!(!entry.caller.is_empty(), "{}", entry.kind);
            assert!(!entry.authority.is_empty(), "{}", entry.kind);
            let scope = entry.scope;
            assert_eq!(scope.asset, entry.binds.contains(&BindField::AssetId));
            assert_eq!(scope.company, entry.binds.contains(&BindField::CompanyId));
            assert_eq!(scope.version, entry.binds.contains(&BindField::Version));
            assert_eq!(scope.campaign, entry.binds.contains(&BindField::CampaignId));
            assert_eq!(scope.command, entry.binds.contains(&BindField::CommandId));
            assert_eq!(scope.operation, entry.binds.contains(&BindField::Operation));
            assert_eq!(scope.record, entry.binds.contains(&BindField::RecordId));
            assert_eq!(scope.actor, entry.binds.contains(&BindField::ActorId));
            assert_eq!(
                scope.submission,
                entry.binds.contains(&BindField::SubmissionKey)
            );
            assert_eq!(
                scope.assignment,
                entry.binds.contains(&BindField::AssignmentId)
            );
            for fragment in entry.cross_owner {
                assert!(sql.contains(fragment), "{} missing {fragment}", entry.kind);
            }
        }
    }

    #[test]
    fn asset_and_form_plans_keep_their_owner_and_status_predicates() {
        for kind in [
            RD_FORM_SOURCE,
            RD_FORM_PUBLIC,
            RD_FORM_CONTENT_EXISTS,
            RD_FORM_CONTENT_ROW,
        ] {
            let sql = plan(kind).unwrap().sql;
            assert!(sql.contains("kind='form'") || sql.contains("kind='content'"), "{kind}");
            assert!(sql.contains("status='active'"), "{kind}");
        }
        for kind in [RD_CAMPAIGN_EXISTS, RD_CAMPAIGN_WITNESS, RD_CAMPAIGN_COST_WITNESS] {
            assert!(plan(kind).unwrap().sql.contains("marketing_campaign"), "{kind}");
        }
    }

    #[test]
    fn package_obligations_plan_binds_company_and_keeps_cross_owner_fragments() {
        let entry = plan(RD_PACKAGE_OBLIGATIONS).unwrap();
        assert_eq!(entry.binds, &[BindField::CompanyId]);
        assert!(entry.scope.company);
        assert!(!entry.scope.asset && !entry.scope.version && !entry.scope.campaign);
        assert_eq!(entry.sql.matches('?').count(), 1);
        assert_eq!(entry.sql.matches("SELECT ").count(), 17);
        for fragment in entry.cross_owner {
            assert!(entry.sql.contains(fragment), "missing {fragment}");
        }
        assert!(entry.sql.contains("command_receipts"));
        assert!(entry.sql.contains(crm_candidates!()));
        // The retired TS settlement projection is inlined verbatim by the
        // native read port: its candidate head and command-receipt witness stay
        // byte-identical after the TS SELECT family was deleted.
        assert!(entry.sql.contains(
            "SELECT c.*,valid.id IS NOT NULL AND EXISTS(SELECT 1 FROM marketing_assets form"
        ));
        assert!(entry.sql.contains(
            "marketing_lead_candidates c LEFT JOIN (SELECT candidate.* FROM marketing_lead_candidates candidate"
        ));
        assert!(entry.authority.contains("command_receipts"));
        assert_ne!(entry.sql, PLAN_CAMPAIGN_EXISTS);
    }

    #[test]
    fn form_lock_plans_are_byte_identical_and_leave_the_lock_tail_to_the_caller() {
        let plain = plan(RD_FORM_LOCK).unwrap();
        assert_eq!(
            plain.sql,
            "SELECT id FROM marketing_assets WHERE id=? AND company_id=?"
        );
        assert_eq!(plain.binds, &[BindField::AssetId, BindField::CompanyId]);
        assert!(!plain.sql.contains("FOR SHARE"));
        let versioned = plan(RD_FORM_LOCK_VERSIONED).unwrap();
        assert_eq!(
            versioned.sql,
            "SELECT id FROM marketing_assets WHERE id=? AND company_id=? AND version=? AND status='active'"
        );
        assert_eq!(
            versioned.binds,
            &[BindField::AssetId, BindField::CompanyId, BindField::Version]
        );
        assert!(!versioned.sql.contains("FOR SHARE"));
    }

    #[test]
    fn read_family_two_plans_are_byte_identical_to_their_retired_sites() {
        assert_eq!(
            plan(RD_FORM_ASSET_ROW).unwrap().sql,
            "SELECT id,company_id,version,status,configuration_json FROM marketing_assets WHERE id=? AND company_id=? AND kind='form'"
        );
        assert_eq!(
            plan(RD_CANDIDATE_POINT).unwrap().sql,
            "SELECT * FROM marketing_lead_candidates WHERE id=? AND company_id=? "
        );
        assert_eq!(
            plan(RD_CANDIDATE_POINT).unwrap().binds,
            &[BindField::RecordId, BindField::CompanyId]
        );
        assert_eq!(
            plan(RD_ATTACHMENT_SOURCE_ASSET).unwrap().sql,
            "SELECT (to_jsonb(source)-'version'-'updated_at')::text witness FROM marketing_assets source WHERE source.id=? AND source.company_id=?"
        );
        assert_eq!(
            plan(RD_ATTACHMENT_SOURCE_CAMPAIGN).unwrap().sql,
            "SELECT (to_jsonb(source)-'version'-'updated_at')::text witness FROM marketing_campaigns source WHERE source.id=? AND source.company_id=?"
        );
        assert_eq!(
            plan(RD_SOURCE_EXISTS).unwrap().sql,
            "SELECT 1 FROM (SELECT id FROM marketing_assets UNION ALL SELECT id FROM marketing_lead_candidates UNION ALL SELECT id FROM marketing_campaigns UNION ALL SELECT id FROM marketing_campaign_costs) actual WHERE id=?"
        );
        assert_eq!(
            plan(RD_SOURCE_EXISTS).unwrap().binds,
            &[BindField::RecordId]
        );
        assert_eq!(
            plan(RD_FORM_IMAGE_FORM).unwrap().sql,
            "SELECT company_id,status,configuration_json,to_jsonb(form)::text image FROM marketing_assets form WHERE id=? AND kind='form'"
        );
        assert_eq!(
            plan(RD_FORM_IMAGE_CONTENT).unwrap().sql,
            "SELECT to_jsonb(content)::text image FROM marketing_assets content WHERE id=? AND company_id=? AND kind='content'"
        );
        let receipt = plan(RD_FORM_IMAGE_RECEIPT).unwrap();
        assert_eq!(
            receipt.sql,
            concat!(
                "SELECT jsonb_build_array(to_jsonb(receipt),to_jsonb(candidate),to_jsonb(activated),to_jsonb(submission))::text image FROM marketing_public_receipts receipt\n",
                " JOIN marketing_lead_candidates candidate ON candidate.id=receipt.candidate_id AND candidate.company_id=? AND candidate.form_id=?\n",
                " JOIN marketing_asset_events activated ON activated.asset_id=candidate.form_id AND activated.version=candidate.form_version AND activated.action='activate' AND activated.status='active'\n",
                " JOIN marketing_engagement_events submission ON submission.candidate_id=candidate.id AND submission.version=1 AND submission.event_type='form_submit'\n",
                " WHERE receipt.key=?"
            )
        );
        assert_eq!(
            receipt.binds,
            &[
                BindField::CompanyId,
                BindField::AssetId,
                BindField::SubmissionKey,
            ]
        );
        assert_eq!(receipt.sql.matches('?').count(), 3);
    }

    #[test]
    fn attachment_and_module_plans_are_byte_identical_to_their_retired_sites() {
        assert_eq!(
            plan(RD_ATTACHMENT_IMAGE_ASSET).unwrap().sql,
            "SELECT to_jsonb(source)::text image FROM marketing_assets source WHERE source.id=? AND source.company_id=?"
        );
        assert_eq!(
            plan(RD_ATTACHMENT_IMAGE_CAMPAIGN).unwrap().sql,
            "SELECT to_jsonb(source)::text image FROM marketing_campaigns source WHERE source.id=? AND source.company_id=?"
        );
        assert_eq!(
            plan(RD_ATTACHMENT_FACT_ASSET).unwrap().sql,
            "SELECT company_id,NULL::text branch_id,NULL::text department_id,version,kind FROM marketing_assets WHERE id=? AND company_id=?"
        );
        assert_eq!(
            plan(RD_ATTACHMENT_FACT_CAMPAIGN).unwrap().sql,
            "SELECT company_id,version FROM marketing_campaigns WHERE id=? AND company_id=?"
        );
        let member = plan(RD_MODULE_MEMBER_ALLOWED).unwrap();
        assert_eq!(
            member.sql,
            "SELECT (jsonb_array_length(modules_json::jsonb)=0 OR modules_json::jsonb @> jsonb_build_array('marketing'::text)) allowed FROM assignments WHERE id=?"
        );
        assert_eq!(member.binds, &[BindField::AssignmentId]);
        assert!(member.scope.assignment);
    }

    #[test]
    fn command_receipt_prior_plan_is_byte_identical_to_the_retired_guard() {
        let entry = plan(RD_COMMAND_RECEIPT_PRIOR).unwrap();
        assert_eq!(
            entry.sql,
            "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?"
        );
        assert_eq!(entry.binds, &[
            BindField::CommandId,
            BindField::Operation,
            BindField::RecordId,
            BindField::ActorId,
            BindField::CompanyId,
        ]);
        assert_eq!(entry.sql.matches('?').count(), 5);
        assert_eq!(entry.authority, "command_receipts");
        assert!(entry.scope.command && entry.scope.operation && entry.scope.record && entry.scope.actor && entry.scope.company);
    }
}
