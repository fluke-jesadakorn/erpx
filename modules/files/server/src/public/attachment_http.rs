//! Public owner-local HTTP router for native Files attachment reads/commands.
pub use crate::adapters::attachment_http::{
    AttachmentCommandHttpWithdrawRequest, AttachmentContentHttpByAttachmentRequest,
    AttachmentContentHttpByLinkRequest, AttachmentContentHttpReply, AttachmentReadHttpBackend,
    AttachmentReadHttpFuture, AttachmentReadHttpListRequest, AttachmentReadHttpReply,
    AttachmentReadHttpStatusRequest, AttachmentReadHttpTarget, PmsRecordBindHttpError, PmsRecordBindHttpRequest, attachment_read_router,
    attachment_read_router_without_withdraw, attachment_withdraw_router, content_http_reply, pms_record_bind_router,
};
