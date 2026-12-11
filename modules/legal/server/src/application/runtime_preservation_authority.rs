//! Runtime-preservation destruction assertion (validate path only).
//!
//! Port of TS `assertDestruction` (`application/runtime-preservation-authority.ts:5`):
//! a missing destruction row is `LEGAL_DESTRUCTION_NOT_AUTHORIZED`, any requested
//! key outside `manifest.keys` is `LEGAL_DESTRUCTION_SCOPE`, and only then is the
//! retained manifest revalidated against current Legal/Files facts. Fetching the
//! destruction row (`requireLegalRetentionDeletion` + the
//! `legal_rd_runtime_preservation` native read) stays with the caller/composition
//! owner until dispatch; the caller supplies the row here.
use std::future::Future;

use erpx_platform_shared_server::public::{BusinessError, FailureKind};

use crate::application::destruction_sources::LegalDestructionManifest;

/// One retained destruction row as read by the caller: its parsed manifest plus
/// the item/company it was authorized for (TS `row.manifest`/`item_id`/`company_id`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimePreservationDestruction {
    pub manifest: LegalDestructionManifest,
    pub item_id: String,
    pub company_id: String,
}

/// Manifest revalidation port (TS `repository.validate(itemId, companyId, manifest)`).
/// The Pg implementation delegates to `validate_legal_destruction_manifest` in
/// `adapters/postgres_destruction.rs` (the w136 in-crate port).
pub trait RuntimePreservationValidateFacts {
    type Error: From<BusinessError> + Send;
    fn validate(
        &mut self,
        item_id: &str,
        company_id: &str,
        manifest: &LegalDestructionManifest,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

/// Assert that every requested key is covered by the retained destruction
/// manifest, then revalidate that manifest. Mirrors TS `assertDestruction`
/// exactly: authorization (row present) before scope before validation.
pub async fn assert_destruction<P: RuntimePreservationValidateFacts>(
    facts: &mut P,
    keys: &[String],
    row: Option<&RuntimePreservationDestruction>,
) -> Result<(), P::Error> {
    let row = row.ok_or_else(|| {
        BusinessError::new(
            FailureKind::Forbidden,
            "LEGAL_DESTRUCTION_NOT_AUTHORIZED",
            "The retained destruction is not authorized for these keys.",
        )
    })?;
    if keys.iter().any(|key| !row.manifest.keys.contains(key)) {
        return Err(BusinessError::new(
            FailureKind::Conflict,
            "LEGAL_DESTRUCTION_SCOPE",
            "The retained destruction source changed or is shared.",
        )
        .into());
    }
    facts
        .validate(&row.item_id, &row.company_id, &row.manifest)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Facts {
        calls: Vec<(String, String, Vec<String>)>,
    }
    impl RuntimePreservationValidateFacts for Facts {
        type Error = BusinessError;
        async fn validate(
            &mut self,
            item_id: &str,
            company_id: &str,
            manifest: &LegalDestructionManifest,
        ) -> Result<(), BusinessError> {
            self.calls
                .push((item_id.into(), company_id.into(), manifest.keys.clone()));
            Ok(())
        }
    }

    fn row() -> RuntimePreservationDestruction {
        RuntimePreservationDestruction {
            manifest: LegalDestructionManifest {
                documents: vec![],
                uploads: vec![],
                keys: vec!["k1".into(), "k2".into()],
                canonical_sources: vec![],
            },
            item_id: "item-1".into(),
            company_id: "company-1".into(),
        }
    }

    #[tokio::test]
    async fn missing_row_is_not_authorized_and_never_validates() {
        let mut facts = Facts { calls: vec![] };
        let err = assert_destruction(&mut facts, &["k1".into()], None)
            .await
            .unwrap_err();
        assert_eq!(err.code, "LEGAL_DESTRUCTION_NOT_AUTHORIZED");
        assert!(facts.calls.is_empty());
    }

    #[tokio::test]
    async fn out_of_scope_key_fails_before_validate() {
        let mut facts = Facts { calls: vec![] };
        let row = row();
        let err = assert_destruction(&mut facts, &["k2".into(), "other".into()], Some(&row))
            .await
            .unwrap_err();
        assert_eq!(err.code, "LEGAL_DESTRUCTION_SCOPE");
        assert!(facts.calls.is_empty());
    }

    #[tokio::test]
    async fn in_scope_keys_validate_row_manifest_once() {
        let mut facts = Facts { calls: vec![] };
        let row = row();
        assert_destruction(&mut facts, &["k1".into()], Some(&row))
            .await
            .unwrap();
        assert_eq!(
            facts.calls,
            vec![(
                "item-1".to_string(),
                "company-1".to_string(),
                vec!["k1".to_string(), "k2".to_string()]
            )]
        );
        // Empty requested keys are trivially in scope, as in TS `keys.some(...)`.
        assert_destruction(&mut facts, &[], Some(&row)).await.unwrap();
        assert_eq!(facts.calls.len(), 2);
    }
}
