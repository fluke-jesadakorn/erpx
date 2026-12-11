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

/// The unenforced purchase predicate is the only one this slice executes. In
/// enforced mode the Legal owner supplies a dynamic commercial predicate that
/// cannot yet be reproduced without a cross-owner bridge.
pub const PURCHASE_PREDICATE_OPEN: &str = "TRUE";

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

pub fn valid_predicate(value: &str) -> bool {
    value == PURCHASE_PREDICATE_OPEN
}

/// Bounded share id path segment. The retired detail reader accepted any
/// non-empty segment and let the owner SELECT miss; the bound only rejects
/// segments that cannot be a stored share id.
pub fn valid_share_id(value: &str) -> bool {
    !value.is_empty()
        && value.encode_utf16().count() <= MAX_SHARE_ID_UNITS
        && !value.contains('/')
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
        || (media_type == UPLOAD_DOCX_MEDIA && bytes.first() == Some(&b'P') && bytes.get(1) == Some(&b'K'))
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
            assert!(serde_json::from_str::<QuickAccessBody>(json).is_err(), "{json}");
        }
        let big = format!(r#"{{"pinnedIds":["{}"],"expectedVersion":0}}"#, "x".repeat(241));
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
        assert!(stage_proves_not_applied(&stage(Some(2)), "sum", UPLOAD_PDF_MEDIA, 9, 3));
        for (candidate, item_version) in [
            (stage(Some(3)), 3),
            (stage(Some(4)), 3),
            (stage(None), 3),
            (stage(Some(9_007_199_254_740_992)), i64::MAX),
        ] {
            assert!(!stage_proves_not_applied(
                &candidate, "sum", UPLOAD_PDF_MEDIA, 9, item_version
            ));
        }
        let mut unscoped = stage(Some(2));
        unscoped.scope_matches = 0;
        assert!(!stage_proves_not_applied(&unscoped, "sum", UPLOAD_PDF_MEDIA, 9, 3));
        let mut bound = stage(Some(2));
        bound.recovery_draft = 0;
        assert!(!stage_proves_not_applied(&bound, "sum", UPLOAD_PDF_MEDIA, 9, 3));
        assert!(!stage_proves_not_applied(&stage(Some(2)), "other", UPLOAD_PDF_MEDIA, 9, 3));
        assert!(!stage_proves_not_applied(&stage(Some(2)), "sum", UPLOAD_DOCX_MEDIA, 9, 3));
        assert!(!stage_proves_not_applied(&stage(Some(2)), "sum", UPLOAD_PDF_MEDIA, 8, 3));
        assert_eq!(
            upload_fingerprint_input("s1", "Reply.pdf", UPLOAD_PDF_MEDIA, 9, "sum"),
            r#"["s1","Reply.pdf","application/pdf",9,"sum"]"#
        );
    }

    #[test]
    fn recovery_wire_shapes_are_the_exact_retired_results() {
        let applied = serde_json::to_value(PortalUploadRecoveryWire::Applied(
            PortalUploadAppliedWire { id: "k1".into() },
        ))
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
}
