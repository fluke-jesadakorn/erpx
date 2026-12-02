//! The Runtime-owned Executive report generation queue.

pub use crate::adapters::executive_generation_postgres::{
    CurrentExecutiveGenerationSource, ExecutiveGenerationLease, ExecutiveGenerationReport,
    PgExecutiveGeneration, QueuedExecutiveGeneration, load_current_executive_generation_source,
};
use erpx_platform_shared_server::public::BusinessError;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExecutiveGenerationInput {
    pub question: String,
    pub selected_widget: Option<String>,
}

impl ExecutiveGenerationInput {
    pub fn parse(body: &[u8]) -> Result<Self, BusinessError> {
        let invalid = || {
            BusinessError::invalid(
                "EXECUTIVE_GENERATION_INVALID",
                "Enter a question and choose an existing report widget if needed.",
            )
        };
        let mut input: Self = serde_json::from_slice(body).map_err(|_| invalid())?;
        input.question = input.question.trim().to_owned();
        if !(3..=8_000).contains(&input.question.encode_utf16().count())
            || input
                .selected_widget
                .as_ref()
                .is_some_and(|value| value.encode_utf16().count() > 80)
        {
            return Err(invalid());
        }
        Ok(input)
    }
}
