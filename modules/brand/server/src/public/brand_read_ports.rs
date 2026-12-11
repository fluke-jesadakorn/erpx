//! Explicit Brand owner read-port facade: the internal byte-parity oracle
//! for the owner-executed metric and lane-39 evidence reads. There is no
//! HTTP read-port ingress; no planned statement is returned to a caller.

pub use crate::adapters::native_read_sql::{
    plan_brand_read, BrandReadStatement, EvidenceFlags, RD_EVIDENCE_SEARCH,
    RD_METRIC_PROFILES_BRANCH, RD_METRIC_PROFILES_LABEL, RD_METRIC_UPDATES_BRANCH,
    RD_METRIC_UPDATES_MONTH,
};
