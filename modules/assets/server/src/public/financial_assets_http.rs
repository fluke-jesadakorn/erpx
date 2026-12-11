//! Public surface for the native Assets financial-assets reads.
//!
//! Composition mount (`erpx-assets-server`):
//! ```ignore
//! pub mod financial_assets_http;
//! // in the private native API builder:
//! erpx_assets_server::public::financial_assets_http::financial_assets_router(targets)?
//! ```
//! Each target carries its exact Host, Holding slug, Company and an
//! `Arc<dyn FinancialAssetsBackend>` (normally [`PgFinancialAssetsBackend`]).
//! POST financial commands are not registered here; see the adapter module.
pub use crate::adapters::financial_assets_http::{
    ACCOUNT_OPTIONS_SQL, ASSET_DETAIL_SQL, ASSET_LIST_SQL, DEPRECIATIONS_SQL, DIMENSIONS_SQL,
    DIMENSION_VALUES_SQL, DISPOSALS_SQL, EVENTS_SQL, FinancialAssetsBackend,
    FinancialAssetsFuture, FinancialAssetsReadRequest, FinancialAssetsTarget,
    PERIOD_OPTIONS_SQL, PHYSICAL_LINKS_SQL, PREREQ_ACCOUNTS_SQL, PREREQ_CHARTS_SQL,
    PREREQ_MONEY_SQL, PREREQ_PERIODS_SQL, PREREQ_RATES_SQL, PgFinancialAssetsBackend,
    SOURCE_INVALID_SQL, Subpath, financial_assets_router, parse_subpath,
};
