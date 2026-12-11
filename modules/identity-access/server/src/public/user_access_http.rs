//! Owner-local Identity Access user-administration HTTP router.
pub use crate::adapters::user_access_http::{
    IamUserAccessHttpBackend, IamUserAccessHttpCommand, IamUserAccessHttpFuture,
    IamUserAccessHttpRequest, IamUserAccessHttpResponse, IamUserAccessHttpTarget,
    iam_user_access_http_router,
};
