//! Public owner-local contract for the native document-page derivative command.
//!
//! Composition owns the current actor, the owning expense authority, the byte
//! store, the registered Holding targets and the serializable unit. This module
//! exports only stable Files types, ports and router constructors.
pub use crate::adapters::document_derivative_http::{
    document_derivative_router, DocumentDerivativeBackend, DocumentDerivativeReply,
    DocumentDerivativeSaveRequest, DocumentDerivativeTarget,
};
pub use crate::adapters::document_derivative_authority::PgExpenseDerivativeAuthority;
pub use crate::adapters::document_derivative_actor::{
    command_actor_from_facts, DerivativeIdentityFacts, DerivativeIdentityPort,
    DerivativeIdentityRequest, HoldingDerivativeIdentityPort,
    SessionDocumentDerivativeActorResolver,
};
pub use crate::adapters::document_derivative_backend::{
    DocumentDerivativeActorContext, DocumentDerivativeActorResolver, PgDocumentDerivativeBackend,
};
pub use crate::adapters::document_derivative_postgres::{
    ExpenseDerivativeAuthority, PgDocumentDerivativePorts,
};
pub use crate::adapters::document_derivative_byte_store::{
    InMemoryDocumentDerivativeByteStore, MinioDerivativeByteStore, MinioDerivativeConfig,
    UnavailableDocumentDerivativeByteStore,
};
pub use crate::application::document_derivative::{
    save_document_page, DocumentDerivativeByteStore, DocumentDerivativePorts, SaveDocumentPage,
    StoreFuture,
};
pub use crate::domain::document_derivative::{
    validate_derivative_put, validate_page, validate_type, valid_derivative_object_key,
    AiActorFacts, AiAllowedInputs, AiClaimFacts, DerivativeAuthority, DerivativeByteStat,
    DocumentDerivativeResult, DocumentPageInput, DocumentPageSource, EvidenceVariant,
    DERIVATIVE_OPERATION, MAX_PAGE_BYTES, MAX_PAGES, accounting_prepared_by, expense_ai_allowed,
    is_derivative_checksum, same_person, stat_matches,
};
