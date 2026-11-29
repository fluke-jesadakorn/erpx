//! Real native AI transport for the guided-intake owner.
//!
//! Provider configuration is read from the same environment as the retained
//! TypeScript path: `AI_BASE_URL`, `AI_API_KEY` and `AI_MODEL`. Every failure
//! (missing configuration, HTTP status, malformed JSON) fails closed with a
//! typed business error; the owner never falls back to a TypeScript writer.

use erpx_operations_server::public::guided_intake::{
    ai_config_missing, ai_transport_failed, GuidedIntakeAi, GuidedIntakeAiFuture,
    GuidedIntakeAiRequest, GuidedIntakeAiResponse,
};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::{json, Value};
use std::time::Duration;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuidedIntakeProviderConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl GuidedIntakeProviderConfig {
    /// Fail closed when any of the three retained environment values is absent
    /// or blank.
    pub fn from_env() -> Result<Self, BusinessError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(mut lookup: impl FnMut(&str) -> Option<String>) -> Result<Self, BusinessError> {
        let base_url = lookup("AI_BASE_URL").ok_or_else(ai_config_missing)?;
        let api_key = lookup("AI_API_KEY").ok_or_else(ai_config_missing)?;
        let model = lookup("AI_MODEL").ok_or_else(ai_config_missing)?;
        if base_url.trim().is_empty()
            || api_key.trim().is_empty()
            || model.trim().is_empty()
            || api_key.chars().any(char::is_control)
        {
            return Err(ai_config_missing());
        }
        Ok(Self {
            base_url: base_url.trim_end_matches('/').to_owned(),
            api_key,
            model,
        })
    }
}

/// Production transport. Requires a crypto provider to be registered for the
/// workspace `reqwest` build; until one is mounted this fails closed with a
/// typed error instead of issuing an unauthenticated request.
#[derive(Clone)]
pub struct ReqwestGuidedIntakeAi {
    client: reqwest::Client,
    config: GuidedIntakeProviderConfig,
}

impl ReqwestGuidedIntakeAi {
    pub fn from_env() -> Result<Self, BusinessError> {
        Self::new(GuidedIntakeProviderConfig::from_env()?)
    }

    pub fn new(config: GuidedIntakeProviderConfig) -> Result<Self, BusinessError> {
        let roots =
            rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let tls = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(|_| ai_transport_failed())?
        .with_root_certificates(roots)
        .with_no_client_auth();
        let client = reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .referer(false)
            .https_only(true)
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .pool_max_idle_per_host(1)
            .build()
            .map_err(|_| ai_transport_failed())?;
        Ok(Self { client, config })
    }

    fn messages(&self, request: &GuidedIntakeAiRequest) -> Vec<Value> {
        let mut messages = vec![json!({"role":"system","content":request.system})];
        if let Some(specialization) = &request.specialization {
            messages.push(json!({"role":"system","content":specialization}));
        }
        messages.push(json!({"role":"user","content":request.user}));
        messages
    }
}

impl GuidedIntakeAi for ReqwestGuidedIntakeAi {
    fn generate(&self, request: GuidedIntakeAiRequest) -> GuidedIntakeAiFuture<'_> {
        Box::pin(async move {
            let url = format!("{}/chat/completions", self.config.base_url);
            let body = json!({
                "model": self.config.model,
                "messages": self.messages(&request),
                "max_tokens": request.max_tokens,
                "temperature": 0,
            });
            let response = self
                .client
                .post(url)
                .header(
                    reqwest::header::AUTHORIZATION,
                    format!("Bearer {}", self.config.api_key),
                )
                .json(&body)
                .send()
                .await
                .map_err(|_| ai_transport_failed())?;
            if !response.status().is_success() {
                return Err(ai_transport_failed());
            }
            let value: Value = response.json().await.map_err(|_| ai_transport_failed())?;
            let content = value
                .get("choices")
                .and_then(Value::as_array)
                .and_then(|choices| choices.first())
                .and_then(|choice| choice.get("message"))
                .and_then(|message| message.get("content"))
                .and_then(Value::as_str)
                .ok_or_else(ai_transport_failed)?;
            let usage = value.get("usage");
            let input_tokens = usage
                .and_then(|usage| usage.get("prompt_tokens"))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            let output_tokens = usage
                .and_then(|usage| usage.get("completion_tokens"))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            Ok(GuidedIntakeAiResponse {
                content: content.to_owned(),
                input_tokens,
                output_tokens,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_config_fails_closed_on_missing_or_blank_values() {
        assert_eq!(
            GuidedIntakeProviderConfig::from_lookup(|_| None),
            Err(ai_config_missing())
        );
        let mut values = [
            ("AI_BASE_URL", "https://ai.example.test/v1"),
            ("AI_API_KEY", "key"),
            ("AI_MODEL", "model"),
        ];
        let config = GuidedIntakeProviderConfig::from_lookup(|name| {
            values
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        })
        .unwrap();
        assert_eq!(config.base_url, "https://ai.example.test/v1");
        assert_eq!(config.model, "model");

        let mut blank = [
            ("AI_BASE_URL", "https://ai.example.test/v1"),
            ("AI_API_KEY", "   "),
            ("AI_MODEL", "model"),
        ];
        assert_eq!(
            GuidedIntakeProviderConfig::from_lookup(|name| {
                blank
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| (*value).to_owned())
            }),
            Err(ai_config_missing())
        );
    }
}
