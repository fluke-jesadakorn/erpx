//! Portable flow-resolution contract for Work Projection routing attention.
//!
//! Exact subset of the retained TypeScript `resolveFlow`
//! (`modules/workflow/server/src/adapters/flow-routing.ts` +
//! `application/flow-routing.ts`): the eleven `FlowKind`s, the per-kind
//! purchase guard that runs before resolution, and the
//! `current`/`blocker`/`canManage` facts of the resolved `FlowView`. This
//! module owns no SQL, authority or purchase policy; the caller supplies
//! the actor, the per-item resolver and the company-authority reader.
//!
//! Census of `adapters/flow-routing.ts` (lines 40-48):
//! - Pre-resolution purchase guards: `invoice`/`journal` legacy Finance,
//!   `expense` history, `leave` workforce history, `order` Commerce
//!   history, `stock_count` count read, `transfer` transfer read. The
//!   other kinds (`staff_task`, `request`, `payroll`, `record`) have none.
//! - Post-resolution document decoration: `expenseDocumentFlow`,
//!   `payrollDocumentFlow`, `commerceDocumentFlow`, `countDocumentFlow`,
//!   `transferDocumentFlow`, `workforceDocumentFlow` for
//!   expense/payroll/order/stock_count/transfer/leave respectively.
//! - `canManage` is `companyAuthority(actor)` (default
//!   `organization.manage`, holding scope, bound to the actor's
//!   assignment), read inside every `readFlow`.
//! - `current` is the step whose status is `current` (absent when the
//!   flow is terminal or no step matches); `blocker` is
//!   `terminal ? null : row.blocked_reason || current.blocker ||
//!   (!current ? "routing repair" : null)`.
//! - A kind outside the eleven (the retained cast lets e.g. `landed_cost`
//!   through) fails its flow-record read with 404, so the owner skips
//!   that item. Unknown kinds therefore resolve to `None` here without
//!   consulting the resolver.
use crate::domain::routing_attention::FlowKind;

/// One snapshot item to resolve a flow for: the mapped flow kind string
/// and the record id, exactly the retained
/// `resolveFlow(actor, workFlowKind(item.type), item.id)` arguments. The
/// kind stays a raw string because the retained cast can produce values
/// outside the eleven kinds; those resolve to `None` per item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlowResolutionRef {
    pub flow_kind: String,
    pub id: String,
}

impl FlowResolutionRef {
    /// The retained kind, or `None` for an unresolvable cast value.
    pub fn kind(&self) -> Option<FlowKind> {
        FlowKind::parse(&self.flow_kind)
    }
}

/// The actor facts flow resolution binds: the user, the selected company
/// and the selected assignment `companyAuthority` is scoped to. Mirrors
/// the `StaffActor` fields `companyAuthority` and the owner reads use;
/// composition projects its authorized context onto these fields.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlowResolutionActor {
    pub user_id: String,
    pub company_id: String,
    pub assignment_id: String,
}

/// The `current`/`blocker` subset of one resolved flow, before
/// `canManage` is attached by the batch driver. `has_current` is
/// `flow.current != null`; `blocker` keeps the retained string-or-null
/// shape.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedFlowFact {
    pub has_current: bool,
    pub blocker: Option<String>,
}

/// One aligned routing fact, field-for-field the retained `FlowView`
/// routing subset: `can_manage` from `companyAuthority(actor)`,
/// `has_current`/`blocker` from the item's resolved flow.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoutingFlowFact {
    pub can_manage: bool,
    pub has_current: bool,
    pub blocker: Option<String>,
}

/// Attach the shared `canManage` fact to the per-item resolved facts,
/// preserving index alignment (`None` stays `None`).
pub fn assemble(
    can_manage: bool,
    facts: Vec<Option<ResolvedFlowFact>>,
) -> Vec<Option<RoutingFlowFact>> {
    facts
        .into_iter()
        .map(|fact| {
            fact.map(|fact| RoutingFlowFact {
                can_manage,
                has_current: fact.has_current,
                blocker: fact.blocker,
            })
        })
        .collect()
}

/// The retained pre-resolution purchase guard for a kind, named after
/// the owner read `adapters/flow-routing.ts` awaits before resolving.
/// The guard itself belongs to the owning crate; the per-item resolver
/// contract includes it (a refusal is a `Forbidden`/`NotFound` business
/// error and skips the item), so composition can order guard-then-read
/// exactly like the retained adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PurchaseGuard {
    /// `requireLegacyFinanceInvoiceFlow` (`invoice`).
    LegacyFinanceInvoice,
    /// `requireLegacyFinanceJournal` (`journal`).
    LegacyFinanceJournal,
    /// `requireExpensePurchasedHistory` (`expense`, actor-scoped).
    ExpenseHistory,
    /// `requireWorkforceFlowHistory` (`leave`).
    WorkforceHistory,
    /// `requireCommerceFlowHistory` (`order`).
    CommerceHistory,
    /// `requireCountPurchasedRead` (`stock_count`).
    CountPurchasedRead,
    /// `requireTransferPurchasedRead` (`transfer`).
    TransferPurchasedRead,
}

/// The exact retained guard table: seven kinds are guarded, the other
/// four (`staff_task`, `request`, `payroll`, `record`) resolve directly.
pub fn purchase_guard(kind: FlowKind) -> Option<PurchaseGuard> {
    match kind {
        FlowKind::Invoice => Some(PurchaseGuard::LegacyFinanceInvoice),
        FlowKind::Journal => Some(PurchaseGuard::LegacyFinanceJournal),
        FlowKind::Expense => Some(PurchaseGuard::ExpenseHistory),
        FlowKind::Leave => Some(PurchaseGuard::WorkforceHistory),
        FlowKind::Order => Some(PurchaseGuard::CommerceHistory),
        FlowKind::StockCount => Some(PurchaseGuard::CountPurchasedRead),
        FlowKind::Transfer => Some(PurchaseGuard::TransferPurchasedRead),
        FlowKind::StaffTask | FlowKind::Request | FlowKind::Payroll | FlowKind::Record => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(has_current: bool, blocker: Option<&str>) -> ResolvedFlowFact {
        ResolvedFlowFact {
            has_current,
            blocker: blocker.map(str::to_owned),
        }
    }

    #[test]
    fn known_kinds_parse_and_unknown_casts_do_not() {
        for kind in [
            "expense",
            "leave",
            "staff_task",
            "request",
            "stock_count",
            "transfer",
            "order",
            "invoice",
            "journal",
            "payroll",
            "record",
        ] {
            let reference = FlowResolutionRef {
                flow_kind: kind.into(),
                id: "record-1".into(),
            };
            assert_eq!(reference.kind().map(|kind| kind.as_str()), Some(kind));
        }
        // Retained cast edge: not a flow kind, its record read 404s.
        let reference = FlowResolutionRef {
            flow_kind: "landed_cost".into(),
            id: "record-1".into(),
        };
        assert_eq!(reference.kind(), None);
        let reference = FlowResolutionRef {
            flow_kind: String::new(),
            id: "record-1".into(),
        };
        assert_eq!(reference.kind(), None);
    }

    #[test]
    fn purchase_guard_table_is_the_retained_seven() {
        assert_eq!(
            purchase_guard(FlowKind::Invoice),
            Some(PurchaseGuard::LegacyFinanceInvoice)
        );
        assert_eq!(
            purchase_guard(FlowKind::Journal),
            Some(PurchaseGuard::LegacyFinanceJournal)
        );
        assert_eq!(
            purchase_guard(FlowKind::Expense),
            Some(PurchaseGuard::ExpenseHistory)
        );
        assert_eq!(
            purchase_guard(FlowKind::Leave),
            Some(PurchaseGuard::WorkforceHistory)
        );
        assert_eq!(
            purchase_guard(FlowKind::Order),
            Some(PurchaseGuard::CommerceHistory)
        );
        assert_eq!(
            purchase_guard(FlowKind::StockCount),
            Some(PurchaseGuard::CountPurchasedRead)
        );
        assert_eq!(
            purchase_guard(FlowKind::Transfer),
            Some(PurchaseGuard::TransferPurchasedRead)
        );
        for kind in [
            FlowKind::StaffTask,
            FlowKind::Request,
            FlowKind::Payroll,
            FlowKind::Record,
        ] {
            assert_eq!(purchase_guard(kind), None, "{kind:?}");
        }
    }

    #[test]
    fn assemble_attaches_can_manage_and_keeps_alignment() {
        assert_eq!(
            assemble(true, Vec::new()),
            Vec::<Option<RoutingFlowFact>>::new()
        );
        assert_eq!(
            assemble(
                true,
                vec![
                    Some(fact(true, Some("Blocked."))),
                    None,
                    Some(fact(false, None)),
                ],
            ),
            vec![
                Some(RoutingFlowFact {
                    can_manage: true,
                    has_current: true,
                    blocker: Some("Blocked.".into()),
                }),
                None,
                Some(RoutingFlowFact {
                    can_manage: true,
                    has_current: false,
                    blocker: None,
                }),
            ]
        );
        assert_eq!(
            assemble(false, vec![Some(fact(true, Some("Blocked.")))]),
            vec![Some(RoutingFlowFact {
                can_manage: false,
                has_current: true,
                blocker: Some("Blocked.".into()),
            })]
        );
    }
}
