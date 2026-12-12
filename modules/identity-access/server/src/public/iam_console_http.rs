//! Owner-local IAM console HTTP router (overview, my-access, audit,
//! inspector, matrix export, grant, mapping, migration, emergency,
//! evidence). Composition mounts it per registered Holding target.
pub use crate::adapters::iam_console_http::{
    IamConsoleHttpBackend, IamConsoleHttpCommand, IamConsoleHttpFuture, IamConsoleHttpRequest,
    IamConsoleHttpResponse, IamConsoleHttpTarget, iam_console_http_router,
};
