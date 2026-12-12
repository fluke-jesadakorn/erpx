//! Native owner slice for the service-spares GET read.
//!
//! `application` owns the retained read order and SQL binds;
//! `postgres` owns the Commerce stock port statement;
//! `http` owns only transport (registered targets + `{data}` envelope).
//! Composition owns the mount, the account proof, actor projection
//! and every port binding. The retained TypeScript selector stays
//! live until composition mounts this router behind a gateway entry.

pub mod application;
pub mod domain;
pub mod http;
pub mod postgres;

pub use application::{
    read_service_spares_pg, ServiceSparesActor, ServiceSparesData, ServiceSparesStockPort,
    UnavailableServiceSparesStockPort,
};
pub use domain::{invalid_request, unavailable, valid_id, valid_slug, LIST_PATH};
pub use http::{
    router, InventoryServiceSparesHttpBackend, ServiceSparesHttpFuture, ServiceSparesHttpRequest,
    ServiceSparesTarget,
};
#[allow(unused_imports)]
pub use postgres::{
    stock_statement, PgServiceSparesStockPort, SQL_STOCK_AVAILABLE_ROWS, STOCK_KIND,
};
