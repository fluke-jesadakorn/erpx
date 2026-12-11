//! Pure types and bounds for the native Legal portal ingress.
//!
//! Bounded here: the list read (no path), the quick-access read/write and
//! the detail read (one share segment). Download, upload and command stay
//! with the TypeScript owner until their session and multi-owner authority
//! is ported.
//! No SQL and no I/O belong in this file.

use serde::{Deserialize, Serialize};

pub const LIST_OPERATION: &str = "legal.portal.list.read";
pub const DETAIL_OPERATION: &str = "legal.portal.detail.read";
pub const DOWNLOAD_OPERATION: &str = "legal.portal.download.read";
pub const COMMAND_OPERATION: &str = "legal.portal.command";
pub const UPLOAD_OPERATION: &str = "legal.portal.upload";
pub const QUICK_ACCESS_OPERATION: &str = "legal.portal.quick-access";
pub const QUICK_ACCESS_SURFACE: &str = "legal_portal";
pub const BODY_LIMIT: usize = 4096;
pub const MAX_SLUG: usize = 128;
pub const MAX_PIN_ID_UNITS: usize = 240;
pub const MAX_PINS: usize = 6;
pub const MAX_KEY_UNITS: usize = 200;
pub const MAX_SHARE_ID_UNITS: usize = 200;

/// The unenforced purchase predicate (`legalPortalPurchasePredicate`
/// non-enforced, non-strict branch). Enforced and strict-history predicates
/// are built by [`portal_purchase_predicate_for`] from legal-owned
/// composition plus cross-owner fragments supplied through ports; see
/// [`ENFORCED_PREDICATE_BLOCKERS`].
pub const PURCHASE_PREDICATE_OPEN: &str = "TRUE";

/// Facts that stay cross-owner even with the legal-owned composition below:
/// the commercial capability fragments and enforcement mode, the PMS
/// scheduled-feature fragment, the production/engineering scheduled shapes
/// the original-read plan distinguishes, and the finance/snapshot
/// transaction facts around the original read. Until composition mounts
/// those ports the builders fail closed (`None`), never open.
pub const ENFORCED_PREDICATE_BLOCKERS: &[&str] = &[
    "commercial purchasedCapabilityPredicate history fragments for legal.contracts, legal.matters, legal.obligations, legal.documents and legal.access",
    "pms scheduledFeaturePredicate fragment for i.company_id and module legal",
    "commercial legalPackageEnforcementMode (ERPX_LEGAL_PACKAGE_ENFORCEMENT: disabled, shadow or enforced)",
    "portal-original-read production and engineering scheduled shapes (company_feature_rollouts prod form and engineering_verification_contexts eng form)",
    "finance deferred-effect flush and snapshot/purchase locks around the original read (composition transaction ports)",
];

/// The portal purchase clock sampled once for every fragment, exactly like
/// `legalPortalPurchasePredicate` (`legal_portal_purchase_clock.now_ms`).
pub const PORTAL_PURCHASE_CLOCK_NAME: &str = "legal_portal_purchase_clock";
pub const PORTAL_PURCHASE_CLOCK_EXPR: &str = "legal_portal_purchase_clock.now_ms";
/// Every retired portal caller qualifies the item alias as `i`.
pub const PORTAL_ITEM_ALIAS: &str = "i";
pub const PORTAL_COMPANY_EXPR: &str = "i.company_id";
pub const MAX_PURCHASE_FRAGMENT_UNITS: usize = 16_384;
const ENFORCED_PREDICATE_PREFIX: &str = "EXISTS(WITH legal_portal_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM legal_portal_purchase_clock WHERE ";

/// `legalPackageEnforcementMode` values (commercial-owned resolution; the
/// port supplies the already-resolved mode, this owner only compares it).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortalEnforcementMode {
    Disabled,
    Shadow,
    Enforced,
}

impl PortalEnforcementMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "disabled" => Some(Self::Disabled),
            "shadow" => Some(Self::Shadow),
            "enforced" => Some(Self::Enforced),
            _ => None,
        }
    }
}

/// Legal kind groups bound to purchased capabilities (`purchases.ts`):
/// contracts own contract/template, matters own request/matter/counsel/ip
/// and obligations own the remaining kinds. Documents and access carry no
/// kinds; the portal predicate requires them separately.
pub const CONTRACT_KINDS: &[&str] = &["contract", "template"];
pub const MATTER_KINDS: &[&str] = &["request", "matter", "counsel", "ip"];
pub const OBLIGATION_KINDS: &[&str] = &[
    "obligation",
    "compliance",
    "license",
    "corporate",
    "privacy",
    "rule",
];

/// `legalKindCapability`: any kind outside the contract/matter groups is an
/// obligations kind, exactly like the retired mapping.
pub fn legal_kind_capability(kind: &str) -> &'static str {
    if CONTRACT_KINDS.contains(&kind) {
        "legal.contracts"
    } else if MATTER_KINDS.contains(&kind) {
        "legal.matters"
    } else {
        "legal.obligations"
    }
}

/// Exact `legalPortalListRequest` row projection. `canonicalDestinationLinks`
/// rewrites only `href`-named fields, so this shape passes through unchanged.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PortalShareWire {
    pub id: String,
    pub document_id: String,
    pub expires_at: i64,
    pub user_id: Option<String>,
    pub name: String,
    pub version: i64,
    pub checksum: String,
}

impl PortalShareWire {
    /// `legalPortalQuickAccess` derives the available pin set from the same
    /// share list with a `share:` prefix.
    pub fn pin_id(&self) -> String {
        format!("share:{}", self.id)
    }
}

/// Exact retired quick-access wire shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickAccessPreferenceWire {
    pub pinned_ids: Option<Vec<String>>,
    pub version: i64,
}

/// Strict retired `{pinnedIds, expectedVersion}` body. Unknown fields, a
/// negative version, more than six pins, empty or overlong pins and duplicate
/// pins are all rejected before any SQL runs.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuickAccessBody {
    pub pinned_ids: Option<Vec<String>>,
    pub expected_version: i64,
}

pub fn valid_body(body: &QuickAccessBody) -> bool {
    if body.expected_version < 0 {
        return false;
    }
    match &body.pinned_ids {
        None => true,
        Some(ids) => {
            let mut seen = std::collections::BTreeSet::new();
            ids.len() <= MAX_PINS
                && ids.iter().all(|id| {
                    !id.is_empty()
                        && id.encode_utf16().count() <= MAX_PIN_ID_UNITS
                        && seen.insert(id.as_str())
                })
        }
    }
}

pub fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_SLUG
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn valid_key(value: &str) -> bool {
    !value.is_empty() && value.encode_utf16().count() <= MAX_KEY_UNITS
}

/// Parentheses balance outside single-quoted literals (`''` is an escaped
/// quote), so a fragment cannot smuggle an unbalanced tail past the shape
/// checks.
fn balanced_parens(value: &str) -> bool {
    let mut depth: i64 = 0;
    let mut quoted = false;
    let mut chars = value.chars().peekable();
    while let Some(char) = chars.next() {
        if quoted {
            if char == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                } else {
                    quoted = false;
                }
            }
            continue;
        }
        match char {
            '\'' => quoted = true,
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && !quoted
}

fn sql_fragment_shape_ok(value: &str) -> bool {
    !value.contains(';')
        && !value.contains("--")
        && !value.contains("/*")
        && !value.contains("*/")
        && !value.contains('?')
        && !value.contains('$')
        && value
            .chars()
            .all(|char| !char.is_control() || matches!(char, ' ' | '\t' | '\n' | '\r'))
}

/// One cross-owner predicate fragment as supplied by its port. The retired
/// history fragments are bind-free parenthesised probes (or `TRUE`/`FALSE`
/// for an empty candidate set / non-production schedule); anything else is
/// rejected fail-closed instead of being spliced into owner SQL.
pub fn valid_purchase_fragment(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && value.encode_utf16().count() <= MAX_PURCHASE_FRAGMENT_UNITS
        && (trimmed.starts_with('(')
            || trimmed == "TRUE"
            || trimmed == "FALSE"
            || trimmed.starts_with("EXISTS("))
        && sql_fragment_shape_ok(value)
        && balanced_parens(value)
}

/// The resolved cross-owner fragments of one enforced portal predicate:
/// `history` capability probes for the three kind groups, the documents
/// and access probes, and the scheduled-feature guard. All are built by
/// their owners for company expression `i.company_id`, purpose `history`
/// and clock [`PORTAL_PURCHASE_CLOCK_EXPR`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalPurchaseFragments {
    pub contracts: String,
    pub matters: String,
    pub obligations: String,
    pub documents: String,
    pub access: String,
    pub scheduled: String,
}

impl PortalPurchaseFragments {
    pub fn valid(&self) -> bool {
        [
            &self.contracts,
            &self.matters,
            &self.obligations,
            &self.documents,
            &self.access,
            &self.scheduled,
        ]
        .iter()
        .all(|fragment| valid_purchase_fragment(fragment))
    }
}

/// Only the retired portal alias `i` is composed here; any other alias is a
/// caller bug and fails closed rather than interpolating request text.
pub fn valid_portal_alias(alias: &str) -> bool {
    alias == PORTAL_ITEM_ALIAS
}

fn kind_group_predicate(alias: &str, kinds: &[&str], fragment: &str) -> String {
    let list: Vec<String> = kinds.iter().map(|kind| format!("'{kind}'")).collect();
    format!("({alias}.kind IN ({}) AND {fragment})", list.join(","))
}

/// `legalItemPurchasePredicate(alias, 'history', clock)` composition with
/// the clock already sampled by the portal wrapper: one parenthesised
/// kind-group disjunction, fragments used verbatim.
pub fn portal_item_predicate(alias: &str, fragments: &PortalPurchaseFragments) -> Option<String> {
    if !valid_portal_alias(alias) || !fragments.valid() {
        return None;
    }
    Some(format!(
        "({} OR {} OR {})",
        kind_group_predicate(alias, CONTRACT_KINDS, &fragments.contracts),
        kind_group_predicate(alias, MATTER_KINDS, &fragments.matters),
        kind_group_predicate(alias, OBLIGATION_KINDS, &fragments.obligations),
    ))
}

/// The enforced portal predicate (`legalPortalPurchasePredicate` enforced
/// branch): the item predicate AND the documents and access history probes
/// AND the scheduled guard, sampled once under the portal purchase clock.
pub fn portal_purchase_predicate(
    alias: &str,
    fragments: &PortalPurchaseFragments,
) -> Option<String> {
    let item = portal_item_predicate(alias, fragments)?;
    let inner = format!(
        "{item} AND {} AND {} AND {}",
        fragments.documents, fragments.access, fragments.scheduled
    );
    Some(
        crate::adapters::legal_read_tail_r29::render_legal_purchase_clock_exists(
            PORTAL_PURCHASE_CLOCK_NAME,
            &inner,
        ),
    )
}

/// `legalPortalPurchasePredicate(alias, strictHistory)` branch selection:
/// open only when not strict and the resolved mode is not enforced. An
/// unresolved mode (`None`) or missing/invalid fragments fail closed even
/// on the open branch, so an unmounted port never reads as disabled.
pub fn portal_purchase_predicate_for(
    mode: Option<PortalEnforcementMode>,
    strict_history: bool,
    alias: &str,
    fragments: Option<&PortalPurchaseFragments>,
) -> Option<String> {
    let mode = mode?;
    if !valid_portal_alias(alias) {
        return None;
    }
    if !strict_history && mode != PortalEnforcementMode::Enforced {
        return Some(PURCHASE_PREDICATE_OPEN.to_owned());
    }
    portal_purchase_predicate(alias, fragments?)
}

/// The open predicate or a [`portal_purchase_predicate`] composition under
/// the portal clock. Anything else is rejected before SQL is built.
pub fn valid_predicate(value: &str) -> bool {
    if value == PURCHASE_PREDICATE_OPEN {
        return true;
    }
    value.starts_with(ENFORCED_PREDICATE_PREFIX)
        && value.ends_with(')')
        && value.encode_utf16().count() <= MAX_PURCHASE_FRAGMENT_UNITS * 8
        && sql_fragment_shape_ok(value)
        && balanced_parens(value)
}

/// Retired native-read kinds of `portal-original-read.ts`, selected by
/// [`portal_original_plan`].
pub const ORIGINAL_OPEN_KIND: &str = "legal_rd_portal_original_image_open";
pub const ORIGINAL_ENFORCED_KIND: &str = "legal_rd_portal_original_image_enf";
pub const ORIGINAL_PROD_KIND: &str = "legal_rd_portal_original_image_prod";
pub const ORIGINAL_ENG_KIND: &str = "legal_rd_portal_original_image_eng";

/// Which original-image statement the retired dispatch selects. `Eng`
/// additionally binds the scheduled fragment, so its execution stays behind
/// the composition blocker; selection itself is legal-owned and pure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortalOriginalPlan {
    Open,
    Enforced,
    Prod,
    Eng,
}

impl PortalOriginalPlan {
    pub fn kind(self) -> &'static str {
        match self {
            Self::Open => ORIGINAL_OPEN_KIND,
            Self::Enforced => ORIGINAL_ENFORCED_KIND,
            Self::Prod => ORIGINAL_PROD_KIND,
            Self::Eng => ORIGINAL_ENG_KIND,
        }
    }
}

/// `originalImage` kind selection, branch for branch: open purchase first,
/// then a `TRUE` schedule, then the production rollout shape, then the
/// engineering-context shape. Both non-trivial branches require the portal
/// predicate to end with the scheduled fragment it was composed from; no
/// match is `None` (the retired `NATIVE_LEGAL_READ_PLAN_INVALID`).
pub fn portal_original_plan(
    purchase: &str,
    scheduled: &str,
    production: bool,
    engineering_predicate_is_false: bool,
    has_engineering_context: bool,
) -> Option<PortalOriginalPlan> {
    if purchase == PURCHASE_PREDICATE_OPEN {
        return Some(PortalOriginalPlan::Open);
    }
    if scheduled == PURCHASE_PREDICATE_OPEN {
        return Some(PortalOriginalPlan::Enforced);
    }
    let composed_tail = format!("{scheduled})");
    if production
        && engineering_predicate_is_false
        && scheduled.starts_with("EXISTS(")
        && scheduled.contains(
            "FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'",
        )
        && purchase.ends_with(&composed_tail)
    {
        return Some(PortalOriginalPlan::Prod);
    }
    if has_engineering_context
        && scheduled.contains("engineering_verification_contexts")
        && purchase.ends_with(&composed_tail)
    {
        return Some(PortalOriginalPlan::Eng);
    }
    None
}

/// Bounded share id path segment. The retired detail reader accepted any
/// non-empty segment and let the owner SELECT miss; the bound only rejects
/// segments that cannot be a stored share id.
pub fn valid_share_id(value: &str) -> bool {
    !value.is_empty() && value.encode_utf16().count() <= MAX_SHARE_ID_UNITS && !value.contains('/')
}

/// Facts the detail aggregate is built from: the share row's consumed
/// columns (`legal_rd_portal_share_open`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalShareFactsWire {
    pub id: String,
    pub item_id: String,
    pub document_id: String,
    pub company_id: String,
    pub kind: String,
}

/// Body bounds copied from the retired route wrappers: the command JSON
/// read is capped at 500_000 bytes and the upload body at 10 MiB.
pub const COMMAND_BODY_LIMIT: usize = 500_000;
pub const UPLOAD_BODY_LIMIT: usize = 10 * 1024 * 1024;
pub const MAX_COMMAND_BODY_UNITS: usize = 20_000;
pub const MAX_UPLOAD_NAME_UNITS: usize = 200;
pub const MAX_BILLING_TEXT_UNITS: usize = 12_000;
pub const MAX_BILLING_MINUTES: i64 = 100_000;

/// The only media types the retired upload accepts, each with its magic
/// prefix check (`portalUpload`): PDF bytes must start `%PDF-`, DOCX must
/// start `PK`.
pub const UPLOAD_PDF_MEDIA: &str = "application/pdf";
pub const UPLOAD_DOCX_MEDIA: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

pub fn valid_upload_media(media_type: &str, bytes: &[u8]) -> bool {
    (media_type == UPLOAD_PDF_MEDIA && bytes.starts_with(b"%PDF-"))
        || (media_type == UPLOAD_DOCX_MEDIA
            && bytes.first() == Some(&b'P')
            && bytes.get(1) == Some(&b'K'))
}

/// The upload-recovery continuation header values (`portal-upload-request`):
/// recovery runs only when the caller sent `status-v1` and the upload failed
/// with `LEGAL_VERSION_CONFLICT`.
pub const UPLOAD_RECOVERY_HEADER: &str = "x-legal-upload-recovery";
pub const UPLOAD_RECOVERY_VALUE: &str = "status-v1";

/// Consumed columns of the Files-owned staged-source read
/// (`RD_FILES_LEGAL_PORTAL_STAGED`, `PortalAttachmentRecoverySource`): the
/// exact still-unbound draft this recovery witness judges. `image` is part
/// of the private witness only and is never returned as presentation data.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PortalRecoveryStageWire {
    pub scope_matches: i64,
    pub recovery_draft: i64,
    pub checksum_sha256: String,
    pub media_type: String,
    pub bytes: i64,
    pub expected_target_version: Option<i64>,
    pub image: Option<String>,
}

/// A staged draft proves `not-applied` only when it is the exact scoped
/// recovery draft for these bytes and its captured target version is a safe
/// integer strictly below the share's current item version: owner versions
/// only advance, so that draft can no longer bind (`portalUploadRecovery`).
pub fn stage_proves_not_applied(
    stage: &PortalRecoveryStageWire,
    checksum: &str,
    media_type: &str,
    byte_len: usize,
    item_version: i64,
) -> bool {
    stage.scope_matches == 1
        && stage.recovery_draft == 1
        && stage.checksum_sha256 == checksum
        && stage.media_type == media_type
        && stage.bytes == byte_len as i64
        && stage
            .expected_target_version
            .is_some_and(|version| version.abs() <= 9_007_199_254_740_991 && version < item_version)
}

/// `legalPortalUploadFingerprintInput`: the JSON array of only the fields
/// already captured in the caller's upload draft. The recovery fingerprint
/// is the sha256 of this exact string; it is not an authority token.
pub fn upload_fingerprint_input(
    share_id: &str,
    name: &str,
    media_type: &str,
    byte_len: usize,
    checksum: &str,
) -> String {
    serde_json::json!([share_id, name, media_type, byte_len, checksum]).to_string()
}

/// Exact `LegalPortalUploadNotApplied` outcome object.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalUploadNotAppliedWire {
    pub id: String,
    pub outcome: String,
    pub request_fingerprint: String,
}

/// Exact `portalUploadRecovery` result shape: the applied receipt replay
/// (`{id}`) or the proven not-applied outcome. No outcome is `None` in the
/// application handler (the retired adapter's `null`), never this shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PortalUploadRecoveryWire {
    Applied(PortalUploadAppliedWire),
    NotApplied(PortalUploadNotAppliedEnvelope),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PortalUploadAppliedWire {
    pub id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalUploadNotAppliedEnvelope {
    pub upload_outcome: PortalUploadNotAppliedWire,
}

/// The retired command/upload keys are Zod UUID strings. Any version nibble
/// is accepted; the hyphenated 8-4-4-4-12 hex shape is the whole contract.
pub fn valid_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

/// Full share facts (`legal_rd_portal_share_open` consumed columns) behind
/// the download, command and upload continuations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalShareFullWire {
    pub id: String,
    pub item_id: String,
    pub document_id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub item_version: i64,
    pub kind: String,
}

/// Consumed columns of the download document row
/// (`legal_rd_portal_document`): a document with an `object_key` but no
/// attachment link has not migrated to the attachment lifecycle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalDocumentWire {
    pub id: String,
    pub name: String,
    pub object_key: Option<String>,
    pub attachment_link_id: Option<String>,
}

/// Exact `portalDetail` result shape. `doc` is the raw document-summary row
/// (or `null` when absent); comments, envelopes and billing are raw rows.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalDetailWire {
    pub share_id: String,
    pub doc: Option<serde_json::Value>,
    pub comments: Vec<serde_json::Value>,
    pub envelopes: Vec<serde_json::Value>,
    pub kind: String,
    pub billing: Vec<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_key_and_predicate_bounds_match_the_retired_guards() {
        assert!(valid_slug("acme"));
        assert!(valid_slug("north-star_1"));
        assert!(!valid_slug(""));
        assert!(!valid_slug("Acme"));
        assert!(!valid_slug("a/b"));
        assert!(valid_key("k"));
        assert!(!valid_key(""));
        assert!(!valid_key(&"x".repeat(MAX_KEY_UNITS + 1)));
        assert!(valid_predicate("TRUE"));
        assert!(!valid_predicate("TRUE OR 1=1"));
        assert!(!valid_predicate("TRUE; DROP TABLE legal_shares"));
    }

    #[test]
    fn share_id_bounds_match_the_path_segment() {
        assert!(valid_share_id("s1"));
        assert!(!valid_share_id(""));
        assert!(!valid_share_id("a/b"));
        assert!(!valid_share_id(&"x".repeat(MAX_SHARE_ID_UNITS + 1)));
    }

    #[test]
    fn detail_wire_shape_is_the_retired_aggregate() {
        let detail = PortalDetailWire {
            share_id: "s1".into(),
            doc: Some(serde_json::json!({"id":"d1"})),
            comments: vec![],
            envelopes: vec![],
            kind: "standard".into(),
            billing: vec![],
        };
        assert_eq!(
            serde_json::to_value(&detail).unwrap(),
            serde_json::json!({"shareId":"s1","doc":{"id":"d1"},"comments":[],"envelopes":[],"kind":"standard","billing":[]})
        );
    }

    #[test]
    fn body_validation_is_strict() {
        for json in [
            r#"{"pinnedIds":null,"expectedVersion":0}"#,
            r#"{"pinnedIds":["share:a"],"expectedVersion":2}"#,
        ] {
            let body: QuickAccessBody = serde_json::from_str(json).unwrap();
            assert!(valid_body(&body), "{json}");
        }
        for json in [
            r#"{"pinnedIds":["share:a"],"expectedVersion":-1}"#,
            r#"{"pinnedIds":["share:a","share:a"],"expectedVersion":0}"#,
            r#"{"pinnedIds":[""],"expectedVersion":0}"#,
            r#"{"pinnedIds":["a","b","c","d","e","f","g"],"expectedVersion":0}"#,
        ] {
            let body: QuickAccessBody = serde_json::from_str(json).unwrap();
            assert!(!valid_body(&body), "{json}");
        }
        for json in [
            r#"{"pinnedIds":null,"expectedVersion":0,"extra":1}"#,
            r#"{"pinnedIds":0,"expectedVersion":0}"#,
        ] {
            assert!(
                serde_json::from_str::<QuickAccessBody>(json).is_err(),
                "{json}"
            );
        }
        let big = format!(
            r#"{{"pinnedIds":["{}"],"expectedVersion":0}}"#,
            "x".repeat(241)
        );
        let body: QuickAccessBody = serde_json::from_str(&big).unwrap();
        assert!(!valid_body(&body));
    }

    #[test]
    fn wire_shapes_are_byte_exact_and_have_no_destination_fields() {
        let share = PortalShareWire {
            id: "s1".into(),
            document_id: "d1".into(),
            expires_at: 99,
            user_id: None,
            name: "Draft".into(),
            version: 2,
            checksum: "abc".into(),
        };
        assert_eq!(share.pin_id(), "share:s1");
        let rows = serde_json::to_value(vec![share]).unwrap();
        assert_eq!(rows[0].as_object().unwrap().len(), 7);
        assert_eq!(rows[0]["document_id"], serde_json::json!("d1"));
        let pref = serde_json::to_value(QuickAccessPreferenceWire {
            pinned_ids: Some(vec!["share:s1".into()]),
            version: 3,
        })
        .unwrap();
        assert_eq!(
            pref,
            serde_json::json!({"pinnedIds": ["share:s1"], "version": 3})
        );
    }

    #[test]
    fn uuid_and_upload_media_bounds_match_the_retired_guards() {
        assert!(valid_uuid("123e4567-e89b-12d3-a456-426614174000"));
        assert!(valid_uuid("123E4567-E89B-12D3-A456-426614174000"));
        assert!(!valid_uuid("123e4567e89b12d3a456426614174000"));
        assert!(!valid_uuid("123e4567-e89b-12d3-a456"));
        assert!(!valid_uuid("zze4567-e89b-12d3-a456-426614174000"));
        assert!(!valid_uuid(""));
        assert!(valid_upload_media(UPLOAD_PDF_MEDIA, b"%PDF-1.7"));
        assert!(!valid_upload_media(UPLOAD_PDF_MEDIA, b"%PD"));
        assert!(!valid_upload_media(UPLOAD_PDF_MEDIA, b"PK\x03\x04"));
        assert!(valid_upload_media(UPLOAD_DOCX_MEDIA, b"PK\x03\x04"));
        assert!(!valid_upload_media(UPLOAD_DOCX_MEDIA, b"P"));
        assert!(!valid_upload_media("text/plain", b"%PDF-"));
    }

    fn stage(expected_target_version: Option<i64>) -> PortalRecoveryStageWire {
        PortalRecoveryStageWire {
            scope_matches: 1,
            recovery_draft: 1,
            checksum_sha256: "sum".into(),
            media_type: UPLOAD_PDF_MEDIA.into(),
            bytes: 9,
            expected_target_version,
            image: Some("img".into()),
        }
    }

    #[test]
    fn recovery_stage_predicate_and_fingerprint_match_the_retired_witness() {
        assert!(stage_proves_not_applied(
            &stage(Some(2)),
            "sum",
            UPLOAD_PDF_MEDIA,
            9,
            3
        ));
        for (candidate, item_version) in [
            (stage(Some(3)), 3),
            (stage(Some(4)), 3),
            (stage(None), 3),
            (stage(Some(9_007_199_254_740_992)), i64::MAX),
        ] {
            assert!(!stage_proves_not_applied(
                &candidate,
                "sum",
                UPLOAD_PDF_MEDIA,
                9,
                item_version
            ));
        }
        let mut unscoped = stage(Some(2));
        unscoped.scope_matches = 0;
        assert!(!stage_proves_not_applied(
            &unscoped,
            "sum",
            UPLOAD_PDF_MEDIA,
            9,
            3
        ));
        let mut bound = stage(Some(2));
        bound.recovery_draft = 0;
        assert!(!stage_proves_not_applied(
            &bound,
            "sum",
            UPLOAD_PDF_MEDIA,
            9,
            3
        ));
        assert!(!stage_proves_not_applied(
            &stage(Some(2)),
            "other",
            UPLOAD_PDF_MEDIA,
            9,
            3
        ));
        assert!(!stage_proves_not_applied(
            &stage(Some(2)),
            "sum",
            UPLOAD_DOCX_MEDIA,
            9,
            3
        ));
        assert!(!stage_proves_not_applied(
            &stage(Some(2)),
            "sum",
            UPLOAD_PDF_MEDIA,
            8,
            3
        ));
        assert_eq!(
            upload_fingerprint_input("s1", "Reply.pdf", UPLOAD_PDF_MEDIA, 9, "sum"),
            r#"["s1","Reply.pdf","application/pdf",9,"sum"]"#
        );
    }

    #[test]
    fn recovery_wire_shapes_are_the_exact_retired_results() {
        let applied =
            serde_json::to_value(PortalUploadRecoveryWire::Applied(PortalUploadAppliedWire {
                id: "k1".into(),
            }))
            .unwrap();
        assert_eq!(applied, serde_json::json!({"id":"k1"}));
        let not_applied = serde_json::to_value(PortalUploadRecoveryWire::NotApplied(
            PortalUploadNotAppliedEnvelope {
                upload_outcome: PortalUploadNotAppliedWire {
                    id: "k1".into(),
                    outcome: "not-applied".into(),
                    request_fingerprint: "fp".into(),
                },
            },
        ))
        .unwrap();
        assert_eq!(
            not_applied,
            serde_json::json!({"uploadOutcome":{"id":"k1","outcome":"not-applied","requestFingerprint":"fp"}})
        );
    }

    fn fragments() -> PortalPurchaseFragments {
        PortalPurchaseFragments {
            contracts:
                "((EXISTS(SELECT 1 FROM company_package_grants WHERE company_id=i.company_id)))"
                    .into(),
            matters:
                "((EXISTS(SELECT 1 FROM company_package_grants WHERE company_id=i.company_id)))"
                    .into(),
            obligations:
                "((EXISTS(SELECT 1 FROM company_package_grants WHERE company_id=i.company_id)))"
                    .into(),
            documents:
                "((EXISTS(SELECT 1 FROM company_package_grants WHERE company_id=i.company_id)))"
                    .into(),
            access:
                "((EXISTS(SELECT 1 FROM company_package_grants WHERE company_id=i.company_id)))"
                    .into(),
            scheduled: "TRUE".into(),
        }
    }

    #[test]
    fn enforced_predicate_composition_matches_the_retired_ts_shape() {
        let probe =
            "((EXISTS(SELECT 1 FROM company_package_grants WHERE company_id=i.company_id)))";
        let item = portal_item_predicate("i", &fragments()).unwrap();
        assert_eq!(
            item,
            format!(
                "((i.kind IN ('contract','template') AND {probe}) OR (i.kind IN ('request','matter','counsel','ip') AND {probe}) OR (i.kind IN ('obligation','compliance','license','corporate','privacy','rule') AND {probe}))"
            )
        );
        let enforced = portal_purchase_predicate("i", &fragments()).unwrap();
        assert_eq!(
            enforced,
            format!(
                "EXISTS(WITH legal_portal_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM legal_portal_purchase_clock WHERE {item} AND {probe} AND {probe} AND TRUE)"
            )
        );
        assert!(valid_predicate(&enforced));
        // Tampered compositions fail closed.
        assert!(!valid_predicate(
            &enforced.replace("legal_portal_purchase_clock", "other_clock")
        ));
        assert!(!valid_predicate(&format!(
            "{enforced}; DROP TABLE legal_shares"
        )));
        assert!(!valid_predicate(&enforced[..enforced.len() - 1]));
        assert!(!valid_predicate(
            "EXISTS(WITH legal_portal_purchase_clock AS MATERIALIZED (SELECT 1) SELECT 1 FROM legal_portal_purchase_clock WHERE TRUE)"
        ));
    }

    #[test]
    fn predicate_branches_fail_closed_without_mode_or_fragments() {
        use PortalEnforcementMode::{Disabled, Enforced, Shadow};
        let frags = fragments();
        assert_eq!(
            portal_purchase_predicate_for(Some(Disabled), false, "i", None).as_deref(),
            Some("TRUE")
        );
        assert_eq!(
            portal_purchase_predicate_for(Some(Shadow), false, "i", None).as_deref(),
            Some("TRUE")
        );
        // Strict history is enforced even when the mode is disabled.
        let strict =
            portal_purchase_predicate_for(Some(Disabled), true, "i", Some(&frags)).unwrap();
        assert!(valid_predicate(&strict));
        assert_eq!(
            portal_purchase_predicate_for(Some(Enforced), false, "i", Some(&frags)).as_deref(),
            Some(strict.as_str())
        );
        // Unresolved mode, missing fragments, bad alias and hostile or
        // unbalanced fragments all fail closed on every branch.
        assert_eq!(
            portal_purchase_predicate_for(None, false, "i", Some(&frags)),
            None
        );
        assert_eq!(
            portal_purchase_predicate_for(None, true, "i", Some(&frags)),
            None
        );
        assert_eq!(
            portal_purchase_predicate_for(Some(Enforced), false, "i", None),
            None
        );
        assert_eq!(
            portal_purchase_predicate_for(Some(Disabled), true, "i", None),
            None
        );
        assert_eq!(
            portal_purchase_predicate_for(Some(Enforced), false, "x", Some(&frags)),
            None
        );
        assert_eq!(
            portal_purchase_predicate_for(Some(Enforced), false, "i; DROP", Some(&frags)),
            None
        );
        for hostile in [
            "TRUE; DROP TABLE legal_shares",
            "((EXISTS(SELECT 1))",                    // unbalanced
            "((EXISTS(SELECT 1 FROM t WHERE x=?)))",  // bind placeholder
            "((EXISTS(SELECT 1 FROM t WHERE x=$1)))", // bind placeholder
            "1=1 -- comment",
            "",
        ] {
            let mut bad = frags.clone();
            bad.documents = hostile.into();
            assert!(!bad.valid(), "{hostile}");
            assert_eq!(
                portal_purchase_predicate_for(Some(Enforced), false, "i", Some(&bad)),
                None,
                "{hostile}"
            );
        }
        assert_eq!(PortalEnforcementMode::parse("enforced"), Some(Enforced));
        assert_eq!(PortalEnforcementMode::parse("Enforced"), None);
        assert_eq!(PortalEnforcementMode::parse(""), None);
    }

    #[test]
    fn kind_capability_mapping_matches_the_retired_groups() {
        for kind in ["contract", "template"] {
            assert_eq!(legal_kind_capability(kind), "legal.contracts");
        }
        for kind in ["request", "matter", "counsel", "ip"] {
            assert_eq!(legal_kind_capability(kind), "legal.matters");
        }
        for kind in [
            "obligation",
            "compliance",
            "license",
            "corporate",
            "privacy",
            "rule",
            "standard",
        ] {
            assert_eq!(legal_kind_capability(kind), "legal.obligations", "{kind}");
        }
    }

    #[test]
    fn original_plan_selection_matches_every_retired_branch() {
        let enforced = portal_purchase_predicate("i", &fragments()).unwrap();
        // Open purchase wins first, whatever the schedule looks like.
        assert_eq!(
            portal_original_plan(
                "TRUE",
                "EXISTS(SELECT 1 FROM engineering_verification_contexts)",
                false,
                false,
                true
            ),
            Some(PortalOriginalPlan::Open)
        );
        // Enforced purchase with a TRUE schedule selects the enforced kind.
        assert_eq!(
            portal_original_plan(&enforced, "TRUE", false, false, false),
            Some(PortalOriginalPlan::Enforced)
        );
        assert_eq!(PortalOriginalPlan::Enforced.kind(), ORIGINAL_ENFORCED_KIND);
        let prod_scheduled = "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal' AND f.rollout_state IN ('pilot','available') AND FALSE)";
        let mut prod_frags = fragments();
        prod_frags.scheduled = prod_scheduled.into();
        let prod_purchase = portal_purchase_predicate("i", &prod_frags).unwrap();
        assert_eq!(
            portal_original_plan(&prod_purchase, prod_scheduled, true, true, false),
            Some(PortalOriginalPlan::Prod)
        );
        // Production shape outside production, or with a non-FALSE
        // engineering predicate, is no plan at all.
        assert_eq!(
            portal_original_plan(&prod_purchase, prod_scheduled, false, true, false),
            None
        );
        assert_eq!(
            portal_original_plan(&prod_purchase, prod_scheduled, true, false, false),
            None
        );
        let eng_scheduled = "EXISTS(SELECT 1 FROM engineering_verification_contexts c WHERE c.company_id=i.company_id)";
        let mut eng_frags = fragments();
        eng_frags.scheduled = eng_scheduled.into();
        let eng_purchase = portal_purchase_predicate("i", &eng_frags).unwrap();
        assert_eq!(
            portal_original_plan(&eng_purchase, eng_scheduled, false, false, true),
            Some(PortalOriginalPlan::Eng)
        );
        assert_eq!(
            PortalOriginalPlan::Eng.kind(),
            "legal_rd_portal_original_image_eng"
        );
        assert_eq!(
            portal_original_plan(&eng_purchase, eng_scheduled, false, false, false),
            None
        );
        // A predicate not composed from this scheduled fragment never matches.
        assert_eq!(
            portal_original_plan(&enforced, prod_scheduled, true, true, false),
            None
        );
        assert_eq!(
            portal_original_plan(
                "EXISTS(SELECT 1)",
                "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal')",
                true,
                true,
                false
            ),
            None
        );
    }
}
