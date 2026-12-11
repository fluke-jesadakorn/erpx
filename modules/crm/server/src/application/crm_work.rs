//! CRM work-queue use case.
//!
//! Native successor of the retained TypeScript `crmWork` composition
//! (`adapters/leads.ts` over `application/leads.ts` `work()`), minus
//! the two binding-side purchase stages that need composition-owned
//! execution: the per-record `filterCRMPurchasedWork` visibility read
//! (binding executes the registered analytics work-filter plans on
//! the caller's unit and applies
//! [`crate::domain::crm_work::filter_crm_work_entries`]). What stays
//! owner-side is the retained order of the remaining stages: a caller
//! without `commerce.read` gets an empty queue without reading; a
//! `sales.crm` purchase without history hides the whole source
//! before any row is read; lead rows come from the scoped records
//! read (filtered variant whenever enforcement is on), activity rows
//! from the landed activity-workspace port; the settle-existing
//! drain rewrites `canAct`/`todo` queues. The `!beta` job skip and
//! the production `crm` module gate remain Work Projection binding
//! concerns; there is no owner-side module gate in the retained
//! `crmWork` beyond the WP job construction.
use crate::domain::activities_native::ActivityActor;
use crate::domain::activity_workspace::CrmActivityRow;
use crate::domain::crm_work::{
    CrmLeadWorkRow, CrmSalesPurchase, CrmWorkEntry, crm_work_entries, drain_crm_work_entries,
    purchase_visible,
};
use erpx_platform_shared_server::public::BusinessError;
use std::future::Future;
use std::pin::Pin;

pub type CrmWorkFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Owner port for the two CRM work sources. Implementations execute
/// the registered lead-records plan (unfiltered in disabled
/// enforcement, filtered otherwise; Company/branch/department binds
/// from the actor, no single-record id) and the landed activity
/// work-rows read on the caller's unit, returning rows in plan order.
pub trait CrmWorkRead: Send {
    fn lead_rows<'a>(
        &'a mut self,
        actor: &'a ActivityActor,
        filtered: bool,
    ) -> CrmWorkFuture<'a, Vec<CrmLeadWorkRow>>;
    fn activity_rows<'a>(
        &'a mut self,
        actor: &'a ActivityActor,
    ) -> CrmWorkFuture<'a, Vec<CrmActivityRow>>;
}

/// The retained `crmWork` composition (pre-filter stages). Denial and
/// the history gate return an empty queue without reading; every lead
/// row is validated before it reaches the caller.
pub async fn crm_work<R: CrmWorkRead>(
    repository: &mut R,
    actor: &ActivityActor,
    purchase: Option<&CrmSalesPurchase>,
) -> Result<Vec<CrmWorkEntry>, BusinessError> {
    if !actor.has_read {
        return Ok(Vec::new());
    }
    if !purchase_visible(purchase) {
        return Ok(Vec::new());
    }
    let leads = repository.lead_rows(actor, purchase.is_some()).await?;
    for row in &leads {
        row.validate_source()?;
    }
    let activities = repository.activity_rows(actor).await?;
    let mut entries = crm_work_entries(&leads, &activities, actor);
    drain_crm_work_entries(&mut entries, purchase);
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::crm_work::source_invalid;
    use std::sync::Mutex;

    fn actor(has_read: bool) -> ActivityActor {
        ActivityActor {
            user_id: "owner".into(),
            company_id: "company".into(),
            branch_id: Some("branch".into()),
            department_id: None,
            can_sales: true,
            can_manage: false,
            has_read,
            same_person_ids: vec![],
        }
    }

    fn lead() -> CrmLeadWorkRow {
        CrmLeadWorkRow {
            id: "lead-1".into(),
            opportunity_id: None,
            title: "Deal".into(),
            brief: "Brief".into(),
            status: "open".into(),
            stage: None,
            owner_id: "owner".into(),
            owner_name: None,
            owner_eligible: 1,
            created_by: "owner".into(),
            updated_at: 100,
            close_date: None,
            due_date: "2026-12-01".into(),
        }
    }

    fn activity() -> CrmActivityRow {
        CrmActivityRow {
            id: "act-1".into(),
            company_id: "company".into(),
            lead_id: "lead-1".into(),
            activity_type: "call".into(),
            subject: "Call".into(),
            details: "Discuss".into(),
            owner_id: "owner".into(),
            due_date: "2026-11-20".into(),
            status: "open".into(),
            outcome: None,
            version: 1,
            created_by: "owner".into(),
            created_at: 1,
            updated_at: 2,
            lead_title: "Deal".into(),
            lead_status: "open".into(),
            lead_stage: None,
            branch_id: "branch".into(),
            department_id: None,
            owner_name: None,
            owner_eligible: 1,
        }
    }

    struct Fake {
        leads: Result<Vec<CrmLeadWorkRow>, BusinessError>,
        activities: Result<Vec<CrmActivityRow>, BusinessError>,
        lead_calls: Mutex<usize>,
        activity_calls: Mutex<usize>,
        seen_filtered: Mutex<Option<bool>>,
    }

    impl Fake {
        fn new() -> Self {
            Self {
                leads: Ok(vec![lead()]),
                activities: Ok(vec![activity()]),
                lead_calls: Mutex::new(0),
                activity_calls: Mutex::new(0),
                seen_filtered: Mutex::new(None),
            }
        }
    }

    impl CrmWorkRead for Fake {
        fn lead_rows<'a>(
            &'a mut self,
            _actor: &'a ActivityActor,
            filtered: bool,
        ) -> CrmWorkFuture<'a, Vec<CrmLeadWorkRow>> {
            *self.lead_calls.lock().unwrap() += 1;
            *self.seen_filtered.lock().unwrap() = Some(filtered);
            let result = std::mem::replace(&mut self.leads, Ok(Vec::new()));
            Box::pin(async move { result })
        }

        fn activity_rows<'a>(
            &'a mut self,
            _actor: &'a ActivityActor,
        ) -> CrmWorkFuture<'a, Vec<CrmActivityRow>> {
            *self.activity_calls.lock().unwrap() += 1;
            let result = std::mem::replace(&mut self.activities, Ok(Vec::new()));
            Box::pin(async move { result })
        }
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        use std::task::{Context, Poll, Waker};
        let mut future = Box::pin(future);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            match future.as_mut().poll(&mut cx) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[test]
    fn authorized_actor_returns_lead_then_activity_entries() {
        let mut fake = Fake::new();
        let entries = block_on(crm_work(&mut fake, &actor(true), None)).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].kind, "crm_lead");
        assert_eq!(entries[0].can_act, Some(true));
        assert_eq!(entries[1].kind, "crm_activity");
        assert_eq!(entries[1].can_act, None);
        assert_eq!(*fake.seen_filtered.lock().unwrap(), Some(false));
    }

    #[test]
    fn denial_and_history_gate_never_read() {
        let mut fake = Fake::new();
        assert!(
            block_on(crm_work(&mut fake, &actor(false), None))
                .unwrap()
                .is_empty()
        );
        let historyless = CrmSalesPurchase {
            new_work: true,
            settle_existing: true,
            history: false,
        };
        assert!(
            block_on(crm_work(&mut fake, &actor(true), Some(&historyless)))
                .unwrap()
                .is_empty()
        );
        assert_eq!(*fake.lead_calls.lock().unwrap(), 0);
        assert_eq!(*fake.activity_calls.lock().unwrap(), 0);
    }

    #[test]
    fn purchase_selects_filtered_reads_and_drains_entries() {
        let mut fake = Fake::new();
        let draining = CrmSalesPurchase {
            new_work: false,
            settle_existing: false,
            history: true,
        };
        let entries = block_on(crm_work(&mut fake, &actor(true), Some(&draining))).unwrap();
        assert_eq!(*fake.seen_filtered.lock().unwrap(), Some(true));
        assert_eq!(entries[0].can_act, Some(false));
        assert_eq!(entries[0].queue, "waiting");
        assert_eq!(entries[1].can_act, Some(false));
        assert_eq!(entries[1].queue, "waiting");
    }

    #[test]
    fn repository_failures_propagate() {
        let mut fake = Fake::new();
        fake.leads = Err(source_invalid());
        assert_eq!(
            block_on(crm_work(&mut fake, &actor(true), None)),
            Err(source_invalid())
        );
        assert_eq!(*fake.activity_calls.lock().unwrap(), 0);
    }

    #[test]
    fn activity_failure_and_invalid_lead_row_short_circuit() {
        let mut fake = Fake::new();
        fake.activities = Err(source_invalid());
        assert_eq!(
            block_on(crm_work(&mut fake, &actor(true), None)),
            Err(source_invalid())
        );
        assert_eq!(*fake.lead_calls.lock().unwrap(), 1);

        let mut fake = Fake::new();
        fake.leads = Ok(vec![CrmLeadWorkRow {
            status: "closed".into(),
            ..lead()
        }]);
        assert_eq!(
            block_on(crm_work(&mut fake, &actor(true), None)),
            Err(source_invalid())
        );
        assert_eq!(*fake.activity_calls.lock().unwrap(), 0);
    }
}
