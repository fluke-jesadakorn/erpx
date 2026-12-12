//! Staff `AttachmentDispatcherPorts` aggregate for native media
//! publications (OC326 B1), plus the `PublicationActor`-keyed
//! dispatch-actor enrichment the publish probe needs (OC168 B2).
//!
//! Shape mirrors the landed precedents rather than inventing new
//! ones: `StaffGenericBindPorts` (`generic_attachment_bind.rs`)
//! delegates to `PortalDispatcherPorts` with real current-assignment
//! and portal-binding reads and fail-closed stubs everywhere else,
//! and `DispatcherPublicationManagePort<E, P>`
//! (`media_publication_manage.rs`) is generic over this aggregate
//! and the enrichment. Like those siblings the aggregate holds no
//! pool: every port runs on the caller's `&mut PgConnection`, so one
//! stateless instance serves any Holding pool (the per-Holding pool
//! binding stays in `DispatcherPublicationManagePort::new`).
//!
//! Real bindings here: current assignment (identity
//! `pc_current_assignment_policy` read, via the adapter below) and
//! portal binding (`PgPortalBindingFacts`, `Enforced` per
//! `cust360_bind.rs`). Every other family is fail-closed
//! (`UnavailableFacts`): reached, it refuses instead of fabricating
//! facts — named gap `GAP-STAFF-DISPATCHER-FAMILY-PORTS`: no
//! per-family staff PG facts port is bound in composition yet, so a
//! publishable target (brand, product, marketing, ecommerce, PMS)
//! claimed by such a family fails closed at dispatch until its port
//! is swapped in here. Swap the delegated type per family as those
//! ports land; never fabricate a scope.
//!
//! Enrichment is fail-closed too — named gap
//! `GAP-PUBLICATION-ACTOR-ENRICHMENT`: `PublicationActor` (bridge
//! headers) keys the lookup (company/user/holding/assignment,
//! branch/department slugs, modules) but carries no role, no
//! request permission set, no scope kind and no person ids, and no
//! sealed or identity source keyed by it is bound in composition
//! yet. Fabricating those fields (e.g. from slugs, or empty
//! permissions) would silently deny or wrongly grant, so the port
//! refuses; the error propagates unchanged through
//! `DispatcherPublicationManagePort`. Consequently
//! `media_r3::mount_publications` must stay soft-disabled until
//! both gaps close (see the lead wiring report for this lane).

#[cfg(feature = "existing-business")]
use crate::media_publication_manage::PublicationDispatchActorPort;
#[cfg(feature = "existing-business")]
use erpx_files_server::public::attachment_dispatcher::{
    AttachmentDispatchActor, AttachmentDispatcherPorts,
};
#[cfg(feature = "existing-business")]
use erpx_files_server::public::current_attachment_actor::{
    AttachmentActorView, CurrentAssignmentFacts, CurrentAssignmentFactsPort,
};
#[cfg(feature = "existing-business")]
use erpx_files_server::public::native_media_publications::PublicationActor;
#[cfg(feature = "existing-business")]
use erpx_files_server::public::portal_attachment_commands::{
    PgCurrentAssignmentFacts, PgPortalBindingFacts, PortalDispatcherPorts, PortalPurchaseMode,
    UnavailableFacts,
};
#[cfg(feature = "existing-business")]
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
#[cfg(feature = "existing-business")]
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
#[cfg(feature = "existing-business")]
use sqlx::PgConnection;

/// Staff current-assignment adapter: the per-port adapter over the
/// landed identity read (`PgCurrentAssignmentFacts`, the Files
/// mirror of identity's registered `pc_current_assignment_policy`
/// with retained bind order assignment/company/user/role/now/now/
/// branch/department). Delegation is 1:1 on the caller's
/// connection; JSON decode failures stay backend unavailability in
/// the inner read, never an empty grant.
#[cfg(feature = "existing-business")]
#[derive(Clone, Copy, Debug, Default)]
pub struct StaffCurrentAssignmentFacts {
    inner: PgCurrentAssignmentFacts,
}

#[cfg(feature = "existing-business")]
impl CurrentAssignmentFactsPort for StaffCurrentAssignmentFacts {
    fn read_current_assignment<'a>(
        &'a self,
        c: &'a mut PgConnection,
        actor: &'a AttachmentActorView,
        now: i64,
    ) -> PgWorkFuture<'a, Option<CurrentAssignmentFacts>, BusinessError> {
        Box::pin(async move { self.inner.read_current_assignment(c, actor, now).await })
    }
}

/// Staff dispatcher aggregate for media publications: real
/// current-assignment and portal-binding reads, fail-closed stubs
/// for every other family (see module docs for the named gaps).
/// Stateless and pool-agnostic, like `StaffGenericBindPorts`.
#[cfg(feature = "existing-business")]
pub struct StaffAttachmentDispatcherPorts {
    current: StaffCurrentAssignmentFacts,
    inner: PortalDispatcherPorts,
}

#[cfg(feature = "existing-business")]
impl StaffAttachmentDispatcherPorts {
    pub fn new() -> Self {
        Self {
            current: StaffCurrentAssignmentFacts::default(),
            inner: PortalDispatcherPorts::new(PortalPurchaseMode::Enforced),
        }
    }
}

#[cfg(feature = "existing-business")]
impl Default for StaffAttachmentDispatcherPorts {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "existing-business")]
macro_rules! unavailable_port {
    ($assoc:ident, $name:ident) => {
        type $assoc = UnavailableFacts;
        fn $name(&self) -> &Self::$assoc {
            self.inner.$name()
        }
    };
}

#[cfg(feature = "existing-business")]
impl AttachmentDispatcherPorts for StaffAttachmentDispatcherPorts {
    type CurrentAssignment = StaffCurrentAssignmentFacts;
    fn current_assignment(&self) -> &Self::CurrentAssignment {
        &self.current
    }
    type PortalBinding = PgPortalBindingFacts;
    fn portal_binding(&self) -> &Self::PortalBinding {
        self.inner.portal_binding()
    }
    unavailable_port!(PortalSocial, portal_social);
    unavailable_port!(PortalIncident, portal_incident);
    unavailable_port!(SensitivePeoplePayroll, sensitive_people_payroll);
    unavailable_port!(SensitiveTalent, sensitive_talent);
    unavailable_port!(SensitiveLearning, sensitive_learning);
    unavailable_port!(SensitiveBenefits, sensitive_benefits);
    unavailable_port!(SensitiveEvaluation, sensitive_evaluation);
    unavailable_port!(Finance, finance);
    unavailable_port!(FinancePos, finance_pos);
    unavailable_port!(FinancePms, finance_pms);
    unavailable_port!(FinanceOvertime, finance_overtime);
    unavailable_port!(FinanceTimeEntry, finance_time_entry);
    unavailable_port!(FinanceOrganization, finance_organization);
    unavailable_port!(FinanceIam, finance_iam);
    unavailable_port!(FinanceRelease, finance_release);
    unavailable_port!(FinanceProvision, finance_provision);
    unavailable_port!(FinanceProvisioning, finance_provisioning);
    unavailable_port!(RemainingTransfer, remaining_transfer);
    unavailable_port!(RemainingModuleScoped, remaining_module_scoped);
    unavailable_port!(RemainingCommerce, remaining_commerce);
    unavailable_port!(RemainingBillMatch, remaining_bill_match);
    unavailable_port!(RemainingQualitySpec, remaining_quality_spec);
    unavailable_port!(RemainingEcommerce, remaining_ecommerce);
    unavailable_port!(RemainingMarketing, remaining_marketing);
    unavailable_port!(RemainingManufacturing, remaining_manufacturing);
    unavailable_port!(Messaging, messaging);
    unavailable_port!(Legal, legal);
    unavailable_port!(Leave, leave);
    unavailable_port!(PosProduct, pos_product);
    unavailable_port!(Delivery, delivery);
    unavailable_port!(PurchaseReceipt, purchase_receipt);
    unavailable_port!(Fulfillment, fulfillment);
    unavailable_port!(PurchaseOrderReceipt, purchase_order_receipt);
    unavailable_port!(Quality, quality);
    unavailable_port!(Transit, transit);
    unavailable_port!(Product, product);
    unavailable_port!(Project, project);
    unavailable_port!(CrmAccount, crm_account);
    unavailable_port!(CrmOpportunity, crm_opportunity);
    unavailable_port!(Marketing, marketing);
    unavailable_port!(Support, support);
    unavailable_port!(Employee, employee);
    unavailable_port!(ExpenseClaim, expense_claim);
    unavailable_port!(ExpensePayment, expense_payment);
    unavailable_port!(InvoicePayment, invoice_payment);
    unavailable_port!(StaffTask, staff_task);
    unavailable_port!(Social, social);
    unavailable_port!(Brand, brand);
    unavailable_port!(Asset, asset);
    unavailable_port!(Records, records);
    unavailable_port!(Generic, generic);
}

/// Fail-closed enrichment refusal (`GAP-PUBLICATION-ACTOR-ENRICHMENT`).
#[cfg(feature = "existing-business")]
fn enrichment_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "MEDIA_PUBLICATION_ACTOR_ENRICHMENT_UNAVAILABLE",
        "The publication dispatch actor source is not bound.",
    )
}

/// `PublicationActor`-keyed dispatch-actor enrichment, fail-closed
/// until a real source is bound (named gap in the module docs).
/// The actor fields are the lookup key — company/user/holding/
/// assignment, branch/department slugs, modules — but the port
/// must additionally supply, from sealed or identity facts keyed
/// by them, never from browser input: `role`, the request
/// permission set, branch/department IDs (slugs are not IDs),
/// `scope_kind`/`assignment_scope`, and `person_user_ids`
/// (`email` may stay empty for staff actors, per the generic-bind
/// precedent). Until then every probe refuses here and
/// `mount_publications` stays soft-disabled.
#[cfg(feature = "existing-business")]
#[derive(Clone, Copy, Debug, Default)]
pub struct PublicationActorEnrichment;

#[cfg(feature = "existing-business")]
impl PublicationDispatchActorPort for PublicationActorEnrichment {
    fn dispatch_actor<'a>(
        &'a self,
        _c: &'a mut PgConnection,
        _actor: &'a PublicationActor,
        _now: i64,
    ) -> PgWorkFuture<'a, AttachmentDispatchActor, BusinessError> {
        Box::pin(async move { Err(PgTransactionError::Business(enrichment_unavailable())) })
    }
}

#[cfg(all(test, feature = "existing-business"))]
mod tests {
    use super::*;

    fn assert_current_port<T: CurrentAssignmentFactsPort>() {}

    #[test]
    fn staff_ports_construct_with_fail_closed_stubs() {
        assert_current_port::<StaffCurrentAssignmentFacts>();
        let ports = StaffAttachmentDispatcherPorts::new();
        // Real reads are bound with their exact per-port types.
        let _current: &StaffCurrentAssignmentFacts = ports.current_assignment();
        let _binding: &PgPortalBindingFacts = ports.portal_binding();
        // Every other family accessor returns the shared
        // fail-closed stub (same instance for all families).
        assert!(std::ptr::eq(ports.generic(), ports.brand()));
        assert!(std::ptr::eq(ports.finance(), ports.records()));
        assert!(std::ptr::eq(
            ports.portal_social(),
            ports.sensitive_talent()
        ));
        assert!(std::ptr::eq(ports.remaining_commerce(), ports.staff_task()));
        let _default = StaffAttachmentDispatcherPorts::default();
    }

    #[test]
    fn enrichment_refuses_with_the_named_gap_error() {
        let error = enrichment_unavailable();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, "MEDIA_PUBLICATION_ACTOR_ENRICHMENT_UNAVAILABLE");
        assert_eq!(
            error.message,
            "The publication dispatch actor source is not bound."
        );
        let _enrichment = PublicationActorEnrichment::default();
    }

    #[test]
    fn aggregate_satisfies_the_dispatcher_ports_bound() {
        fn assert_ports<P: AttachmentDispatcherPorts>() {}
        assert_ports::<StaffAttachmentDispatcherPorts>();
    }
}
