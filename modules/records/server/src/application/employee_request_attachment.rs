//! Records-owned employee-request attachment contract on the shared
//! business-evidence port. No storage, transaction or authority is here: the
//! Files owner unit supplies a port bound to the caller's serializable unit.
use crate::domain::employee_request_attachment::{
    AttachmentAction, COMPONENT_KIND, EVIDENCE_FIELD, TARGET_TYPE, binding_id,
};
use crate::public::business_evidence::{
    BusinessEvidenceFilesPort, BusinessEvidenceRequest, EvidenceContext, prepare_business_evidence,
};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::{Map, Value};

pub struct EmployeeRequestAttachmentRequest {
    pub attachment_set_ids: Vec<String>,
    pub action: AttachmentAction,
    pub request_id: String,
    pub expected_version: i64,
    pub command_id: String,
}

impl EmployeeRequestAttachmentRequest {
    /// Parse the owner action's `attachmentSetIds`. Empty input intentionally
    /// bypasses Files; a forbidden action never reaches the Files port.
    pub fn new(
        action: &str,
        attachment_set_ids: Vec<String>,
        request_id: String,
        expected_version: i64,
        command_id: String,
    ) -> Result<Option<Self>, BusinessError> {
        let Some(action) = AttachmentAction::parse(action, &attachment_set_ids)? else {
            return Ok(None);
        };
        if request_id.is_empty()
            || expected_version < 1
            || command_id.is_empty()
        {
            return Err(BusinessError::invalid(
                "REQUEST_ATTACHMENT_INVALID",
                "Choose a current request and command for this file binding.",
            ));
        }
        Ok(Some(Self {
            attachment_set_ids,
            action,
            request_id,
            expected_version,
            command_id,
        }))
    }

    pub fn binding_id(&self) -> String {
        binding_id(&self.request_id, self.action, self.expected_version + 1)
    }

    fn business_request(&self) -> BusinessEvidenceRequest {
        let component_ref = self.action.component_ref();
        let contexts = self
            .action
            .purposes()
            .iter()
            .map(|purpose| EvidenceContext {
                purpose_key: (*purpose).to_owned(),
                component_kind: COMPONENT_KIND.to_owned(),
                component_ref: Some(component_ref.clone()),
            })
            .collect();
        BusinessEvidenceRequest {
            attachment_set_ids: self.attachment_set_ids.clone(),
            target_types: vec![TARGET_TYPE.to_owned()],
            contexts,
            target_id: self.request_id.clone(),
            expected_target_version: self.expected_version,
            command_id: self.command_id.clone(),
            binding_type: self.action.binding_type().to_owned(),
            binding_id: self.binding_id(),
        }
    }
}

/// Event evidence retained by the native submit/resolve command when files are
/// bound. The same field is written by the replaced TS writer.
pub fn attachment_evidence(set_ids: &[String]) -> Value {
    let mut evidence = Map::new();
    evidence.insert(EVIDENCE_FIELD.to_owned(), Value::from(set_ids.to_vec()));
    Value::Object(evidence)
}

/// Invoke the existing Files binding/commit port inside the caller's owner unit.
pub async fn prepare_employee_request_attachment<P: BusinessEvidenceFilesPort>(
    port: &mut P,
    request: EmployeeRequestAttachmentRequest,
) -> Result<Option<P::Prepared>, P::Error> {
    let business = request.business_request();
    prepare_business_evidence(port, business).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_submit_to_the_retained_binding_contract() {
        let request = EmployeeRequestAttachmentRequest::new(
            "submit",
            vec!["set-1".to_owned()],
            "request-1".to_owned(),
            1,
            "key-1".to_owned(),
        )
        .unwrap()
        .unwrap();
        let business = request.business_request();
        assert_eq!(business.target_types, [TARGET_TYPE]);
        assert_eq!(business.binding_type, "request_submission");
        assert_eq!(business.binding_id, "request-1:submit:2");
        assert_eq!(business.contexts.len(), 2);
        assert!(business.contexts.iter().all(|c| c.component_kind == COMPONENT_KIND
            && c.component_ref.as_deref() == Some("request:submit")));
        assert_eq!(
            attachment_evidence(&request.attachment_set_ids)[EVIDENCE_FIELD],
            serde_json::json!(["set-1"])
        );
    }

    #[test]
    fn maps_resolve_to_the_fulfillment_contract() {
        let request = EmployeeRequestAttachmentRequest::new(
            "resolve",
            vec!["set-2".to_owned()],
            "request-1".to_owned(),
            3,
            "key-2".to_owned(),
        )
        .unwrap()
        .unwrap();
        let business = request.business_request();
        assert_eq!(business.binding_type, "request_fulfillment");
        assert_eq!(business.binding_id, "request-1:resolve:4");
        assert_eq!(business.contexts.len(), 1);
        assert_eq!(business.contexts[0].purpose_key, "fulfillment");
    }
}
