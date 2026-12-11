//! Owner-local backend for the native Billing evidence-transfer router.
//!
//! Composition binds the session, scanner, byte-store and intake ports per
//! registered Holding target; all defaults fail closed (503).
pub use crate::adapters::evidence_transfer_backend::{
    BillingEvidenceIntake, BillingEvidenceScannerPort, BillingEvidenceSessionPort,
    BillingEvidenceTransferBackend, FailClosedBillingEvidenceScannerPort,
    FailClosedBillingEvidenceSessionPort, InMemoryEvidenceByteStore,
};
