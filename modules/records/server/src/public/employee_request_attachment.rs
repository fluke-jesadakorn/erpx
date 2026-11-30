//! Records-owned native employee-request attachment contract.
pub use crate::application::employee_request_attachment::{
    EmployeeRequestAttachmentRequest, attachment_evidence, prepare_employee_request_attachment,
};
pub use crate::domain::employee_request_attachment::{
    AttachmentAction, COMPONENT_KIND, EVIDENCE_FIELD, MAX_ATTACHMENT_SETS, TARGET_TYPE, binding_id,
};
