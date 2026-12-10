//! Native Support ticket purchase gate (`requirePurchase` history
//! purpose) + gate-then-read helper for the Files support-ticket
//! read path. See the adapter module docs for provenance and the
//! composition binding contract (Commercial reader port,
//! fail-loud default, disabled short-circuit).

pub use crate::adapters::support_ticket_purchase::{
    NoSupportEvidencePurchasePort, NoSupportTicketPurchasePort, SupportEvidencePurchasePort,
    SupportPackageEnforcementMode, SupportTicketPurchaseCode, SupportTicketPurchaseDecision,
    SupportTicketPurchaseFacts, SupportTicketPurchasePort,
    read_support_evidence_ticket_after_gates, read_support_ticket_after_purchase_gate,
    require_support_evidence_purchase, require_support_evidence_purchase_with_mode,
    require_support_ticket_purchase, require_support_ticket_purchase_with_mode,
    support_evidence_purchase_decision, support_evidence_settle_allowed_with_mode,
    support_evidence_settle_existing, support_package_enforcement_mode,
    support_package_enforcement_mode_with, support_ticket_purchase_decision,
};
