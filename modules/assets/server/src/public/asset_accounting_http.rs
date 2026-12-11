//! Public surface for the native Assets accounting commands.
//!
//! Composition mount (`erpx-assets-server`):
//! ```ignore
//! erpx_assets_server::public::asset_accounting_http::asset_accounting_router(targets)?
//! ```
//! Each target carries its exact Host, Holding slug, Company, Origin and an
//! `Arc<dyn AssetAccountingBackend>`; the backend owns session, schema
//! validation and the Finance owner unit. GET reads stay in
//! `financial_assets_http`.
pub use crate::adapters::asset_accounting_http::{
    AccountingCommand, AssetAccountingBackend, AssetAccountingCommandRequest,
    AssetAccountingFuture, AssetAccountingTarget, DisposalDecision, asset_accounting_router,
    parse_accounting_command,
};
pub use crate::adapters::asset_accounting_unavailable::{
    ASSETS_ACCOUNTING_UNAVAILABLE_CODE, ASSETS_ACCOUNTING_UNAVAILABLE_MESSAGE,
    UnavailableAssetAccountingBackend,
};
