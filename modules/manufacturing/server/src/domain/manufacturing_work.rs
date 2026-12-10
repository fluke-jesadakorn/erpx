//! Portable Manufacturing work-queue row policy.
//!
//! Native successor of the retained TypeScript `manufacturingWork`
//! mapping (`application/production.ts`) over the rows of the
//! `open-orders` owner read (`PLAN_OPEN_ORDERS`): the `openOrders`
//! repository read over `manufacturing_orders` joined to the
//! specification name, excluding `completed`/`cancelled`. The row
//! carries exactly the facts that mapping reads — order id,
//! specification name, planned quantity (milli), status and update
//! time — and derives the exact presentation fields it emitted:
//! `Production · <specification_name>`, `<planned> planned`,
//! `/manufacturing/<id>`, the `todo` queue, the `team` relationship
//! and the status-derived next action. The retained mapping sets no
//! due date, no responsible queue and no blocker, so none is invented
//! here; a Work Projection mapper that populates its presentation
//! record (whose responsible-queue label is mandatory) must derive
//! that label itself.
//!
//! The purchase overlay of the retained `manufacturingWork` adapter
//! (`adapters/production.ts`, over `manufacturingWorkspacePurchases`)
//! is kept as pure functions of the row: the caller supplies the
//! purchase facts, this module applies the retained redaction
//! byte-for-byte (see [`ManufacturingWorkRow::purchase_can_act`] and
//! [`purchase_visible`]).

use crate::domain::bom::{MAX_SAFE_INTEGER, identifier, text_trimmed};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};

pub fn source_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "MANUFACTURING_WORK_SOURCE_INVALID",
        "The Manufacturing work source is not available.",
    )
}

/// Retained work-item type of every row this port emits.
pub const WORK_TYPE: &str = "manufacturing_order";

/// Retained queue of every row: the mapping marks all open orders
/// `todo`.
pub const WORK_QUEUE: &str = "todo";

/// Retained relationship of every row: the mapping marks all open
/// orders `team`.
pub const WORK_RELATIONSHIP: &str = "team";

/// One open manufacturing order work row, as projected by the
/// `open-orders` plan (`SELECT o.*, s.name specification_name …`).
/// Only the columns the retained work mapping reads are retained.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManufacturingWorkRow {
    pub id: String,
    pub specification_name: String,
    pub planned_quantity_milli: i64,
    pub status: String,
    pub updated_at: i64,
}

impl ManufacturingWorkRow {
    pub fn validate_source(&self) -> Result<(), BusinessError> {
        if !identifier(&self.id)
            || !text_trimmed(&self.specification_name, 2, 160)
            || !(1..=MAX_SAFE_INTEGER).contains(&self.planned_quantity_milli)
            || !matches!(
                self.status.as_str(),
                "planned" | "reserved" | "in_progress" | "awaiting_qc" | "qc_failed"
            )
            || !(0..=MAX_SAFE_INTEGER).contains(&self.updated_at)
        {
            return Err(source_invalid());
        }
        Ok(())
    }

    /// Retained `canAct` before any purchase overlay: the mapping sets
    /// it unconditionally true.
    pub fn can_act(&self) -> bool {
        true
    }

    pub fn queue(&self) -> &'static str {
        WORK_QUEUE
    }

    pub fn relationship(&self) -> &'static str {
        WORK_RELATIONSHIP
    }

    pub fn title(&self) -> String {
        format!("Production · {}", self.specification_name)
    }

    /// Retained detail: `${Number(planned_quantity_milli) / 1000} planned`.
    /// For safe-integer milli the JavaScript quotient renders as the
    /// exact decimal with trailing fractional zeros trimmed, which is
    /// the integer computation below.
    pub fn detail(&self) -> String {
        format!("{} planned", planned_units(self.planned_quantity_milli))
    }

    pub fn href(&self) -> String {
        format!("/manufacturing/{}", self.id)
    }

    /// Retained next action: `planned` reserves, `reserved` issues,
    /// `awaiting_qc` records the QC disposition, and every other open
    /// status (`in_progress`, `qc_failed`) reports output.
    pub fn next_action(&self) -> &'static str {
        match self.status.as_str() {
            "planned" => "Reserve materials",
            "reserved" => "Issue materials",
            "awaiting_qc" => "Record QC disposition",
            _ => "Report output",
        }
    }

    /// The retained mapping never sets a blocker.
    pub fn blocker(&self) -> Option<&'static str> {
        None
    }

    /// The exact presentation facts the retained mapping emitted. The
    /// retained item has no `dueAt` and no `responsibleQueue`, so
    /// `due_at` stays `None` and no responsible queue is invented; a
    /// Work Projection mapper that populates its presentation record
    /// must derive any responsible-queue label from
    /// [`Self::relationship`]/[`Self::queue`] itself.
    pub fn presentation(&self) -> ManufacturingWorkPresentation {
        ManufacturingWorkPresentation {
            title: self.title(),
            detail: self.detail(),
            status: self.status.clone(),
            due_at: None,
            next_action: self.next_action().to_owned(),
            blocker: self.blocker().map(str::to_owned),
            href: self.href(),
        }
    }

    /// Purchase-redacted action fact, mirroring the retained
    /// `manufacturingWork` overlay: with a per-record
    /// `manufacturing.execution` purchase the base fact survives only
    /// for settle-existing work when the row is not `planned`, and
    /// only for new work when it is. History visibility is the
    /// caller's separate first stage ([`purchase_visible`]); `None`
    /// means disabled enforcement, which leaves the row untouched.
    pub fn purchase_can_act(&self, purchase: Option<&ManufacturingOrderPurchase>) -> bool {
        let base = self.can_act();
        match purchase {
            None => base,
            Some(purchase) => {
                base && if self.status == "planned" {
                    purchase.new_work
                } else {
                    purchase.settle_existing
                }
            }
        }
    }
}

/// JavaScript `Number(milli) / 1000` rendered back to a string for a
/// validated safe-integer milli: whole units when the remainder is
/// zero, otherwise the exact three-digit fraction with trailing
/// zeros trimmed (`1500 -> "1.5"`, `10 -> "0.01"`, `1 -> "0.001"`).
fn planned_units(milli: i64) -> String {
    let units = milli / 1000;
    let remainder = milli % 1000;
    if remainder == 0 {
        return units.to_string();
    }
    let fraction = format!("{remainder:03}");
    format!("{units}.{}", fraction.trim_end_matches('0'))
}

/// The presentation fields of one retained Manufacturing work item.
/// `due_at` is always `None`: the retained mapping never set a due
/// date.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManufacturingWorkPresentation {
    pub title: String,
    pub detail: String,
    pub status: String,
    pub due_at: Option<i64>,
    pub next_action: String,
    pub blocker: Option<String>,
    pub href: String,
}

/// The per-record `manufacturing.execution` purchase facts the
/// retained `manufacturingWork` adapter consulted
/// (`recordPurchases[id]` from `manufacturingWorkspacePurchases`).
/// `None` at the call site means disabled enforcement or no purchase
/// requirement, which leaves the rows untouched.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ManufacturingOrderPurchase {
    pub new_work: bool,
    pub settle_existing: bool,
    pub history: bool,
}

/// Retained history gates, in the retained order:
/// `manufacturingWorkspacePurchases` first collapses the whole source
/// when the workspace (`manufacturing.execution`) purchase has no
/// history, and the adapter then keeps only rows whose per-record
/// purchase has history. Both stages are this one predicate over the
/// respective purchase; `None` (disabled enforcement) is visible.
pub fn purchase_visible(purchase: Option<&ManufacturingOrderPurchase>) -> bool {
    purchase.is_none_or(|purchase| purchase.history)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(status: &str, planned: i64) -> ManufacturingWorkRow {
        ManufacturingWorkRow {
            id: "order-1".into(),
            specification_name: "Bounded assembly".into(),
            planned_quantity_milli: planned,
            status: status.into(),
            updated_at: 100,
        }
    }

    #[test]
    fn presentation_matches_manufacturing_work_exactly() {
        let planned = row("planned", 10_000);
        let shown = planned.presentation();
        assert_eq!(shown.title, "Production · Bounded assembly");
        assert_eq!(shown.detail, "10 planned");
        assert_eq!(shown.status, "planned");
        assert_eq!(shown.due_at, None);
        assert_eq!(shown.next_action, "Reserve materials");
        assert_eq!(shown.blocker, None);
        assert_eq!(shown.href, "/manufacturing/order-1");
        assert_eq!(planned.queue(), "todo");
        assert_eq!(planned.relationship(), "team");
        assert!(planned.can_act());
        assert_eq!(WORK_TYPE, "manufacturing_order");

        assert_eq!(row("reserved", 1).next_action(), "Issue materials");
        assert_eq!(row("awaiting_qc", 1).next_action(), "Record QC disposition");
        assert_eq!(row("in_progress", 1).next_action(), "Report output");
        assert_eq!(row("qc_failed", 1).next_action(), "Report output");
    }

    #[test]
    fn detail_renders_the_js_quotient_exactly() {
        for (milli, expected) in [
            (1_000, "1 planned"),
            (1_500, "1.5 planned"),
            (1_250, "1.25 planned"),
            (1_234, "1.234 planned"),
            (10, "0.01 planned"),
            (1, "0.001 planned"),
            (100, "0.1 planned"),
            (1_000_000, "1000 planned"),
            (9_007_199_254_740_991, "9007199254740.991 planned"),
        ] {
            assert_eq!(row("planned", milli).detail(), expected, "milli={milli}");
        }
    }

    #[test]
    fn purchase_overlay_matches_manufacturing_work_redaction() {
        let planned = row("planned", 1_000);
        let running = row("in_progress", 1_000);
        let draining = ManufacturingOrderPurchase {
            new_work: false,
            settle_existing: true,
            history: true,
        };
        assert!(purchase_visible(None));
        assert!(purchase_visible(Some(&draining)));
        assert!(!purchase_visible(Some(&ManufacturingOrderPurchase {
            history: false,
            ..draining
        })));
        // Draining: planned rows lose their action; later phases keep it.
        assert!(!planned.purchase_can_act(Some(&draining)));
        assert!(running.purchase_can_act(Some(&draining)));
        // New-work-only retains the mirror image.
        let opening = ManufacturingOrderPurchase {
            new_work: true,
            settle_existing: false,
            history: true,
        };
        assert!(planned.purchase_can_act(Some(&opening)));
        assert!(!running.purchase_can_act(Some(&opening)));
        // No purchase requirement leaves the fact untouched.
        assert!(planned.purchase_can_act(None));
        assert!(running.purchase_can_act(None));
        // Empty queue/relationship facts never change under purchase:
        // the retained overlay only rewrites `canAct`.
        assert_eq!(planned.queue(), "todo");
        assert_eq!(planned.relationship(), "team");
    }

    #[test]
    fn source_validation_rejects_terminal_or_malformed_rows() {
        assert!(row("planned", 1_000).validate_source().is_ok());
        assert!(row("qc_failed", 1_000).validate_source().is_ok());
        for bad in [
            row("completed", 1_000),
            row("cancelled", 1_000),
            row("released", 1_000),
            row("planned", 0),
            row("planned", -1),
            row("planned", MAX_SAFE_INTEGER + 1),
            ManufacturingWorkRow {
                id: String::new(),
                ..row("planned", 1_000)
            },
            ManufacturingWorkRow {
                specification_name: "x".into(),
                ..row("planned", 1_000)
            },
            ManufacturingWorkRow {
                specification_name: " padded ".into(),
                ..row("planned", 1_000)
            },
            ManufacturingWorkRow {
                updated_at: -1,
                ..row("planned", 1_000)
            },
            ManufacturingWorkRow {
                updated_at: MAX_SAFE_INTEGER + 1,
                ..row("planned", 1_000)
            },
        ] {
            assert_eq!(bad.validate_source(), Err(source_invalid()));
        }
    }
}
