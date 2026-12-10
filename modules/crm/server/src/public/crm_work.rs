//! Stable owner surface for the combined CRM work-queue read
//! (leads + activities).
//!
//! Work Projection binds this port on its serializable Holding
//! transaction: construct [`PgCrmWork`] over the caller's connection,
//! call [`crm_work`] with the selected-context [`ActivityActor`] and
//! the resolved `sales.crm` purchase (`None` = enforcement disabled;
//! the application applies the history gate before reading and the
//! settle-existing drain after mapping), then apply the binding-side
//! per-record filter stage: execute the registered
//! `crm_rd_analytics_work_filter*` plan variant selected by the
//! actor's `commerce.sales`/`commerce.read`/`pms.read` facts on the
//! same connection, build the `(kind_token, id) -> can_act` map
//! (tokens `"lead"`/`"activity"`), and finish with
//! [`filter_crm_work_entries`] using the purchase's
//! `settle_existing`. The `!beta` job skip and production `crm`
//! module gate remain Work Projection binding concerns; the retained
//! `crmWork` has no owner-side module gate. Department scopes both
//! halves (lead plan binds, activity work-rows binds).

pub use crate::adapters::crm_work::PgCrmWork;
pub use crate::application::crm_work::{CrmWorkFuture, CrmWorkRead, crm_work};
pub use crate::domain::crm_work::{
    CrmLeadWorkRow, CrmSalesPurchase, CrmWorkEntry, crm_activity_work_entry, crm_lead_work_entry,
    crm_work_entries, drain_crm_work_entries, filter_crm_work_entries, purchase_visible,
    source_invalid,
};
