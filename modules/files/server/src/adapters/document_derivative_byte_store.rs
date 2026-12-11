//! Owner-local byte-store adapters for document-page derivatives.
//!
//! `InMemoryDocumentDerivativeByteStore` is the test/composition-wiring
//! implementation: it enforces the pure domain put gate and verifies the
//! SHA-256 of the supplied bytes before storing, so tests exercise the same
//! fail-closed rules a durable adapter must. `UnavailableDocumentDerivativeByteStore`
//! is the fail-closed default: every operation errors until the composition
//! root binds a durable Postgres/MinIO implementation of
//! [`DocumentDerivativeByteStore`] — no default ever silently accepts bytes.
use crate::application::document_derivative::{DocumentDerivativeByteStore, StoreFuture};
use crate::domain::document_derivative::{
    DerivativeByteStat, valid_derivative_object_key, validate_derivative_put,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Mutex;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "DOCUMENT_DERIVATIVE_STORE_UNAVAILABLE",
        "The native document writer is unavailable.",
    )
}

fn invalid_key() -> BusinessError {
    BusinessError::invalid(
        "DERIVATIVE_OBJECT_KEY_INVALID",
        "The derivative object key is invalid.",
    )
}

struct StoredObject {
    bytes: Vec<u8>,
    checksum_sha256: String,
}

/// In-memory store for tests and local wiring checks. Bytes are copied in,
/// never shared with the caller, and `stat` reflects exactly what `put`
/// stored; `delete` of a missing key succeeds (replay-safe).
#[derive(Default)]
pub struct InMemoryDocumentDerivativeByteStore {
    objects: Mutex<HashMap<String, StoredObject>>,
}

impl InMemoryDocumentDerivativeByteStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Stored byte count, for test assertions only.
    pub fn len(&self) -> usize {
        self.objects.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl DocumentDerivativeByteStore for InMemoryDocumentDerivativeByteStore {
    fn put<'a>(&'a self, key: &'a str, bytes: &'a [u8], checksum: &'a str) -> StoreFuture<'a, ()> {
        let result = validate_derivative_put(key, bytes.len(), checksum).and_then(|()| {
            if hex::encode(Sha256::digest(bytes)) != checksum {
                return Err(BusinessError::invalid(
                    "DERIVATIVE_CHECKSUM_MISMATCH",
                    "The derivative checksum does not match the page bytes.",
                ));
            }
            self.objects.lock().unwrap().insert(
                key.to_owned(),
                StoredObject {
                    bytes: bytes.to_vec(),
                    checksum_sha256: checksum.to_owned(),
                },
            );
            Ok(())
        });
        Box::pin(async move { result })
    }

    fn delete<'a>(&'a self, key: &'a str) -> StoreFuture<'a, ()> {
        let result = if valid_derivative_object_key(key) {
            self.objects.lock().unwrap().remove(key);
            Ok(())
        } else {
            Err(invalid_key())
        };
        Box::pin(async move { result })
    }

    fn stat<'a>(&'a self, key: &'a str) -> StoreFuture<'a, Option<DerivativeByteStat>> {
        let result = if valid_derivative_object_key(key) {
            Ok(self
                .objects
                .lock()
                .unwrap()
                .get(key)
                .map(|object| DerivativeByteStat {
                    bytes: object.bytes.len() as u64,
                    checksum_sha256: object.checksum_sha256.clone(),
                }))
        } else {
            Err(invalid_key())
        };
        Box::pin(async move { result })
    }
}

/// Fail-closed default store. Bind this (or `PgDocumentDerivativeBackend::new_fail_closed`)
/// until composition supplies the durable MinIO/Postgres implementation.
#[derive(Default)]
pub struct UnavailableDocumentDerivativeByteStore;

impl DocumentDerivativeByteStore for UnavailableDocumentDerivativeByteStore {
    fn put<'a>(&'a self, _key: &'a str, _bytes: &'a [u8], _checksum: &'a str) -> StoreFuture<'a, ()> {
        Box::pin(async { Err(unavailable()) })
    }

    fn delete<'a>(&'a self, _key: &'a str) -> StoreFuture<'a, ()> {
        Box::pin(async { Err(unavailable()) })
    }

    fn stat<'a>(&'a self, _key: &'a str) -> StoreFuture<'a, Option<DerivativeByteStat>> {
        Box::pin(async { Err(unavailable()) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg() -> Vec<u8> {
        vec![0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]
    }

    fn checksum(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    #[tokio::test]
    async fn put_stat_delete_roundtrip_and_replay_safe_delete() {
        let store = InMemoryDocumentDerivativeByteStore::new();
        let bytes = jpeg();
        let digest = checksum(&bytes);
        let key = "acme/document-pages/derivative-1";
        assert_eq!(store.stat(key).await.unwrap(), None);
        store.put(key, &bytes, &digest).await.unwrap();
        assert_eq!(
            store.stat(key).await.unwrap(),
            Some(DerivativeByteStat {
                bytes: bytes.len() as u64,
                checksum_sha256: digest,
            })
        );
        store.delete(key).await.unwrap();
        assert_eq!(store.stat(key).await.unwrap(), None);
        // Replay: deleting an already-deleted key succeeds.
        store.delete(key).await.unwrap();
        assert!(store.is_empty());
    }

    #[tokio::test]
    async fn put_rejects_mismatched_checksum_and_bad_keys() {
        let store = InMemoryDocumentDerivativeByteStore::new();
        let bytes = jpeg();
        let wrong = checksum(b"different bytes");
        let error = store
            .put("acme/document-pages/d1", &bytes, &wrong)
            .await
            .unwrap_err();
        assert_eq!(error.code, "DERIVATIVE_CHECKSUM_MISMATCH");
        assert_eq!(
            store
                .put("../escape", &bytes, &checksum(&bytes))
                .await
                .unwrap_err()
                .code,
            "DERIVATIVE_OBJECT_KEY_INVALID"
        );
        assert_eq!(
            store.delete("../escape").await.unwrap_err().code,
            "DERIVATIVE_OBJECT_KEY_INVALID"
        );
        assert_eq!(
            store.stat("../escape").await.unwrap_err().code,
            "DERIVATIVE_OBJECT_KEY_INVALID"
        );
        assert!(store.is_empty());
    }

    #[tokio::test]
    async fn unavailable_store_fails_closed_on_every_operation() {
        let store = UnavailableDocumentDerivativeByteStore;
        let bytes = jpeg();
        let digest = checksum(&bytes);
        for error in [
            store.put("acme/document-pages/d1", &bytes, &digest).await.unwrap_err(),
            store.delete("acme/document-pages/d1").await.unwrap_err(),
            store.stat("acme/document-pages/d1").await.unwrap_err(),
        ] {
            assert_eq!(error.code, "DOCUMENT_DERIVATIVE_STORE_UNAVAILABLE");
            assert_eq!(error.kind, FailureKind::Unavailable);
        }
    }
}
