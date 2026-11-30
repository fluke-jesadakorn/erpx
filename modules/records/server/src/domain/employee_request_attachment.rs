//! Pure Records policy for native employee-request evidence binding.
//! Only submit and resolve may bind Files evidence; every other action fails
//! closed before the Files owner port is invoked.
use erpx_platform_shared_server::public::{BusinessError, FailureKind};

pub const TARGET_TYPE: &str = "employee_request";
pub const COMPONENT_KIND: &str = "action";
pub const EVIDENCE_FIELD: &str = "attachmentSetIds";
pub const MAX_ATTACHMENT_SETS: usize = 20;
pub const MAX_SET_ID_BYTES: usize = 200;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttachmentAction {
    Submit,
    Resolve,
}

impl AttachmentAction {
    /// No sets means no Files call; a non-empty set on any other action is a
    /// caller error and never reaches the Files ledger.
    pub fn parse(action: &str, ids: &[String]) -> Result<Option<Self>, BusinessError> {
        if ids.is_empty() {
            return Ok(None);
        }
        if ids.len() > MAX_ATTACHMENT_SETS
            || ids.iter().any(|id| id.is_empty() || id.len() > MAX_SET_ID_BYTES)
        {
            return Err(invalid());
        }
        match action {
            "submit" => Ok(Some(Self::Submit)),
            "resolve" => Ok(Some(Self::Resolve)),
            _ => Err(BusinessError::new(
                FailureKind::InvalidInput,
                "REQUEST_ATTACHMENT_ACTION",
                "Bind request evidence when submitting or recording fulfillment.",
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Submit => "submit",
            Self::Resolve => "resolve",
        }
    }

    pub fn binding_type(self) -> &'static str {
        match self {
            Self::Submit => "request_submission",
            Self::Resolve => "request_fulfillment",
        }
    }

    pub fn component_ref(self) -> String {
        format!("request:{}", self.as_str())
    }

    pub fn purposes(self) -> &'static [&'static str] {
        match self {
            Self::Submit => &["request_evidence", "it_request_evidence"],
            Self::Resolve => &["fulfillment"],
        }
    }
}

/// Retained binding identity: `${id}:${action}:${newVersion}`.
pub fn binding_id(id: &str, action: AttachmentAction, version: i64) -> String {
    format!("{}:{}:{}", id, action.as_str(), version)
}

fn invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::InvalidInput,
        "REQUEST_ATTACHMENT_INVALID",
        "Choose one to twenty bounded file sets for this request action.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_submit_and_resolve_bind_bounded_sets() {
        let ids = vec!["set-1".to_owned()];
        assert_eq!(AttachmentAction::parse("submit", &ids).unwrap(), Some(AttachmentAction::Submit));
        assert_eq!(AttachmentAction::parse("resolve", &ids).unwrap(), Some(AttachmentAction::Resolve));
        assert_eq!(AttachmentAction::parse("approve", &[]).unwrap(), None);
        assert!(AttachmentAction::parse("approve", &ids).is_err());
        assert!(AttachmentAction::parse("submit", &vec!["".to_owned()]).is_err());
        let many: Vec<_> = (0..MAX_ATTACHMENT_SETS + 1).map(|i| format!("set-{i}")).collect();
        assert!(AttachmentAction::parse("submit", &many).is_err());
    }

    #[test]
    fn contract_values_match_retained_employee_request_policy() {
        assert_eq!(AttachmentAction::Submit.binding_type(), "request_submission");
        assert_eq!(AttachmentAction::Resolve.binding_type(), "request_fulfillment");
        assert_eq!(AttachmentAction::Submit.component_ref(), "request:submit");
        assert_eq!(AttachmentAction::Resolve.component_ref(), "request:resolve");
        assert_eq!(AttachmentAction::Submit.purposes(), &["request_evidence", "it_request_evidence"]);
        assert_eq!(AttachmentAction::Resolve.purposes(), &["fulfillment"]);
        assert_eq!(binding_id("request-1", AttachmentAction::Submit, 2), "request-1:submit:2");
    }
}
