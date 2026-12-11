//! Native system-evidence bind for platform_administration.
//!
//! Owner-local successor of the retained TypeScript
//! `application/system-evidence.ts` orchestration: strict input, Company
//! scope with fresh MFA, target permission, locked owner row, attachment
//! preparation (files composition port), then the owner version advance.
//! Routes: IAM review/migration evidence and technology provisioning
//! evidence POSTs under a registered Holding.

mod application;
mod domain;
mod http;
mod postgres;

pub use application::{
    SystemEvidenceFuture, SystemEvidencePorts, authorize_company_with_mfa,
    authorize_permission, bind_system_evidence,
};
pub use domain::{
    ADVANCE_IAM_MIGRATION_SQL, ADVANCE_IAM_REVIEW_SQL, ADVANCE_PEOPLE_PROVISION_OPERATION_SQL,
    LOCK_IAM_MIGRATION_SQL, LOCK_IAM_REVIEW_SQL, LOCK_PEOPLE_PROVISION_OPERATION_SQL,
    MAX_COMPANY, MAX_ID, MAX_SETS, SystemEvidenceActor, SystemEvidenceInput,
    SystemEvidenceTarget, company_scope_required, fresh_mfa_required, input_invalid,
    owner_not_found, permission_required, require_company_with_fresh_mfa, require_permission,
    stale_version, valid_company, valid_id,
};
pub use http::{
    SystemEvidenceBindCommand, SystemEvidenceHttpBackend, SystemEvidenceHttpFuture,
    SystemEvidenceHttpRequest, SystemEvidenceHttpResponse, SystemEvidenceHttpTarget,
    system_evidence_router,
};
pub use postgres::{PgSystemEvidenceBind, bind_system_evidence_on_pool};
