//! Public owner port for the native anonymous Marketing public-form submission.
//!
//! Stable re-exports for composition. The pool-backed unit is the authority;
//! the HTTP router is mounted by composition behind the same-unit purchase
//! witness. No TypeScript implementation backs this operation.

pub use crate::adapters::native_public_submission::{
    Backend, Body, Form, PgBackend, PgUnit, Receipt, Refs, Request, StoredReceipt,
    SubmissionFuture, SubmissionRequest, Target, Unit, Wire, parse_wire, refs, router,
    router_unmounted, submit, submit_on_connection,
};
