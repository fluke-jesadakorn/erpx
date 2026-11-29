//! Stable public surface for the native guided-intake owner contract.
//!
//! Composition supplies the real reqwest AI transport through `GuidedIntakeAi`;
//! the owner keeps the wire shapes, validation and draft rules.

pub use crate::application::guided_intake::{
    ai_config_missing, ai_transport_failed, clean_draft, guided_intake_options, intake_fields,
    intake_missing, parse_model_content, parse_model_output, prepare_guided_intake,
    validate_proposal, GuidedIntakeAction, GuidedIntakeAi, GuidedIntakeAiFuture,
    GuidedIntakeAiRequest, GuidedIntakeAiResponse, GuidedIntakeOptions, GuidedIntakeRequest,
    GuidedIntakeResult,
    GuidedIntakeRuntime, IntakeGovernance, IntakeIntent, IntakeProvider, IntakeSource,
    InvocationOutcome, ModelOutput, PreviousIntake, PrepareInput, ValidatedProposal,
    MAX_CONTEXT_PATH_LENGTH, MAX_MESSAGE_LENGTH, MIN_MESSAGE_LENGTH,
};
